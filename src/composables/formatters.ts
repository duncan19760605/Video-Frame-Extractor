export function formatBytes(bytes: number): string {
  if (!bytes || bytes < 0) return "-";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let n = bytes;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return `${n.toFixed(2)} ${units[i]}`;
}

export function formatFps(fps: number): string {
  if (!fps || Number.isNaN(fps)) return "-";
  return `${fps.toFixed(3).replace(/\.?0+$/, "")} fps`;
}

export function secondsToTimecode(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "00:00:00.000";
  const total = Math.floor(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const ms = Math.round((seconds - Math.floor(seconds)) * 1000);
  const mm = ms === 1000 ? 0 : ms;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}.${String(mm).padStart(3, "0")}`;
}

export function timecodeToSeconds(tc: string): number | null {
  const t = tc.trim();
  const match = t.match(/^(?:(\d+):)?(\d{1,2}):(\d{1,2})(?:\.(\d{1,3}))?$/);
  if (!match) return null;
  const h = match[1] ? parseInt(match[1], 10) : 0;
  const m = parseInt(match[2], 10);
  const s = parseInt(match[3], 10);
  let ms = 0;
  if (match[4]) {
    const padded = match[4].padEnd(3, "0").slice(0, 3);
    ms = parseInt(padded, 10);
  }
  if (m >= 60 || s >= 60) return null;
  return h * 3600 + m * 60 + s + ms / 1000;
}

export function formatNumber(n: number): string {
  return n.toLocaleString("en-US");
}