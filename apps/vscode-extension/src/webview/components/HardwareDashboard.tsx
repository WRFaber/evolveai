
import React from "react";
import type { HardwareProfile } from "../types";
import { formatBytes, formatPercentage } from "../utils";

interface Props {
    hardware: HardwareProfile;
    onRefresh: () => void;
    loading: boolean;
}

function Stat({
    label,
    value
}: {
    label: string;
    value: string;
}) {
    return (
        <div className="stat">
            <span className="stat-label">{label}</span>
            <strong>{value}</strong>
        </div>
    );
}

function ProgressBar({ value }: { value: number }) {
    return (
        <div className="progress-track">
            <div
                className="progress-fill"
                style={{ width: `${value}%` }}
            />
        </div>
    );
}

export default function HardwareDashboard({
    hardware,
    onRefresh,
    loading
}: Props) {
    const memoryUsed =
        hardware.total_memory_bytes -
        hardware.available_memory_bytes;

    const memoryPercentage = formatPercentage(
        memoryUsed,
        hardware.total_memory_bytes
    );

    return (
        <div className="dashboard">
            <header className="dashboard-header">
                <div>
                    <h1>Hardware Overview</h1>
                    <p>
                        {hardware.operating_system}
                        {hardware.os_version
                            ? ` ${hardware.os_version}`
                            : ""}
                    </p>
                </div>

                <button onClick={onRefresh} disabled={loading}>
                    {loading ? "Scanning..." : "Refresh"}
                </button>
            </header>

            <section className="dashboard-section">
                <h2>Processor</h2>

                <div className="dashboard-card">
                    <h3>{hardware.cpu_brand}</h3>

                    <div className="stats-grid">
                        <Stat
                            label="Logical processors"
                            value={String(hardware.logical_cpu_count)}
                        />

                        <Stat
                            label="Physical cores"
                            value={
                                hardware.physical_cpu_cores?.toString()
                                ?? "Unknown"
                            }
                        />

                        <Stat
                            label="Architecture"
                            value={hardware.cpu_architecture}
                        />
                    </div>
                </div>
            </section>

            <section className="dashboard-section">
                <h2>Memory</h2>

                <div className="dashboard-card">
                    <div className="stats-grid">
                        <Stat
                            label="Total"
                            value={formatBytes(
                                hardware.total_memory_bytes
                            )}
                        />

                        <Stat
                            label="Used"
                            value={formatBytes(memoryUsed)}
                        />

                        <Stat
                            label="Available"
                            value={formatBytes(
                                hardware.available_memory_bytes
                            )}
                        />
                    </div>

                    <ProgressBar value={memoryPercentage} />

                    <p className="muted">
                        {memoryPercentage.toFixed(1)}% memory used
                    </p>
                </div>
            </section>

            <section className="dashboard-section">
                <h2>Graphics</h2>

                {hardware.gpus.length === 0 ? (
                    <div className="dashboard-card muted">
                        No graphics adapters detected.
                    </div>
                ) : (
                    hardware.gpus.map((gpu, index) => (
                        <div
                            className="dashboard-card"
                            key={`${gpu.vendor_id}-${gpu.device_id}-${index}`}
                        >
                            <h3>{gpu.name}</h3>

                            <div className="stats-grid">
                                <Stat
                                    label="Manufacturer"
                                    value={gpu.manufacturer}
                                />

                                <Stat
                                    label="Type"
                                    value={gpu.device_type}
                                />

                                <Stat
                                    label="Dedicated VRAM"
                                    value={
                                        gpu.dedicated_vram_bytes !== null
                                            ? formatBytes(gpu.dedicated_vram_bytes)
                                            : "Unavailable"
                                    }
                                />

                                <Stat
                                    label="Driver"
                                    value={gpu.driver ?? "Unknown"}
                                />
                            </div>

                            <p className="muted">
                                Backends: {gpu.available_backends.join(", ")}
                            </p>

                            {gpu.driver_info && (
                                <p className="muted">
                                    {gpu.driver_info}
                                </p>
                            )}
                        </div>
                    ))
                )}
            </section>

            <section className="dashboard-section">
                <h2>Storage</h2>

                {hardware.storage_volumes.map((volume, index) => {
                    const used =
                        volume.total_space_bytes -
                        volume.available_space_bytes;

                    const percentage = formatPercentage(
                        used,
                        volume.total_space_bytes
                    );

                    return (
                        <div
                            className="dashboard-card"
                            key={`${volume.mount_point}-${index}`}
                        >
                            <h3>{volume.name || volume.mount_point}</h3>

                            <p className="muted">
                                {volume.mount_point} · {volume.file_system}
                            </p>

                            <ProgressBar value={percentage} />

                            <p className="muted">
                                {formatBytes(used)} used of{" "}
                                {formatBytes(volume.total_space_bytes)}
                                {" · "}
                                {formatBytes(volume.available_space_bytes)} free
                            </p>
                        </div>
                    );
                })}
            </section>

            <section className="dashboard-section">
                <h2>System</h2>

                <div className="dashboard-card">
                    <div className="stats-grid">
                        <Stat
                            label="Hostname"
                            value={hardware.hostname ?? "Unknown"}
                        />

                        <Stat
                            label="Kernel"
                            value={hardware.kernel_version ?? "Unknown"}
                        />
                    </div>
                </div>
            </section>
        </div>
    );
}
