<script setup lang="ts">
import { computed, watch } from "vue";
import { useSettingsStore } from "@/stores/settingsStore";
import type { VideoInfo } from "@/types/extraction";
import { estimateFrameCount } from "@/types/extraction";
import { formatFps, formatNumber, secondsToTimecode, timecodeToSeconds } from "@/composables/formatters";

const props = defineProps<{ video: VideoInfo | null; playheadSeconds?: number }>();
const settings = useSettingsStore();
const s = computed(() => settings.settings);

const sourceFps = computed(() => props.video?.source_fps ?? 0);
const hasFps = computed(() => sourceFps.value > 0);

const fpsTooHigh = computed(
  () => hasFps.value && s.value.frames_per_second > sourceFps.value,
);

const fpsPresets = [0.01, 0.1, 0.5, 1, 2, 5, 10, 30];

function applyPreset(v: number): void {
  s.value.frames_per_second = v;
}

// 基於影片 FPS 的推薦分檔（規格 §7.3 / FR-006）
const recommendedFps = computed<{ label: string; value: number; tip: string }[]>(() => {
  if (!hasFps.value) return [];
  const f = sourceFps.value;
  const entries: { label: string; value: number; tip: string }[] = [];
  // 1 張/秒為最常見預設（規格 §7.3）
  entries.push({ label: "1 張/秒", value: 1, tip: "建議預設" });
  if (f >= 2) entries.push({ label: `½ fps（${(f / 2).toFixed(2)}）`, value: f / 2, tip: "每 2 幀取 1" });
  if (f >= 4) entries.push({ label: `¼ fps（${(f / 4).toFixed(2)}）`, value: f / 4, tip: "每 4 幀取 1" });
  entries.push({ label: `原始 fps（${f.toFixed(2)}）`, value: f, tip: "全部幀" });
  // 去重並四捨五入至 3 位
  const seen = new Set<number>();
  return entries
    .map((e) => ({ ...e, value: Math.round(e.value * 1000) / 1000 }))
    .filter((e) => {
      const k = Math.round(e.value * 1000);
      if (seen.has(k)) return false;
      seen.add(k);
      return true;
    });
});

function useVideoFps(): void {
  if (hasFps.value) s.value.frames_per_second = sourceFps.value;
}

const recommendedNote = computed(() => {
  if (!hasFps.value) return null;
  const f = sourceFps.value;
  if (f < 1) return `偵測到影片幀率極低（${formatFps(f)}），建議直接採用原始幀率。`;
  return `偵測到影片為 ${formatFps(f)}。預設 1 張/秒已足夠；若要更高頻率，最高不應超過 ${f.toFixed(2)}。`;
});

// === 擷取範圍（規格 §7.5）：-ss / -to 已在後端實作，這裡補上操作入口 ===
const duration = computed(() => props.video?.duration_seconds ?? 0);

const startText = computed(() => secondsToTimecode(s.value.start_time_seconds));
const endText = computed(() =>
  s.value.end_time_seconds === null ? "" : secondsToTimecode(s.value.end_time_seconds),
);

// 時間欄位在 change（失焦／Enter）時才套用，不要每敲一個字就解析——
// 否則輸入中的 "00:00:1" 會被判為無效而把欄位值搶回去。
// 寬鬆解析：純數字視為秒數，其餘走 HH:MM:SS.mmm。
function parseTimeInput(raw: string): number | null {
  const t = raw.trim();
  if (!t) return null;
  if (/^\d+(\.\d+)?$/.test(t)) return Number(t);
  return timecodeToSeconds(t);
}

function commitStart(e: Event): void {
  const el = e.target as HTMLInputElement;
  const parsed = parseTimeInput(el.value);
  s.value.start_time_seconds = parsed === null ? 0 : clampToDuration(parsed);
  el.value = startText.value; // 統一回正規格式
}

function commitEnd(e: Event): void {
  const el = e.target as HTMLInputElement;
  const parsed = parseTimeInput(el.value);
  s.value.end_time_seconds = parsed === null ? null : clampToDuration(parsed);
  el.value = endText.value;
}

function clampToDuration(v: number): number {
  const d = duration.value;
  const max = d > 0 ? d : v;
  return Math.max(0, Math.min(max, v));
}

function setStartFromPlayhead(): void {
  s.value.start_time_seconds = clampToDuration(props.playheadSeconds ?? 0);
}
function setEndFromPlayhead(): void {
  s.value.end_time_seconds = clampToDuration(props.playheadSeconds ?? 0);
}
function clearRange(): void {
  s.value.start_time_seconds = 0;
  s.value.end_time_seconds = null;
}

const rangeInvalid = computed(() => {
  const end = s.value.end_time_seconds;
  return end !== null && end <= s.value.start_time_seconds;
});

// 擷取設定會存在 localStorage，包含時間範圍。
// 換成另一部（可能更短的）影片時，舊範圍若超出長度就必須收回，
// 否則會悄悄套用一個對這部影片無意義的區間。
watch(
  () => props.video?.input_path,
  () => {
    const d = duration.value;
    if (d <= 0) return;
    if (s.value.start_time_seconds >= d) s.value.start_time_seconds = 0;
    if (s.value.end_time_seconds !== null && s.value.end_time_seconds > d) {
      s.value.end_time_seconds = null;
    }
  },
);

