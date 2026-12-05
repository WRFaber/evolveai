
use serde::{Deserialize, Serialize};

/// Memory information reported by the operating system for a GPU.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GpuMemoryInfo {
    pub vendor_id: u32,
    pub device_id: u32,
    pub adapter_name: String,
    pub dedicated_video_memory_bytes: Option<u64>,
    pub dedicated_system_memory_bytes: Option<u64>,
    pub shared_system_memory_bytes: Option<u64>,
}

/// Applies reliable VRAM information to detected GPU records.
///
/// Only assigns memory when exactly one matching GPU and one matching
/// DXGI adapter exist for the vendor/device identifier pair.
pub fn apply_dedicated_vram(
    gpus: &mut [super::gpu::GpuInfo],
    memory_info: &[GpuMemoryInfo],
) {
    for index in 0..gpus.len() {
        let vendor_id = gpus[index].vendor_id;
        let device_id = gpus[index].device_id;

        if vendor_id == 0 || device_id == 0 {
            continue;
        }

        let matching_gpu_count = gpus
            .iter()
            .filter(|candidate| {
                candidate.vendor_id == vendor_id
                    && candidate.device_id == device_id
            })
            .count();

        let matching_adapters: Vec<&GpuMemoryInfo> = memory_info
            .iter()
            .filter(|info| {
                info.vendor_id == vendor_id
                    && info.device_id == device_id
            })
            .collect();

        if matching_gpu_count == 1 && matching_adapters.len() == 1 {
            gpus[index].dedicated_vram_bytes =
                matching_adapters[0].dedicated_video_memory_bytes;
        }
    }
}


/// Detects GPU memory using Windows DXGI.
#[cfg(target_os = "windows")]
pub fn detect_gpu_memory() -> Vec<GpuMemoryInfo> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1,
        IDXGIFactory1,
    };

    let mut results = Vec::new();

    unsafe {
        let factory = match CreateDXGIFactory1::<IDXGIFactory1>() {
            Ok(factory) => factory,
            Err(_) => return results,
        };

        let mut index = 0;

        loop {
            let adapter = match factory.EnumAdapters1(index) {
                Ok(adapter) => adapter,
                Err(_) => break,
            };

            index += 1;

            let description = match adapter.GetDesc1() {
                Ok(description) => description,
                Err(_) => continue,
            };

            let name_length = description
                .Description
                .iter()
                .position(|character| *character == 0)
                .unwrap_or(description.Description.len());

            let adapter_name = String::from_utf16_lossy(
                &description.Description[..name_length],
            );

            // Ignore adapters without usable hardware identifiers.
            if description.VendorId == 0 || description.DeviceId == 0 {
                continue;
            }

            results.push(GpuMemoryInfo {
                vendor_id: description.VendorId,
                device_id: description.DeviceId,
                adapter_name,
                dedicated_video_memory_bytes:
                    nonzero_memory(description.DedicatedVideoMemory),
                dedicated_system_memory_bytes:
                    nonzero_memory(description.DedicatedSystemMemory),
                shared_system_memory_bytes:
                    nonzero_memory(description.SharedSystemMemory),
            });
        }
    }

    results
}

/// Returns None instead of reporting unavailable memory as zero.
fn nonzero_memory(bytes: usize) -> Option<u64> {
    if bytes == 0 {
        None
    } else {
        Some(bytes as u64)
    }
}

/// Non-Windows platforms do not yet have a VRAM provider.
#[cfg(not(target_os = "windows"))]
pub fn detect_gpu_memory() -> Vec<GpuMemoryInfo> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_memory_is_reported_as_unavailable() {
        assert_eq!(nonzero_memory(0), None);
    }

    #[test]
    fn nonzero_memory_is_preserved() {
        assert_eq!(
            nonzero_memory(8 * 1024 * 1024 * 1024),
            Some(8 * 1024 * 1024 * 1024)
        );
    }

    #[test]
    fn memory_information_can_be_serialized() {
        let info = GpuMemoryInfo {
            vendor_id: 0x10DE,
            device_id: 1234,
            adapter_name: "Test GPU".to_string(),
            dedicated_video_memory_bytes: Some(8 * 1024 * 1024 * 1024),
            dedicated_system_memory_bytes: None,
            shared_system_memory_bytes: Some(16 * 1024 * 1024 * 1024),
        };

        assert!(serde_json::to_string(&info).is_ok());
    }
}
