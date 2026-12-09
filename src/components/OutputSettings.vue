<script setup lang="ts">
import { computed } from "vue";
import { useSettingsStore } from "@/stores/settingsStore";

const settings = useSettingsStore();
const s = computed(() => settings.settings);

const emit = defineEmits<{ pickDirectory: [] }>();
</script>

<template>
  <section class="card">
    <h3 class="section-title">輸出設定</h3>

    <label class="field">輸出格式</label>
    <select v-model="s.output_format" class="select">
      <option value="png">PNG（無損）</option>
      <option value="jpeg">JPEG（高品質）</option>
      <option value="webp">WebP（無損／有損）</option>
    </select>

    <div v-if="s.output_format === 'jpeg'" style="margin-top:10px">
      <label class="field">JPEG 品質 q:v（1 最高，6+ 壓縮明顯）</label>
      <input v-model.number="s.jpeg_quality" class="numberbox" type="number" min="1" max="31" step="1" />
    </div>
    <div v-if="s.output_format === 'webp'" class="checkbox" style="margin-top:10px">
      <input v-model="s.webp_lossless" type="checkbox" />無損 WebP
    </div>

    <label class="field" style="margin-top:14px">輸出資料夾</label>
    <div class="dir-row">
      <input v-model="s.output_directory" class="input" placeholder="./output" />
      <button class="btn-secondary" @click="emit('pickDirectory')">瀏覽</button>
    </div>

    <label class="checkbox" style="margin-top:14px">
      <input v-model="s.create_subfolder" type="checkbox" />依影片名稱建立子資料夾
    </label>
    <label class="checkbox">
      <input v-model="s.create_metadata" type="checkbox" />產生 metadata.json
    </label>
    <label class="checkbox">
      <input v-model="s.open_folder_after_completion" type="checkbox" />完成後開啟輸出資料夾
    </label>
  </section>
</template>

<style scoped>
.dir-row { display: flex; gap: 10px; }
.dir-row .input { flex: 1; }
</style>