// === 執行前預估（規格 §11.1 / §12.1）===
const estimatedFrames = computed(() => {
  if (!props.video) return 0;
  return estimateFrameCount(s.value, props.video);
});
const estimateRough = computed(
  () => s.value.mode === "keyframes" || s.value.mode === "scenechange",
);
</script>

<template>
  <section class="card">
    <h3 class="section-title">擷取設定</h3>

    <label class="field">每秒擷取幾張照片</label>
    <div class="fps-row">
      <input
        v-model.number="s.frames_per_second"
        class="numberbox"
        type="number"
        min="0.01"
        step="0.001"
      />
      <button
        v-if="hasFps"
        class="btn-secondary fps-btn"
        :title="`設為影片原始 FPS（${sourceFps.toFixed(2)}）`"
        @click="useVideoFps"
      >設為影片 FPS</button>
    </div>
    <p class="hint">例如：1 表示每秒 1 張；0.5 表示每 2 秒 1 張</p>

    <!-- 影片 FPS 偵測結果 -->
    <div v-if="hasFps" class="detect-info">
      <span class="detect-badge">偵測：{{ formatFps(sourceFps) }}</span>
      <span v-if="recommendedNote" class="detect-note">{{ recommendedNote }}</span>
    </div>

    <!-- 推薦分檔 -->
    <div v-if="recommendedFps.length" class="presets rec">
      <span class="rec-label">推薦</span>
      <button
        v-for="r in recommendedFps"
        :key="r.label"
        class="chip rec-chip"
        :class="{ on: Math.abs(s.frames_per_second - r.value) < 1e-3 }"
        :title="r.tip"
        @click="applyPreset(r.value)"
      >{{ r.label }}</button>
    </div>

    <!-- 通用預設 -->
    <div class="presets">
      <span class="rec-label">常用</span>
      <button
        v-for="p in fpsPresets"
        :key="p"
        class="chip"
        :class="{ on: Math.abs(s.frames_per_second - p) < 1e-9 }"
        @click="applyPreset(p)"
      >{{ p }}</button>
    </div>
    <p v-if="fpsTooHigh" class="warn">
      設定值高於來源影片幀率。重複擷取不會產生更多不同畫面。
    </p>

    <label class="field" style="margin-top:14px">擷取模式</label>
    <select v-model="s.mode" class="select">
      <option value="fps">依每秒張數</option>
      <option value="everynseconds">每隔 N 秒一張</option>
      <option value="everynframes">每隔 N 幀一張</option>
      <option value="keyframes">僅關鍵幀</option>
      <option value="scenechange">場景變化點</option>
    </select>
    <div v-if="s.mode !== 'fps'" class="row" style="margin-top:10px">
      <template v-if="s.mode === 'everynseconds'">
        <label class="field" style="margin:0">每隔秒數</label>
        <input v-model.number="s.mode_n" class="input" type="number" min="1" step="1" />
      </template>
      <template v-else-if="s.mode === 'everynframes'">
        <label class="field" style="margin:0">每隔幀數</label>
        <input v-model.number="s.mode_n" class="input" type="number" min="1" step="1" />
      </template>
      <template v-else-if="s.mode === 'scenechange'">
        <label class="field" style="margin:0">場景閾值 (0–1)</label>
        <input v-model.number="s.scene_threshold" class="input" type="number" min="0.01" max="1" step="0.01" />
      </template>
    </div>

    <label class="field" style="margin-top:14px">擷取解析度</label>
    <select v-model="s.preserve_original_resolution" class="select">
      <option :value="true">最高解析度（保留影片原始尺寸）</option>
      <option :value="false">自訂縮放（進階設定）</option>
    </select>

    <label class="checkbox" style="margin-top:14px">
      <input v-model="s.auto_rotate" type="checkbox" />自動套用影片旋轉資訊
    </label>

    <!-- 擷取範圍 -->
    <label class="field" style="margin-top:14px">擷取範圍（留空＝整部影片）</label>
    <div class="range-grid">
      <span class="range-lbl">開始</span>
      <input
        :value="startText"
        class="input tc"
        placeholder="00:00:00.000"
        title="可輸入 00:01:30.500 或直接輸入秒數"
        @change="commitStart"
        @keyup.enter="commitStart"
      />
      <button
        class="btn-secondary tiny"
        :disabled="!video"
        title="設為目前預覽的時間點"
        @click="setStartFromPlayhead"
      >↱ 目前</button>

      <span class="range-lbl">結束</span>
      <input
        :value="endText"
        class="input tc"
        :placeholder="secondsToTimecode(duration)"
        title="留空＝到影片結尾。可輸入 00:01:30.500 或直接輸入秒數"
        @change="commitEnd"
        @keyup.enter="commitEnd"
      />
      <button
        class="btn-secondary tiny"
        :disabled="!video"
        title="設為目前預覽的時間點"
        @click="setEndFromPlayhead"
      >↱ 目前</button>
    </div>
    <div class="range-actions">
      <button class="btn-secondary tiny" @click="clearRange">清除範圍</button>
      <span v-if="rangeInvalid" class="range-err">結束時間必須晚於開始時間</span>
    </div>

    <!-- 畫面篩選（輸出後自動排除不要的畫面） -->
    <label class="field" style="margin-top:14px">畫面篩選（擷取完成後自動排除）</label>
    <label class="checkbox">
      <input v-model="s.exclude_black" type="checkbox" />排除黑畫面
    </label>
    <div v-if="s.exclude_black" class="thr-row">
      <span class="range-lbl">亮度門檻</span>
      <input v-model.number="s.black_threshold" class="input tc" type="number" min="1" max="255" step="1" />
      <span class="hint inline">平均亮度低於此值即排除（0–255）</span>
    </div>
    <label class="checkbox">
      <input v-model="s.exclude_blurry" type="checkbox" />排除模糊畫面
    </label>
    <div v-if="s.exclude_blurry" class="thr-row">
      <span class="range-lbl">清晰度門檻</span>
      <input v-model.number="s.blurry_threshold" class="input tc" type="number" min="1" step="10" />
      <span class="hint inline">數值越大篩掉越多；100 為一般起點</span>
    </div>
    <label class="checkbox">
      <input v-model="s.exclude_duplicate" type="checkbox" />排除重複／相似畫面
    </label>
    <div v-if="s.exclude_duplicate" class="thr-row">
      <span class="range-lbl">差異門檻</span>
      <input v-model.number="s.duplicate_threshold" class="input tc" type="number" min="1" max="64" step="1" />
      <span class="hint inline">與前一張差異小於此值即視為重複（1–64）</span>
    </div>

    <!-- 執行前預估 -->
    <div v-if="video" class="estimate">
      預估輸出
      <strong>{{ formatNumber(estimatedFrames) }}</strong> 張
      <span v-if="estimateRough" class="hint inline">（此模式僅能粗估，實際以影片內容為準）</span>
    </div>
  </section>
