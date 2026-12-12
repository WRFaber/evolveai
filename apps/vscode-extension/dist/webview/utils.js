"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.formatBytes = formatBytes;
exports.formatPercentage = formatPercentage;
function formatBytes(bytes) {
    if (bytes <= 0)
        return "0 GB";
    const gb = bytes / (1024 ** 3);
    return `${gb.toFixed(2)} GB`;
}
function formatPercentage(used, total) {
    if (total <= 0)
        return 0;
    return Math.min(100, Math.max(0, (used / total) * 100));
}
//# sourceMappingURL=utils.js.map