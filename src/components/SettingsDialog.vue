<script setup lang="ts">
import { computed, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useSettingsStore } from "@/stores/settingsStore";

const props = defineProps<{ modelValue: boolean }>();
const emit = defineEmits<{ "update:modelValue": [v: boolean] }>();

const store = useSettingsStore();
const s = computed(() => store.settings);
const tooling = computed(() => store.tooling);
const cfg = computed(() => store.appConfig);

function close(): void {
  emit("update:modelValue", false);
}

async function pickDir(): Promise<void> {
  const dir = await open({ directory: true, multiple: false });
  if (typeof dir === "string") s.value.output_directory = dir;
}

async function pickExe(target: "ffmpeg" | "ffprobe"): Promise<void> {
  const exe = await open({
    multiple: false,
    filters: [{ name: "執行檔", extensions: ["exe"] }],
  });
  if (typeof exe === "string") {
    if (target === "ffmpeg") cfg.value.ffmpeg_path = exe;
    else cfg.value.ffprobe_path = exe;
    await store.saveAppConfig();
  }
}

async function clearPath(target: "ffmpeg" | "ffprobe"): Promise<void> {
  if (target === "ffmpeg") cfg.value.ffmpeg_path = null;
  else cfg.value.ffprobe_path = null;
  await store.saveAppConfig();
}

async function resetBundled(): Promise<void> {
  await store.resetAppConfig();
}

const srcLabel = (k: string) => (k === "bundled" ? "內建" : k === "path" ? "系統 PATH" : k === "custom" ? "自訂" : "未找到");

watch(
  () => props.modelValue,
  (open_) => {
    if (open_) void store.loadAppConfig();
  },
);
</script>

