<script setup lang="ts">
import { onMounted, onBeforeUnmount, ref, computed, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open, ask } from "@tauri-apps/plugin-dialog";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { useSettingsStore } from "@/stores/settingsStore";
import { useJobStore } from "@/stores/jobStore";
import type { ProgressEvent } from "@/types/extraction";
import logoUrl from "@/assets/icons/frame-extractor.svg";
import DropZone from "@/components/DropZone.vue";
import VideoInfoPanel from "@/components/VideoInfoPanel.vue";
import ExtractionSettings from "@/components/ExtractionSettings.vue";
import OutputSettings from "@/components/OutputSettings.vue";
import ProgressPanel from "@/components/ProgressPanel.vue";
import JobQueue from "@/components/JobQueue.vue";
import SettingsDialog from "@/components/SettingsDialog.vue";
import PreviewPanel from "@/components/PreviewPanel.vue";
import TimelineScrubber from "@/components/TimelineScrubber.vue";

const settings = useSettingsStore();
const jobs = useJobStore();

const accepting = ref(false);
const settingsOpen = ref(false);
const previewTime = ref(0);
const unlisteners: UnlistenFn[] = [];

onMounted(async () => {
  if (settings.appPrefs.checkOnLaunch) await settings.refreshTooling();

  unlisteners.push(
    await listen<{ paths: string[] }>("tauri://drag-drop", (e) => {
      accepting.value = false;
      if (e.payload?.paths?.length) void jobs.analyzeAndAdd(e.payload.paths);
    }),
    await listen("tauri://drag-enter", () => (accepting.value = true)),
    await listen("tauri://drag-leave", () => (accepting.value = false)),
    await listen<ProgressEvent>("progress", (e) => jobs.applyProgress(e.payload)),
    await listen("job-finished", (e) => {
      jobs.applyFinish(e.payload as Parameters<typeof jobs.applyFinish>[0]);
    }),
  );

  // 關閉視窗：僅在有工作中的 FFmpeg 時才攔截並要求確認（規格 §13.4）。
  // 無工作時不呼叫 preventDefault，讓系統預設關閉行為自然發生（最可靠）。
  // 注意：preventDefault 必須同步呼叫才有效；對話框在背景 async 執行。
  const closeUnlisten = await getCurrentWindow().onCloseRequested((event) => {
    if (!jobs.hasRunning) return; // 無工作 → 直接放行，預設關閉
    event.preventDefault(); // 有工作 → 同步阻止，由下列流程決定是否關閉
    void (async () => {
      const ok = await ask(
        "目前仍有影片正在處理。關閉軟體將終止 FFmpeg 工作，是否繼續？",
        { title: "確認關閉", kind: "warning", okLabel: "關閉", cancelLabel: "取消" },
      );
      if (!ok) return; // 使用者取消，視窗保持開啟
      try {
        await jobs.cancelRunning();
      } finally {
        // destroy 不再觸發 closeRequested，強制關閉且不會遞迴
        // 需要 capabilities 內的 core:window:allow-destroy，否則會被 ACL 拒絕
        try {
          await getCurrentWindow().destroy();
        } catch (e) {
          console.error("關閉視窗失敗（destroy 被拒絕？）", e);
        }
      }
    })();
  });
  unlisteners.push(closeUnlisten);
});

onBeforeUnmount(() => unlisteners.forEach((u) => u()));

const fileFilter = [
  { name: "影片", extensions: ["mp4", "mov", "avi", "mkv", "wmv", "m4v", "webm", "mpeg", "mpg", "ts", "mts", "m2ts"] },
];

async function pickVideo(): Promise<void> {
  const paths = await open({ multiple: true, filters: fileFilter });
  if (!paths || !paths.length) return;
  await jobs.analyzeAndAdd(paths as string[]);
}

async function pickOutputDir(): Promise<void> {
  const dir = await open({ directory: true, multiple: false });
  if (typeof dir === "string") settings.settings.output_directory = dir;
}

async function openOutput(): Promise<void> {
  const dir = settings.settings.output_directory || "./output";
  try {
    await revealItemInDir(dir);
  } catch (e) {
    console.error(e);
  }
}

// 「結束程式」按鈕：走同一條關閉路徑（無工作即關、有工作先確認，規格 §13.4）
async function quitApp(): Promise<void> {
  try {
    await getCurrentWindow().close();
  } catch (e) {
    // close() 的預設收尾是 destroy()，若失敗直接再試一次並留下紀錄
    console.error("close() 失敗，改以 destroy() 重試", e);
    await getCurrentWindow().destroy();
  }
}

