
export function formatBytes(bytes: number): string {
    if (bytes <= 0) return "0 GB";

    const gb = bytes / (1024 ** 3);

    return `${gb.toFixed(2)} GB`;
}

export function formatPercentage(
    used: number,
    total: number
): number {
    if (total <= 0) return 0;

    return Math.min(100, Math.max(0, (used / total) * 100));
}
