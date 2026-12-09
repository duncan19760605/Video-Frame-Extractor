<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{ active?: boolean }>();
const emit = defineEmits<{ select: []; clear: [] }>();

const zoneClass = computed(() => ({ card: true, "drop-zone": true, active: !!props.active }));
</script>

<template>
  <div :class="zoneClass" @click="$emit('select')">
    <div class="dz-inner">
      <div class="dz-icon">⬆</div>
      <p class="dz-title">點擊或拖曳影片到此處上傳</p>
      <p class="dz-hint">支援 mp4、mov、mkv、avi、webm 等 FFmpeg 可讀格式</p>
      <button class="btn-secondary" @click.stop="$emit('select')">選擇影片</button>
    </div>
  </div>
</template>

<style scoped>
.drop-zone {
  cursor: pointer;
  text-align: center;
  transition: border-color .15s, background .15s;
  min-height: 240px;
  display: flex;
  align-items: center;
  justify-content: center;
}
.drop-zone.active {
  border-color: var(--c-cyan);
  background: #030b12;
  box-shadow: 0 0 0 2px var(--c-cyan) inset;
}
.dz-inner { display: flex; flex-direction: column; align-items: center; gap: 10px; }
.dz-icon {
  font-size: 46px;
  color: var(--c-cyan);
  line-height: 1;
  filter: drop-shadow(0 0 8px rgba(0, 217, 255, .4));
}
.dz-title { color: var(--c-text-primary); font-size: 17px; font-weight: 600; margin: 0; }
.dz-hint { color: var(--c-text-secondary); font-size: 13px; margin: 0 0 8px; }
</style>