<script setup lang="ts">
import { computed } from "vue";
import type { VideoInfo } from "@/types/extraction";
import { secondsToTimecode, formatBytes, formatFps } from "@/composables/formatters";

const props = defineProps<{ video: VideoInfo | null }>();

const rows = computed(() => {
  const v = props.video;
  return [
    { label: "檔案名稱", value: v?.filename ?? "尚未上傳" },
    { label: "解析度", value: v ? `${v.width} × ${v.height}` : "-" },
    { label: "影片長度", value: v ? secondsToTimecode(v.duration_seconds) : "-" },
    { label: "原始 FPS", value: v ? formatFps(v.source_fps) : "-" },
    { label: "檔案大小", value: v ? formatBytes(v.file_size_bytes) : "-" },
    { label: "編碼格式", value: v?.codec_name?.toUpperCase() ?? "-" },
  ];
});
</script>

<template>
  <section class="card">
    <h3 class="section-title">影片資訊</h3>
    <div class="grid">
      <template v-for="(r, i) in rows" :key="r.label">
        <div class="lbl" :class="{ first: i % 2 === 0 }">{{ r.label }}</div>
        <div class="val">{{ r.value }}</div>
      </template>
    </div>
    <p v-if="video?.has_hdr" class="hdr-badge">HDR 偵測到</p>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: 110px 1fr 110px 1fr;
  gap: 11px 16px;
}
.lbl { color: var(--c-text-secondary); }
.val { color: var(--c-text-primary); }
.hdr-badge {
  display: inline-block;
  margin: 12px 0 0;
  padding: 2px 10px;
  border: 1px solid var(--c-cyan);
  border-radius: 99px;
  color: var(--c-cyan);
  font-size: 12px;
}
</style>