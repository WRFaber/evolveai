
use serde::{Deserialize, Serialize};

/// Classification of a detected graphics adapter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum GpuDeviceType {
    Integrated,
    Discrete,
    Virtual,
    Cpu,
    Other,
}

/// Information about a locally detected graphics adapter.
///
/// Multiple graphics backends can be associated with one physical GPU.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub device_type: GpuDeviceType,

    /// Primary backend, retained for CLI compatibility.
    pub backend: String,

    /// All backends through which this GPU was detected.
    pub available_backends: Vec<String>,

    pub driver: Option<String>,
    pub driver_info: Option<String>,
    pub dedicated_vram_bytes: Option<u64>,
}

/// Identifies common GPU manufacturers using PCI vendor IDs.
pub fn identify_manufacturer(vendor_id: u32) -> String {
    match vendor_id {
        0x10DE => "NVIDIA".to_string(),
        0x1002 => "AMD".to_string(),
        0x8086 => "Intel".to_string(),
        0x106B => "Apple".to_string(),
        0x5143 => "Qualcomm".to_string(),
        _ => "Unknown".to_string(),
    }
}

fn classify_device(device_type: wgpu::DeviceType) -> GpuDeviceType {
    match device_type {
        wgpu::DeviceType::IntegratedGpu => GpuDeviceType::Integrated,
        wgpu::DeviceType::DiscreteGpu => GpuDeviceType::Discrete,
        wgpu::DeviceType::VirtualGpu => GpuDeviceType::Virtual,
        wgpu::DeviceType::Cpu => GpuDeviceType::Cpu,
        _ => GpuDeviceType::Other,
    }
}

/// Determines whether two physical adapter records have matching identities.
///
/// Virtual and software adapters are deliberately excluded.
fn same_physical_gpu(a: &GpuInfo, b: &GpuInfo) -> bool {
    let is_physical = |device_type: &GpuDeviceType| {
        matches!(
            device_type,
            GpuDeviceType::Integrated | GpuDeviceType::Discrete
        )
    };

    if !is_physical(&a.device_type) || !is_physical(&b.device_type) {
        return false;
    }

    // Avoid matching adapters when hardware identifiers are unavailable.
    if a.vendor_id == 0 || a.device_id == 0 {
        return false;
    }

    a.vendor_id == b.vendor_id
        && a.device_id == b.device_id
        && a.name.trim().eq_ignore_ascii_case(b.name.trim())
        && a.device_type == b.device_type
}

/// Merges matching physical GPU adapters while retaining backend information.
///
/// Adapters exposed through the same backend are not merged.
fn merge_gpu_adapters(adapters: Vec<GpuInfo>) -> Vec<GpuInfo> {
    let mut merged: Vec<GpuInfo> = Vec::new();

    for adapter in adapters {
        let matching_gpu = merged.iter_mut().find(|existing| {
            same_physical_gpu(existing, &adapter)
                && !existing
                    .available_backends
                    .contains(&adapter.backend)
        });

        if let Some(existing) = matching_gpu {
            existing
                .available_backends
                .push(adapter.backend.clone());

            // Preserve additional driver information if available.
            if existing.driver.is_none() {
                existing.driver = adapter.driver;
            }

            if existing.driver_info.is_none() {
                existing.driver_info = adapter.driver_info;
            }
        } else {
            merged.push(adapter);
        }
    }

    merged
}

