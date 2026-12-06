use serde_json::Value;
use std::collections::HashSet;
use std::time::Duration;

const DDG_API: &str = "https://html.duckduckgo.com/html/";
const BRAVE_API: &str = "https://api.search.brave.com/res/v1/web/search";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResearchGoal {
    Coding,
    Assistant,
    Reasoning,
    Research,
    Vision,
}

impl ResearchGoal {
    pub fn from_str(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "assistant" => Self::Assistant,
            "reasoning" => Self::Reasoning,
            "research" => Self::Research,
            "vision" => Self::Vision,
            _ => Self::Coding,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Coding => "coding",
            Self::Assistant => "assistant",
            Self::Reasoning => "reasoning",
            Self::Research => "research",
            Self::Vision => "vision",
        }
    }

    fn search_queries(&self) -> Vec<String> {
        match self {
            Self::Coding => vec![
                "SWE-bench Verified leaderboard open weight coding models".into(),
                "LiveCodeBench leaderboard open source language models".into(),
                "Aider coding benchmark leaderboard open models".into(),
            ],
            Self::Assistant => vec![
                "Chatbot Arena leaderboard open weight language models".into(),
                "MMLU benchmark leaderboard open source LLM models".into(),
                "instruction following benchmark leaderboard open models".into(),
            ],
            Self::Reasoning => vec![
                "AIME benchmark leaderboard open weight reasoning models".into(),
                "GPQA Diamond leaderboard open source language models".into(),
                "reasoning model benchmark comparison open weights".into(),
            ],
            Self::Research => vec![
                "long context benchmark leaderboard open weight LLM".into(),
                "RAG benchmark leaderboard open source language models".into(),
                "knowledge retrieval benchmark open weight models".into(),
            ],
            Self::Vision => vec![
                "vision language model benchmark leaderboard open weights".into(),
                "MMMU benchmark leaderboard vision language models".into(),
                "MathVista benchmark open source vision models".into(),
            ],
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResearchSource {
    pub query: String,
    pub title: String,
    pub url: String,
    pub snippet: String,
    pub provider: String,
}

#[derive(Debug, Clone)]
pub struct ResearchReport {
    pub goal: ResearchGoal,
    pub sources: Vec<ResearchSource>,
}

fn create_client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Mozilla/5.0 (compatible; EvolveAI/0.1; model research)")
        .build()
}

async fn search_duckduckgo(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<ResearchSource>, Box<dyn std::error::Error + Send + Sync>> {
    let response = client
        .get(DDG_API)
        .query(&[("q", query)])
        .send()
        .await?
        .error_for_status()?;

    let html = response.text().await?;

    let document = scraper::Html::parse_document(&html);

    let link_selector = scraper::Selector::parse("a.result__a")
        .map_err(|e| format!("Invalid result selector: {e:?}"))?;

    let snippet_selector = scraper::Selector::parse(".result__snippet")
        .map_err(|e| format!("Invalid snippet selector: {e:?}"))?;

    let mut sources = Vec::new();

    for (index, element) in document.select(&link_selector).enumerate() {
        if index >= limit {
            break;
        }

        let title = element.text().collect::<Vec<_>>().join(" ");
        let href = element.value().attr("href").unwrap_or_default();

        let url = if let Ok(parsed) = reqwest::Url::parse(href) {
            if let Some(target) = parsed
                .query_pairs()
                .find(|(key, _)| key == "uddg")
                .map(|(_, value)| value.into_owned())
            {
                target
            } else {
                parsed.to_string()
            }
        } else {
            continue;
        };

        if !url.starts_with("https://") || title.trim().is_empty() {
            continue;
        }

        let snippet = document
            .select(&snippet_selector)
            .nth(index)
            .map(|element| element.text().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();

        sources.push(ResearchSource {
            query: query.to_string(),
            title: title.trim().to_string(),
            url,
            snippet: snippet.trim().to_string(),
            provider: "DuckDuckGo".to_string(),
        });
    }

    Ok(sources)
}

async fn search_brave(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
    api_key: &str,
) -> Result<Vec<ResearchSource>, Box<dyn std::error::Error + Send + Sync>> {
    let response = client
        .get(BRAVE_API)
        .header("X-Subscription-Token", api_key)
        .query(&[("q", query), ("count", &limit.to_string())])
        .send()
        .await?;

    let status = response.status();

    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();

        return Err(format!(
            "Brave HTTP {}: {}",
            status,
            body.chars().take(300).collect::<String>()
        )
        .into());
    }

    let payload: Value = response.json().await?;

    let mut sources = Vec::new();

    if let Some(results) = payload
        .get("web")
        .and_then(|web| web.get("results"))
        .and_then(Value::as_array)
    {
        for result in results.iter().take(limit) {
            let url = result["url"].as_str().unwrap_or_default();
            let title = result["title"].as_str().unwrap_or_default();
            let snippet = result["description"].as_str().unwrap_or_default();

            if !url.starts_with("https://") || title.is_empty() {
                continue;
            }

            sources.push(ResearchSource {
                query: query.to_string(),
                title: title.to_string(),
                url: url.to_string(),
                snippet: snippet.to_string(),
                provider: "Brave".to_string(),
            });
        }
    }

    Ok(sources)
}

pub async fn research_goal(
    goal: ResearchGoal,
    result_limit: usize,
) -> Result<ResearchReport, Box<dyn std::error::Error + Send + Sync>> {
    let client = create_client()?;

    let limit = result_limit.clamp(1, 30);

    let brave_key = std::env::var("BRAVE_SEARCH_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty());

    let mut sources = Vec::new();
    let mut seen_urls = HashSet::new();

    for query in goal.search_queries() {
        let mut results = match search_duckduckgo(&client, &query, limit).await {
            Ok(results) if !results.is_empty() => results,
            Ok(_) => {
                eprintln!("DuckDuckGo returned no results: {query}");

                if let Some(key) = &brave_key {
                    search_brave(&client, &query, limit, key)
                        .await
                        .unwrap_or_else(|error| {
                            eprintln!("Brave unavailable: {error}");
                            Vec::new()
                        })
                } else {
                    Vec::new()
                }
            }
            Err(error) => {
                eprintln!("DuckDuckGo unavailable: {error}");

                if let Some(key) = &brave_key {
                    search_brave(&client, &query, limit, key)
                        .await
                        .unwrap_or_else(|error| {
                            eprintln!("Brave unavailable: {error}");
                            Vec::new()
                        })
                } else {
                    Vec::new()
                }
            }
        };

        for source in results.drain(..) {
            if seen_urls.insert(source.url.clone()) {
                sources.push(source);
            }
        }
    }

    Ok(ResearchReport { goal, sources })
}
