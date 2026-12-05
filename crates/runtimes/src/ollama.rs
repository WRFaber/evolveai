use serde::Deserialize;
use std::env;
use std::path::PathBuf;
use std::time::Duration;

const DEFAULT_ENDPOINT: &str = "http://127.0.0.1:11434";

/// Information about the local Ollama runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OllamaRuntime {
    pub available: bool,
    pub version: Option<String>,
    pub endpoint: String,
}

/// Response returned by Ollama's version endpoint.
#[derive(Debug, Deserialize)]
struct VersionResponse {
    version: String,
}

/// Validates and normalizes a local Ollama endpoint.
///
/// Only localhost and loopback IP addresses are permitted.
pub fn validate_endpoint(endpoint: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(endpoint.trim())
        .map_err(|_| "Invalid Ollama endpoint URL.".to_string())?;

    let is_local = match url.host_str() {
        Some("localhost") | Some("127.0.0.1") | Some("[::1]") | Some("::1") => true,
        _ => false,
    };

    if url.scheme() != "http" || !is_local {
        return Err(
            "Only local HTTP endpoints (localhost, 127.0.0.1 or ::1) are permitted.".to_string(),
        );
    }

    if url.username() != "" || url.password().is_some() {
        return Err("Credentials in Ollama endpoint URLs are not permitted.".to_string());
    }

    if url.query().is_some() || url.fragment().is_some() {
        return Err("Endpoint URLs cannot contain queries or fragments.".to_string());
    }

    let mut normalized = url.to_string();

    while normalized.ends_with('/') {
        normalized.pop();
    }

    Ok(normalized)
}

/// Checks the local Ollama service.
///
/// This function performs no installation or startup operations.
pub async fn detect_ollama(endpoint: &str) -> Result<OllamaRuntime, String> {
    let endpoint = validate_endpoint(endpoint)?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|error| error.to_string())?;

    let response = client
        .get(format!("{endpoint}/api/version"))
        .send()
        .await
        .map_err(|_| "Ollama is not responding at the configured endpoint.".to_string())?;

    if !response.status().is_success() {
        return Err(format!(
            "Ollama returned HTTP status {}.",
            response.status()
        ));
    }

    let version = response
        .json::<VersionResponse>()
        .await
        .map_err(|error| format!("Unable to parse Ollama version: {error}"))?
        .version;

    Ok(OllamaRuntime {
        available: true,
        version: Some(version),
        endpoint,
    })
}

/// Returns the default local Ollama endpoint.
pub fn default_ollama_endpoint() -> &'static str {
    DEFAULT_ENDPOINT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_local_endpoints() {
        assert!(validate_endpoint("http://127.0.0.1:11434").is_ok());
        assert!(validate_endpoint("http://localhost:11434").is_ok());
        assert!(validate_endpoint("http://127.0.0.1:11435").is_ok());
        assert!(validate_endpoint("http://[::1]:11434").is_ok());
    }

    #[test]
    fn rejects_remote_endpoints() {
        assert!(validate_endpoint("http://192.168.1.10:11434").is_err());
        assert!(validate_endpoint("https://example.com").is_err());
    }

    #[test]
    fn rejects_invalid_schemes() {
        assert!(validate_endpoint("ftp://localhost:11434").is_err());
    }

    #[test]
    fn normalizes_trailing_slashes() {
        assert_eq!(
            validate_endpoint("http://localhost:11434/").unwrap(),
            "http://localhost:11434"
        );
    }

    #[test]
    fn rejects_credentials_and_query_parameters() {
        assert!(validate_endpoint("http://user:pass@localhost:11434").is_err());
        assert!(validate_endpoint("http://localhost:11434?token=test").is_err());
    }
}

/// Detects an Ollama executable installed on the local machine.
///
/// Checks common Windows installation locations and the system PATH.
/// Does not launch the executable or modify the system.
pub fn detect_ollama_executable() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    #[cfg(windows)]
    {
        if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local_app_data)
                    .join("Programs")
                    .join("Ollama")
                    .join("ollama.exe"),
            );
        }

        if let Some(program_files) = env::var_os("PROGRAMFILES") {
            candidates.push(
                PathBuf::from(program_files)
                    .join("Ollama")
                    .join("ollama.exe"),
            );
        }
    }

    #[cfg(windows)]
    let executable_name = "ollama.exe";

    #[cfg(not(windows))]
    let executable_name = "ollama";

    if let Some(path) = env::var_os("PATH") {
        for directory in env::split_paths(&path) {
            candidates.push(directory.join(executable_name));
        }
    }

    candidates.into_iter().find(|path| path.is_file())
}

#[cfg(test)]
mod executable_tests {
    use super::*;

    #[test]
    fn executable_detection_does_not_panic() {
        let result = detect_ollama_executable();

        if let Some(path) = result {
            assert!(path.is_file());
        }
    }
}

#[cfg(test)]
mod http_integration_tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn mock_server(status: &str, body: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

        let address = listener.local_addr().unwrap();

        let status = status.to_string();
        let body = body.to_string();

        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();

            let mut buffer = [0; 4096];
            let _ = socket.read(&mut buffer).await.unwrap();

            let response = format!(
                "HTTP/1.1 {status}\r\n\
                 Content-Type: application/json\r\n\
                 Content-Length: {}\r\n\
                 Connection: close\r\n\r\n\
                 {body}",
                body.len()
            );

            socket.write_all(response.as_bytes()).await.unwrap();
        });

        format!("http://{address}")
    }

    #[tokio::test]
    async fn detects_available_ollama_runtime() {
        let endpoint = mock_server("200 OK", r#"{"version":"0.5.0"}"#).await;

        let runtime = detect_ollama(&endpoint).await.unwrap();

        assert!(runtime.available);
        assert_eq!(runtime.version.as_deref(), Some("0.5.0"));
        assert_eq!(runtime.endpoint, endpoint);
    }

    #[tokio::test]
    async fn handles_unavailable_http_service() {
        let endpoint = mock_server("503 Service Unavailable", r#"{"error":"Unavailable"}"#).await;

        let result = detect_ollama(&endpoint).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn handles_invalid_version_response() {
        let endpoint = mock_server("200 OK", r#"{"unexpected":"response"}"#).await;

        let result = detect_ollama(&endpoint).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn rejects_remote_endpoint_before_request() {
        let result = detect_ollama("http://192.168.1.10:11434").await;

        assert!(result.is_err());
    }
}
