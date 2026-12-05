pub mod vram;
pub mod gpu;

pub use gpu::{GpuDeviceType, GpuInfo};

use serde::{Deserialize, Serialize};
use sysinfo::{Disks, System};

/// Represents an accessible storage volume.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageVolume {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub disk_kind: String,
    pub total_space_bytes: u64,
    pub available_space_bytes: u64,
    pub is_removable: bool,
}

/// Represents the hardware characteristics detected
/// on the local machine.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HardwareProfile {
    pub operating_system: String,
    pub os_version: Option<String>,
    pub kernel_version: Option<String>,
    pub hostname: Option<String>,
    pub cpu_brand: String,
    pub cpu_architecture: String,
    pub logical_cpu_count: usize,
    pub physical_cpu_cores: Option<usize>,
    pub total_memory_bytes: u64,
    pub available_memory_bytes: u64,
    pub storage_volumes: Vec<StorageVolume>,
    pub gpus: Vec<GpuInfo>,
}

impl HardwareProfile {
    /// Detects CPU, memory, operating system, and storage.
    ///
    /// GPU information is not populated by this synchronous method.
    pub fn detect() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        let cpu_brand = system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        let logical_cpu_count = system.cpus().len();

        let physical_cpu_cores = System::physical_core_count();

        let disks = Disks::new_with_refreshed_list();

        let storage_volumes = disks
            .iter()
            .map(|disk| StorageVolume {
                name: disk.name().to_string_lossy().into_owned(),
                mount_point: disk.mount_point().to_string_lossy().into_owned(),
                file_system: disk.file_system().to_string_lossy().into_owned(),
                disk_kind: format!("{:?}", disk.kind()),
                total_space_bytes: disk.total_space(),
                available_space_bytes: disk.available_space(),
                is_removable: disk.is_removable(),
            })
            .collect();

        Self {
            operating_system: System::name()
                .unwrap_or_else(|| "Unknown".to_string()),
            os_version: System::os_version(),
            kernel_version: System::kernel_version(),
            hostname: System::host_name(),
            cpu_brand,
            cpu_architecture: std::env::consts::ARCH.to_string(),
            logical_cpu_count,
            physical_cpu_cores,
            total_memory_bytes: system.total_memory(),
            available_memory_bytes: system.available_memory(),
            storage_volumes,
            gpus: Vec::new(),
        }
    }

    /// Detects all supported hardware, including graphics adapters.
    ///
    /// This function performs no network requests.
    pub async fn detect_all() -> Self {
        let mut profile = Self::detect();
        profile.gpus = gpu::detect_gpus().await;
        profile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_profile_can_be_detected() {
        let profile = HardwareProfile::detect();

        assert!(!profile.operating_system.is_empty());
        assert!(!profile.cpu_architecture.is_empty());
        assert!(profile.logical_cpu_count > 0);
        assert!(profile.total_memory_bytes > 0);
    }

    #[test]
    fn hardware_profile_can_be_serialized() {
        let profile = HardwareProfile::detect();

        assert!(serde_json::to_string(&profile).is_ok());
    }

    #[test]
    fn storage_volumes_have_valid_capacity_values() {
        let profile = HardwareProfile::detect();

        for volume in &profile.storage_volumes {
            assert!(volume.total_space_bytes > 0);
            assert!(volume.available_space_bytes <= volume.total_space_bytes);
        }
    }

    #[test]
    fn synchronous_detection_leaves_gpu_list_empty() {
        let profile = HardwareProfile::detect();

        assert!(profile.gpus.is_empty());
    }
}
