export interface Conversation {
    id: number;
    title: string;
    created_at: number;
    updated_at: number;
}

export interface PersistedMessage {
    id: number;
    conversation_id: number;
    role: "system" | "user" | "assistant" | "tool";
    content: string;
    created_at: number;
}
export interface HardwareProfile {
    operating_system: string;
    os_version: string | null;
    kernel_version: string | null;
    hostname: string | null;

    cpu_brand: string;
    cpu_architecture: string;
    logical_cpu_count: number;
    physical_cpu_cores: number | null;

    total_memory_bytes: number;
    available_memory_bytes: number;

    storage_volumes: StorageVolume[];
    gpus: GpuInfo[];
}

export interface StorageVolume {
    name: string;
    mount_point: string;
    file_system: string;
    disk_kind: string;
    total_space_bytes: number;
    available_space_bytes: number;
    is_removable: boolean;
}

export type GpuDeviceType =
    | "Integrated"
    | "Discrete"
    | "Virtual"
    | "Cpu"
    | "Other";

export interface GpuInfo {
    name: string;
    manufacturer: string;
    vendor_id: number;
    device_id: number;
    device_type: GpuDeviceType;
    backend: string;
    available_backends: string[];
    driver: string | null;
    driver_info: string | null;
    dedicated_vram_bytes: number | null;
}

export type ContextPriority = "high" | "medium" | "low" | "exclude";

export interface ContextItem {
    id: number;
    conversation_id: number;
    message_id: number;
    role: string;
    content: string;
    priority: ContextPriority;
}

export interface ContextStats {
    estimated_tokens: number;
    available_tokens: number;
    max_tokens: number;
    reserved_output_tokens: number;
    utilization_percent: number;
    removed_messages: number;
    truncated: boolean;
}