<template>
  <Teleport to="body">
    <div v-if="props.modelValue" class="overlay" @click.self="close">
      <div class="dialog card">
        <header class="dlg-head">
          <h2>設定</h2>
          <button class="btn-secondary" @click="close">✕</button>
        </header>

        <div class="dlg-body">
          <!-- 一般 -->
          <div class="group">
            <h3 class="section-title">一般設定</h3>
            <label class="field">預設輸出格式</label>
            <select v-model="s.output_format" class="select">
              <option value="png">PNG（無損）</option>
              <option value="jpeg">JPEG</option>
              <option value="webp">WebP</option>
            </select>
            <div v-if="s.output_format === 'jpeg'" class="mini">
              <label class="field">預設 JPEG q:v</label>
              <input v-model.number="s.jpeg_quality" class="input" type="number" min="1" max="31" />
            </div>
            <label class="field" style="margin-top:10px">預設每秒擷取張數</label>
            <input v-model.number="s.frames_per_second" class="numberbox" type="number" min="0.01" step="0.001" />
            <label class="field" style="margin-top:10px">預設輸出資料夾</label>
            <div class="dir-row">
              <input v-model="s.output_directory" class="input" />
              <button class="btn-secondary" @click="pickDir">瀏覽</button>
            </div>
            <label class="checkbox"><input v-model="store.appPrefs.checkOnLaunch" type="checkbox" />啟動時檢查 FFmpeg</label>
            <label class="checkbox"><input v-model="store.appPrefs.rememberSettings" type="checkbox" />記住上次輸出設定</label>
            <label class="checkbox"><input v-model="s.open_folder_after_completion" type="checkbox" />完成後自動開啟輸出資料夾</label>
          </div>

          <!-- FFmpeg -->
          <div class="group">
            <h3 class="section-title">FFmpeg 設定</h3>

            <div class="path-block">
              <div class="path-head">
                <span>FFmpeg 路徑</span>
                <span class="badge" :class="{ ok: tooling?.ffmpeg_source === 'custom', bundled: tooling?.ffmpeg_source === 'bundled' }">{{ srcLabel(tooling?.ffmpeg_source ?? 'missing') }}</span>
              </div>
              <div class="path-row">
                <input
                  :value="cfg.ffmpeg_path ?? ''"
                  class="input"
                  placeholder="自動使用內建 ffmpeg.exe"
                  @input="cfg.ffmpeg_path = ($event.target as HTMLInputElement).value"
                />
                <button class="btn-secondary" @click="pickExe('ffmpeg')">瀏覽</button>
                <button v-if="cfg.ffmpeg_path" class="btn-secondary" @click="clearPath('ffmpeg')">清除</button>
              </div>
              <div v-if="tooling?.ffmpeg_path" class="resolved" :title="tooling.ffmpeg_path">實際使用：{{ tooling.ffmpeg_path }}</div>
            </div>

            <div class="path-block">
              <div class="path-head">
                <span>FFprobe 路徑</span>
                <span class="badge" :class="{ ok: tooling?.ffprobe_source === 'custom', bundled: tooling?.ffprobe_source === 'bundled' }">{{ srcLabel(tooling?.ffprobe_source ?? 'missing') }}</span>
              </div>
              <div class="path-row">
                <input
                  :value="cfg.ffprobe_path ?? ''"
                  class="input"
                  placeholder="自動使用內建 ffprobe.exe"
                  @input="cfg.ffprobe_path = ($event.target as HTMLInputElement).value"
                />
                <button class="btn-secondary" @click="pickExe('ffprobe')">瀏覽</button>
                <button v-if="cfg.ffprobe_path" class="btn-secondary" @click="clearPath('ffprobe')">清除</button>
              </div>
              <div v-if="tooling?.ffprobe_path" class="resolved" :title="tooling.ffprobe_path">實際使用：{{ tooling.ffprobe_path }}</div>
            </div>

            <div class="ff-actions">
              <button class="btn-secondary" @click="store.saveAppConfig()">儲存並檢查</button>
              <button class="btn-secondary" @click="resetBundled">還原內建版本</button>
              <button class="btn-secondary" @click="store.refreshTooling()">重新檢查</button>
            </div>
            <div class="ver" v-if="tooling?.ffmpeg_version">{{ tooling.ffmpeg_version }}</div>
          </div>

          <!-- 效能 -->
          <div class="group">
            <h3 class="section-title">效能設定（規格 §18.4，第一版建議預設）</h3>
            <label class="field">FFmpeg thread 數量（0=自動）</label>
            <input v-model.number="s.threads" class="numberbox" type="number" min="0" max="64" />
            <label class="checkbox" style="margin-top:10px">
              <input v-model="s.use_hardware_decode" type="checkbox" />啟用硬體解碼（實驗）
            </label>
          </div>

          <!-- 影像前處理（P2，傳統 CV） -->
          <div class="group">
            <h3 class="section-title">輸出影像前處理</h3>
            <label class="checkbox"><input v-model="s.exclude_black" type="checkbox" />排除黑畫面</label>
            <div v-if="s.exclude_black" class="mini">
              <label class="field">黑畫面亮度閾值（0–32）</label>
              <input v-model.number="s.black_threshold" class="input" type="number" min="0" max="64" />
            </div>
            <label class="checkbox" style="margin-top:10px"><input v-model="s.exclude_blurry" type="checkbox" />排除模糊畫面（Laplacian 變異數）</label>
            <div v-if="s.exclude_blurry" class="mini">
              <label class="field">變異數閾值（低於則排除）</label>
              <input v-model.number="s.blurry_threshold" class="input" type="number" min="1" step="1" />
            </div>
            <label class="checkbox" style="margin-top:10px"><input v-model="s.exclude_duplicate" type="checkbox" />移除相似畫面（感知雜湊 pHash）</label>
            <div v-if="s.exclude_duplicate" class="mini">
              <label class="field">漢明距離閾值（小於則合併）</label>
              <input v-model.number="s.duplicate_threshold" class="input" type="number" min="1" max="64" />
            </div>
          </div>
        </div>

        <footer class="dlg-foot">
          <button class="btn-secondary" @click="close">關閉</button>
        </footer>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.overlay {
  position: fixed; inset: 0; z-index: 50;
  background: rgba(2, 8, 14, .65);
  display: flex; align-items: center; justify-content: center;
  backdrop-filter: blur(2px);
}
.dialog {
  width: min(620px, 92vw);
  max-height: 88vh;
  display: flex; flex-direction: column;
  background: var(--c-panel);
  border: 1px solid var(--c-cyan);
  box-shadow: 0 12px 48px rgba(0, 0, 0, .6);
}
.dlg-head { display: flex; justify-content: space-between; align-items: center; border-bottom: 1px solid var(--c-border); padding-bottom: 12px; margin-bottom: 14px; }
.dlg-head h2 { margin: 0; color: var(--c-cyan); font-size: 18px; }
.dlg-body { overflow-y: auto; display: flex; flex-direction: column; gap: 22px; padding-right: 4px; }
.group { display: flex; flex-direction: column; gap: 6px; }
.dir-row { display: flex; gap: 10px; }
.dir-row .input { flex: 1; }
.mini { padding-left: 26px; display: flex; flex-direction: column; gap: 4px; margin: 4px 0; }
.info-row { display: flex; justify-content: space-between; color: var(--c-text-secondary); font-size: 13px; }
.info-val { color: var(--c-text-primary); font-size: 11px; word-break: break-all; margin-bottom: 8px; }
.ver { color: var(--c-text-secondary); font-size: 11px; margin-top: 8px; }
.path-block { margin-bottom: 14px; }
.path-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; color: var(--c-text-primary); font-size: 13px; }
.badge { font-size: 11px; padding: 2px 9px; border-radius: 99px; border: 1px solid var(--c-border); color: var(--c-text-secondary); }
.badge.ok { color: var(--c-cyan); border-color: var(--c-cyan); }
.badge.bundled { color: var(--c-success); border-color: var(--c-success); }
.path-row { display: flex; gap: 8px; }
.path-row .input { flex: 1; }
.resolved { color: var(--c-text-secondary); font-size: 11px; margin-top: 4px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.ff-actions { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 4px; }
.dlg-foot { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; border-top: 1px solid var(--c-border); padding-top: 12px; }
</style>