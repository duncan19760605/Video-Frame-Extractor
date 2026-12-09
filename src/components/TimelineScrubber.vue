<script setup lang="ts">
import { ref, watch, onMounted, onBeforeUnmount, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";
import { secondsToTimecode } from "@/composables/formatters";

const props = defineProps<{
  videoPath: string;
  durationSeconds: number;
  modelValue: number;
}>();
const emit = defineEmits<{ "update:modelValue": [v: number] }>();

const thumbs = ref<string[]>([]);
const loading = ref(false);
const error = ref<string | null>(null);
const trackRef = ref<HTMLDivElement | null>(null);
const dragging = ref(false);

const thumbUrls = computed(() => thumbs.value.map((p) => convertFileSrc(p)));

let thumbSeq = 0;

async function loadThumbs(): Promise<void> {
  if (!props.videoPath || props.durationSeconds <= 0) {
    thumbs.value = [];
    return;
  }
  const seq = ++thumbSeq;
  thumbs.value = [];
  loading.value = true;
  error.value = null;
  try {
    const paths = await invoke<string[]>("extract_timeline_thumbs", {
      videoPath: props.videoPath,
      durationSeconds: props.durationSeconds,
      thumbnailCount: 10,
      maxWidth: 160,
    });
    if (seq !== thumbSeq) return; // 已換片，丟棄這批縮圖
    thumbs.value = paths;
  } catch (e) {
    if (seq !== thumbSeq) return;
    error.value = String(e);
  } finally {
    if (seq === thumbSeq) loading.value = false;
  }
}

onMounted(loadThumbs);
// durationSeconds 來自 ffprobe，可能比 videoPath 晚到，兩者都要監看
watch(() => [props.videoPath, props.durationSeconds], loadThumbs);

function pickFromClientX(clientX: number): void {
  const el = trackRef.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
  const t = ratio * props.durationSeconds;
  emit("update:modelValue", t);
}

function onDown(e: MouseEvent): void {
  dragging.value = true;
  pickFromClientX(e.clientX);
  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
}
function onMove(e: MouseEvent): void {
  if (dragging.value) pickFromClientX(e.clientX);
}
function onUp(): void {
  dragging.value = false;
  window.removeEventListener("mousemove", onMove);
  window.removeEventListener("mouseup", onUp);
}

// 拖曳中若元件被卸載（例如換片重繪），window 上的監聽必須收回
onBeforeUnmount(() => {
  thumbSeq++;
  window.removeEventListener("mousemove", onMove);
  window.removeEventListener("mouseup", onUp);
});

const playheadLeft = computed(() => {
  if (props.durationSeconds <= 0) return "0%";
  return `${(props.modelValue / props.durationSeconds) * 100}%`;
});
</script>

<template>
  <div class="timeline">
    <div class="track" ref="trackRef" @mousedown="onDown">
      <div class="thumbs">
        <img
          v-for="(u, i) in thumbUrls"
          :key="i"
          :src="u"
          class="thumb"
          alt=""
          draggable="false"
        />
      </div>
      <div v-if="loading" class="overlay-msg">載入縮圖中…</div>
      <div v-else-if="error" class="overlay-msg err" :title="error">無法載入縮圖</div>
      <div v-else-if="!thumbs.length" class="overlay-msg">—</div>
      <div class="playhead" :style="{ left: playheadLeft }" />
    </div>
    <div class="time-row">
      <span>00:00:00.000</span>
      <span class="cur">{{ secondsToTimecode(modelValue) }}</span>
      <span>{{ secondsToTimecode(durationSeconds) }}</span>
    </div>
  </div>
</template>

<style scoped>
.timeline { display: flex; flex-direction: column; gap: 6px; }
.track {
  position: relative;
  height: 56px;
  background: #030b12;
  border: 1px solid var(--c-border);
  border-radius: 8px;
  overflow: hidden;
  cursor: pointer;
}
.thumbs { display: flex; height: 100%; }
.thumb { flex: 1; min-width: 0; height: 100%; object-fit: cover; }
.overlay-msg {
  position: absolute; inset: 0;
  display: flex; align-items: center; justify-content: center;
  color: var(--c-text-secondary); font-size: 12px;
  background: rgba(3, 11, 18, .8);
}
.overlay-msg.err { color: var(--c-danger); }
.playhead {
  position: absolute; top: -2px; bottom: -2px;
  width: 2px; background: var(--c-cyan);
  box-shadow: 0 0 6px var(--c-cyan);
  pointer-events: none;
}
.playhead::before {
  content: ""; position: absolute; top: -4px; left: -5px;
  width: 12px; height: 12px; border-radius: 50%;
  background: var(--c-cyan); box-shadow: 0 0 8px var(--c-cyan);
}
.time-row { display: flex; justify-content: space-between; color: var(--c-text-secondary); font-size: 11px; }
.cur { color: var(--c-cyan); font-weight: 600; }
</style>