/// Enumerates graphics adapters available on the local machine.
///
/// This function performs no network requests.
///
/// Matching physical adapters exposed through different backends
/// are merged into one GPU record.
///
/// Dedicated VRAM remains unavailable because wgpu does not
/// expose a reliable dedicated-memory capacity field.
pub async fn detect_gpus() -> Vec<GpuInfo> {
    let instance = wgpu::Instance::new(
        wgpu::InstanceDescriptor::new_without_display_handle(),
    );

    let adapters = instance
        .enumerate_adapters(wgpu::Backends::all())
        .await;

    let detected: Vec<GpuInfo> = adapters
        .into_iter()
        .map(|adapter| {
            let info = adapter.get_info();
            let backend = format!("{:?}", info.backend);

            GpuInfo {
                name: info.name,
                manufacturer: identify_manufacturer(info.vendor),
                vendor_id: info.vendor,
                device_id: info.device,
                device_type: classify_device(info.device_type),
                backend: backend.clone(),
                available_backends: vec![backend],
                driver: if info.driver.is_empty() {
                    None
                } else {
                    Some(info.driver)
                },
                driver_info: if info.driver_info.is_empty() {
                    None
                } else {
                    Some(info.driver_info)
                },
                dedicated_vram_bytes: None,
            }
        })
        .collect();

    let mut merged = merge_gpu_adapters(detected);

    let memory_info = crate::vram::detect_gpu_memory();

    crate::vram::apply_dedicated_vram(
        &mut merged,
        &memory_info,
    );

    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_gpu(
        name: &str,
        vendor_id: u32,
        device_id: u32,
        device_type: GpuDeviceType,
        backend: &str,
    ) -> GpuInfo {
        GpuInfo {
            name: name.to_string(),
            manufacturer: identify_manufacturer(vendor_id),
            vendor_id,
            device_id,
            device_type,
            backend: backend.to_string(),
            available_backends: vec![backend.to_string()],
            driver: None,
            driver_info: None,
            dedicated_vram_bytes: None,
        }
    }

    #[test]
    fn identifies_common_gpu_manufacturers() {
        assert_eq!(identify_manufacturer(0x10DE), "NVIDIA");
        assert_eq!(identify_manufacturer(0x1002), "AMD");
        assert_eq!(identify_manufacturer(0x8086), "Intel");
        assert_eq!(identify_manufacturer(0x106B), "Apple");
        assert_eq!(identify_manufacturer(0x1234), "Unknown");
    }

    #[test]
    fn gpu_information_can_be_serialized() {
        let gpu = test_gpu(
            "Test GPU",
            0x10DE,
            1234,
            GpuDeviceType::Discrete,
            "Dx12",
        );

        assert!(serde_json::to_string(&gpu).is_ok());
    }

    #[test]
    fn unavailable_vram_is_not_reported_as_zero() {
        let gpu = test_gpu(
            "Test GPU",
            0x1002,
            1234,
            GpuDeviceType::Discrete,
            "Vulkan",
        );

        assert_eq!(gpu.dedicated_vram_bytes, None);
    }

    #[test]
    fn merges_same_physical_gpu_across_backends() {
        let dx12 = test_gpu(
            "Test GPU",
            0x10DE,
            1234,
            GpuDeviceType::Discrete,
            "Dx12",
        );

        let vulkan = test_gpu(
            "Test GPU",
            0x10DE,
            1234,
            GpuDeviceType::Discrete,
            "Vulkan",
        );

        let result = merge_gpu_adapters(vec![dx12, vulkan]);

        assert_eq!(result.len(), 1);
        assert_eq!(
            result[0].available_backends,
            vec!["Dx12".to_string(), "Vulkan".to_string()]
        );
    }

    #[test]
    fn does_not_merge_different_physical_gpus() {
        let gpu_a = test_gpu(
            "GPU A",
            0x10DE,
            1234,
            GpuDeviceType::Discrete,
            "Dx12",
        );

        let gpu_b = test_gpu(
            "GPU B",
            0x10DE,
            5678,
            GpuDeviceType::Discrete,
            "Vulkan",
        );

        let result = merge_gpu_adapters(vec![gpu_a, gpu_b]);

        assert_eq!(result.len(), 2);
    }

    #[test]
    fn does_not_merge_virtual_adapters() {
        let virtual_a = test_gpu(
            "Virtual GPU",
            0x10DE,
            1234,
            GpuDeviceType::Virtual,
            "Dx12",
        );

        let virtual_b = test_gpu(
            "Virtual GPU",
            0x10DE,
            1234,
            GpuDeviceType::Virtual,
            "Vulkan",
        );

        let result = merge_gpu_adapters(vec![virtual_a, virtual_b]);

        assert_eq!(result.len(), 2);
    }

    #[test]
    fn does_not_merge_same_backend_entries() {
        let gpu_a = test_gpu(
            "Test GPU",
            0x10DE,
            1234,
            GpuDeviceType::Discrete,
            "Dx12",
        );

        let gpu_b = gpu_a.clone();

        let result = merge_gpu_adapters(vec![gpu_a, gpu_b]);

        assert_eq!(result.len(), 2);
    }
}
