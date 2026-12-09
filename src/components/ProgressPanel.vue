<script setup lang="ts">
import { computed } from "vue";
import type { ExtractionJob } from "@/types/extraction";
import { secondsToTimecode, formatNumber } from "@/composables/formatters";

const props = defineProps<{ job: ExtractionJob | null; totalDurationSeconds: number }>();

const pct = computed(() => Math.round(props.job?.progress_percent ?? 0));
const done = computed(() => props.job?.current_output_frame ?? 0);
const total = computed(() => props.job?.estimated_output_frames ?? 0);
const elapsed = computed(() => props.job?.elapsed_seconds ?? 0);
// progress_percent 的單位是 0–100。先前寫成 (1 - progress_percent)，
// 使剩餘時間永遠是負值、畫面上固定顯示 00:00:00.000。
const remaining = computed(() => {
  const j = props.job;
  if (!j || j.phase !== "extracting") return null;
  if (j.progress_percent <= 0 || j.elapsed_seconds <= 0) return null;
  return (j.elapsed_seconds / j.progress_percent) * (100 - j.progress_percent);
});
const preprocessing = computed(() => props.job?.phase === "preprocessing");
const statusText = computed(() => {
  const j = props.job;
  if (!j) return "就緒";
  switch (j.status) {
    case "pending": return "等待中";
    case "analyzing": return "分析中…";
    case "running":
      return preprocessing.value
        ? "前處理中（篩選畫面）…"
        : `處理中 ${secondsToTimecode(elapsed.value)}`;
    case "completed": return "已完成";
    case "cancelled": return "已取消";
    case "failed": return "錯誤";
    default: return "就緒";
  }
});
</script>

<template>
  <section class="card progress-card">
    <div class="top-row">
      <div class="status-dot" :class="job?.status ?? 'idle'" />
      <span class="status-text">{{ statusText }}</span>
      <span class="pct">{{ pct }}%</span>
    </div>
    <div class="progress"><div class="bar" :style="{ width: pct + '%' }" /></div>
    <div class="bottom-row">
      <span v-if="preprocessing">篩選畫面中 {{ pct }}%</span>
      <span v-else>已輸出 {{ formatNumber(done) }} / {{ formatNumber(total) }} 張</span>
      <span v-if="remaining !== null && job?.status === 'running'">
        預估剩餘 {{ secondsToTimecode(remaining) }}
      </span>
      <span v-else-if="job?.error_message" class="err" :title="job.error_message">
        {{ job.error_message }}
      </span>
    </div>
  </section>
</template>

<style scoped>
.progress-card { display: flex; flex-direction: column; gap: 10px; }
.top-row { display: flex; align-items: center; gap: 10px; }
.status-dot {
  width: 9px; height: 9px; border-radius: 50%;
  background: var(--c-text-secondary);
}
.status-dot.running { background: var(--c-cyan); animation: pulse 1.2s infinite; }
.status-dot.completed { background: var(--c-success); }
.status-dot.failed { background: var(--c-danger); }
.status-dot.cancelled { background: var(--c-text-secondary); }
.status-dot.pending { background: #ffd86b; }
.status-dot.running.pre { background: #ffd86b; }
@keyframes pulse { 0%,100% { opacity:1 } 50% { opacity:.4 } }
.status-text { color: var(--c-text-secondary); font-size: 13px; }
.pct { margin-left: auto; color: var(--c-text-primary); font-weight: 600; }
.bottom-row { display: flex; justify-content: space-between; color: var(--c-text-secondary); font-size: 12px; }
.err { color: var(--c-danger); max-width: 60%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>