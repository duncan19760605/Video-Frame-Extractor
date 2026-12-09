<script setup lang="ts">
import { ref, watch, onMounted, onBeforeUnmount } from "vue";
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { secondsToTimecode } from "@/composables/formatters";

const props = defineProps<{
  videoPath: string;
  modelValue: number;
}>();

const previewUrl = ref<string | null>(null);
const loading = ref(false);
const error = ref<string | null>(null);
let debounce: number | null = null;
// 每個請求帶一個序號：ffmpeg 回應可能亂序抵達，
// 只有最後一個發出的請求才允許更新畫面，否則會顯示到更早的那一幀。
let requestSeq = 0;

async function loadPreview(time: number): Promise<void> {
  if (!props.videoPath) return;
  const seq = ++requestSeq;
  loading.value = true;
  error.value = null;
  try {
    const path = await invoke<string>("extract_preview_frame", {
      videoPath: props.videoPath,
      timeSeconds: time,
      maxWidth: 480,
    });
    if (seq !== requestSeq) return; // 已有更新的請求，丟棄這次結果
    previewUrl.value = convertFileSrc(path);
  } catch (e) {
    if (seq !== requestSeq) return;
    error.value = String(e);
    previewUrl.value = null;
  } finally {
    if (seq === requestSeq) loading.value = false;
  }
}

function schedule(time: number, delayMs: number): void {
  if (debounce !== null) window.clearTimeout(debounce);
  debounce = window.setTimeout(() => {
    debounce = null;
    void loadPreview(time);
  }, delayMs);
}

// debounce 避免拖曳 scrubber 時連續觸發 FFmpeg
watch(() => props.modelValue, (t) => schedule(t, 200));

// 換影片時立刻重置並重新擷取。
// 先前只監看 modelValue，所以換片後若時間剛好相同（兩者都是 0）就不會重新擷取，
// 畫面會一直留著上一部影片的那一幀。
watch(() => props.videoPath, (path) => {
  requestSeq++; // 讓仍在飛的舊請求失效
  previewUrl.value = null;
  error.value = null;
  loading.value = false;
  if (path) schedule(props.modelValue, 0);
});

onMounted(() => {
  if (props.videoPath) void loadPreview(props.modelValue);
});

// 元件卸載後不該再觸發 ffmpeg
onBeforeUnmount(() => {
  requestSeq++;
  if (debounce !== null) {
    window.clearTimeout(debounce);
    debounce = null;
  }
});
</script>

<template>
  <div class="preview">
    <div class="frame">
      <div v-if="loading" class="msg">擷取預覽中…</div>
      <img v-else-if="previewUrl" :src="previewUrl" alt="預覽" draggable="false" />
      <div v-else-if="error" class="msg err" :title="error">無法擷取預覽</div>
      <div v-else class="msg">拖曳下方時間軸以顯示預覽</div>
    </div>
    <div class="timecode">{{ secondsToTimecode(modelValue) }}</div>
  </div>
</template>

<style scoped>
.preview { display: flex; flex-direction: column; gap: 8px; }
.frame {
  position: relative;
  height: 220px;
  background: #030b12;
  border: 1px solid var(--c-border);
  border-radius: 8px;
  overflow: hidden;
  display: flex; align-items: center; justify-content: center;
}
.frame img { max-width: 100%; max-height: 100%; object-fit: contain; }
.msg { color: var(--c-text-secondary); font-size: 13px; }
.msg.err { color: var(--c-danger); }
.timecode {
  text-align: center;
  color: var(--c-cyan);
  font-family: "Consolas", monospace;
  font-size: 15px;
  font-weight: 600;
  letter-spacing: 1px;
}
</style>