</template>

<style scoped>
.fps-row { display: flex; gap: 8px; align-items: stretch; }
.fps-row .numberbox { flex: 1; }
.fps-btn { white-space: nowrap; }
.presets { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 10px; }
.presets.rec { margin-top: 8px; }
.rec-label { color: var(--c-text-secondary); font-size: 11px; margin-right: 4px; }
.chip {
  background: #030b12;
  color: var(--c-text-secondary);
  border: 1px solid var(--c-border);
  border-radius: 99px;
  padding: 4px 12px;
  font-size: 12px;
  cursor: pointer;
}
.chip.on { background: var(--c-cyan); color: #02121b; border-color: var(--c-cyan); font-weight: 600; }
.rec-chip { border-color: var(--c-cyan); color: var(--c-cyan-soft); }
.rec-chip.on { background: var(--c-cyan); color: #02121b; }
.detect-info {
  display: flex; flex-wrap: wrap; align-items: center; gap: 10px;
  background: rgba(0, 217, 255, .06);
  border: 1px solid rgba(0, 217, 255, .35);
  border-radius: 8px;
  padding: 8px 12px;
  margin-top: 10px;
}
.detect-badge {
  color: var(--c-cyan);
  font-weight: 600;
  font-size: 13px;
  background: rgba(0, 217, 255, .12);
  padding: 2px 10px;
  border-radius: 99px;
}
.detect-note { color: var(--c-text-secondary); font-size: 12px; flex: 1; min-width: 180px; }
.warn {
  color: #ffd86b;
  background: rgba(255, 216, 107, .08);
  border: 1px solid #ffd86b;
  border-radius: 8px;
  padding: 8px 12px;
  margin-top: 10px;
  font-size: 12px;
}
.range-grid {
  display: grid;
  grid-template-columns: 44px 1fr auto;
  gap: 8px;
  align-items: center;
  margin-top: 6px;
}
.range-lbl { color: var(--c-text-secondary); font-size: 12px; }
.input.tc { font-family: "Consolas", monospace; }
.btn-secondary.tiny { padding: 4px 10px; font-size: 12px; white-space: nowrap; }
.range-actions { display: flex; align-items: center; gap: 10px; margin-top: 8px; }
.range-err { color: var(--c-danger); font-size: 12px; }
.thr-row {
  display: grid;
  grid-template-columns: 70px 90px 1fr;
  gap: 8px;
  align-items: center;
  margin: 4px 0 8px 22px;
}
.hint.inline { margin: 0; font-size: 11px; }
.estimate {
  margin-top: 14px;
  padding: 8px 12px;
  border: 1px solid var(--c-border);
  border-radius: 8px;
  background: #030b12;
  color: var(--c-text-secondary);
  font-size: 12px;
}
.estimate strong { color: var(--c-cyan); font-size: 14px; }
.row { display: flex; gap: 10px; align-items: center; }
.row .input { max-width: 120px; }
</style>