const currentVideo = computed(() => jobs.currentVideo);
const currentJob = computed(() => jobs.runningJob);
const runningDuration = computed(() => jobs.runningItem?.video?.duration_seconds ?? 0);
const previewVideoPath = computed(() => currentVideo.value?.input_path ?? "");
const previewDuration = computed(() => currentVideo.value?.duration_seconds ?? 0);
watch(previewVideoPath, () => { previewTime.value = 0; });
// 時間範圍反向時 ffmpeg 不會輸出任何東西，不要讓使用者白跑一趟
const rangeValid = computed(() => {
  const end = settings.settings.end_time_seconds;
  return end === null || end > settings.settings.start_time_seconds;
});
const canStart = computed(
  () => jobs.pendingCount > 0 && !jobs.hasRunning && !!settings.tooling?.ok && rangeValid.value,
);
const statusLine = computed(() => {
  if (!settings.tooling) return "正在檢查 FFmpeg…";
  if (!settings.tooling.ok) return "找不到 FFmpeg／FFprobe，請至設定指定路徑";
  if (jobs.hasRunning) return "處理中…";
  if (!rangeValid.value) return "擷取範圍無效：結束時間必須晚於開始時間";
  if (jobs.pendingCount > 0) return `等待開始（${jobs.pendingCount} 部）`;
  return "就緒";
});
</script>

<template>
  <div class="app">
    <header class="header drag-region">
      <img :src="logoUrl" alt="logo" class="logo no-drag" />
      <div class="titles">
        <h1>FFmpeg 影片轉圖片工具</h1>
        <p style="font-size:11px">最高解析度 · 每秒擷取 · 批次匯出</p>
      </div>
      <div class="tools no-drag">
        <button class="btn-secondary" title="設定" @click="settingsOpen = true">⚙ 設定</button>
        <button class="btn-secondary btn-danger" title="結束程式" @click="quitApp">✕ 結束程式</button>
      </div>
    </header>

    <main class="main">
      <div class="col left">
        <DropZone :active="accepting" @select="pickVideo" />
        <VideoInfoPanel :video="currentVideo" />
        <div v-if="previewVideoPath" class="card">
          <h3 class="section-title">畫面預覽</h3>
          <PreviewPanel :video-path="previewVideoPath" v-model="previewTime" />
          <TimelineScrubber
            :video-path="previewVideoPath"
            :duration-seconds="previewDuration"
            v-model="previewTime"
          />
        </div>
      </div>
      <div class="col right">
        <ExtractionSettings :video="currentVideo" :playhead-seconds="previewTime" />
        <OutputSettings @pick-directory="pickOutputDir" />
        <button class="btn-primary big" :disabled="!canStart" @click="jobs.startNext">
          ▶ 開始擷取
        </button>
        <ProgressPanel :job="currentJob" :total-duration-seconds="runningDuration" />
        <JobQueue />
      </div>
    </main>

    <footer class="footer">
      <div class="st">
        <span class="dot" :class="{ ok: settings.tooling?.ok, warn: settings.tooling && !settings.tooling.ok }" />
        <span>{{ statusLine }}</span>
      </div>
      <div v-if="settings.tooling?.ffmpeg_version" class="ff-info">
        {{ settings.tooling.ffmpeg_version }}
      </div>
      <div class="ft-actions">
        <button v-if="jobs.hasRunning" class="btn-secondary btn-danger" @click="jobs.cancelRunning">取消</button>
        <button class="btn-secondary" @click="openOutput">開啟輸出資料夾</button>
      </div>
    </footer>

    <SettingsDialog v-model="settingsOpen" />
  </div>
</template>

<style scoped>
.app { height: 100vh; display: grid; grid-template-rows: auto 1fr auto; }
.header {
  display: flex; align-items: center; gap: 14px;
  padding: 16px 24px;
  background: #06111d;
  border-bottom: 1px solid var(--c-border);
}
.header .logo { width: 40px; height: 40px; }
.header .titles h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--c-text-primary); }
.header .titles p { margin: 2px 0 0; color: var(--c-text-secondary); }
.header .tools { margin-left: auto; display: flex; gap: 8px; }
.main {
  overflow-y: auto;
  padding: 22px 24px;
  display: grid;
  grid-template-columns: 1.05fr .95fr;
  gap: 18px 20px;
  align-content: start;
}
.col { display: flex; flex-direction: column; gap: 18px; }
.col.right .btn-primary.big { font-size: 16px; }
.footer {
  display: flex; align-items: center; gap: 16px;
  padding: 12px 24px;
  background: #06111d;
  border-top: 1px solid var(--c-border);
}
.st { display: flex; align-items: center; gap: 8px; color: var(--c-text-secondary); font-size: 13px; }
.dot { width: 8px; height: 8px; border-radius: 50%; background: var(--c-text-secondary); }
.dot.ok { background: var(--c-cyan); }
.dot.warn { background: var(--c-danger); }
.ff-info {
  margin-left: 12px;
  color: var(--c-text-secondary);
  font-size: 11px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  flex: 1;
}
.ft-actions { display: flex; gap: 8px; margin-left: auto; }
@media (max-width: 900px) { .main { grid-template-columns: 1fr; } }
</style>