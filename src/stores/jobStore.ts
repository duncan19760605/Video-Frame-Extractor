import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import type { ExtractionJob, JobStatus, ProgressEvent, VideoInfo } from "@/types/extraction";
import { estimateFrameCount } from "@/types/extraction";
import { useSettingsStore } from "./settingsStore";

interface QueueItem {
  job: ExtractionJob;
  video: VideoInfo | null;
}

export const useJobStore = defineStore("jobs", () => {
  const queue = ref<QueueItem[]>([]);
  const lastError = ref<string | null>(null);

  const runningItem = computed(
    () => queue.value.find((q) => q.job.status === "running") ?? null,
  );
  const runningJob = computed(() => runningItem.value?.job ?? null);
  const hasRunning = computed(() => runningItem.value !== null);
  const pendingItems = computed(() =>
    queue.value.filter((q) => q.job.status === "pending"),
  );
  const pendingCount = computed(() => pendingItems.value.length);
  // 目前聚焦的影片：執行中 > 下一個等待中 > 佇列第一個。
  // 先前直接取 queue[0]，一批完成後面板會一直停在已完成的第一部影片上。
  const currentVideo = computed<VideoInfo | null>(
    () =>
      runningItem.value?.video ??
      pendingItems.value[0]?.video ??
      queue.value[0]?.video ??
      null,
  );

  function newJob(info: VideoInfo): ExtractionJob {
    return {
      id: info.id,
      video_filename: info.filename,
      status: "pending",
      phase: "extracting",
      progress_percent: 0,
      current_output_frame: 0,
      estimated_output_frames: 0,
      elapsed_seconds: 0,
      error_message: null,
    };
  }

  /// 批次分析：ffprobe 之間互不相依，平行發出後再依原順序加入佇列
  /// （先前逐檔 await，拖入 10 個檔案要等 10 趟來回）
  async function analyzeAndAdd(paths: string[]): Promise<number> {
    const results = await Promise.all(
      paths.map(async (path) => {
        try {
          return await invoke<VideoInfo>("analyze_video", { path });
        } catch (e) {
          lastError.value = String(e);
          console.error("analyze_video failed", path, e);
          return null;
        }
      }),
    );
    let added = 0;
    for (const info of results) {
      if (!info) continue;
      // 同一個檔案重複拖入時不要產生兩筆佇列項目
      if (queue.value.some((q) => q.video?.input_path === info.input_path)) continue;
      queue.value.push({ job: newJob(info), video: info });
      added++;
    }
    return added;
  }

  function computedSettings() {
    return useSettingsStore().settings;
  }

  function estimateForJob(video: VideoInfo): number {
    // 共用 types 的推算，才會跟著擷取模式走（先前一律用 frames_per_second，
    // 例如「每隔 10 秒一張」會顯示 10 倍的張數）
    return estimateFrameCount(computedSettings(), video);
  }

  async function startNext(): Promise<void> {
    if (hasRunning.value) return;
    const item = pendingItems.value[0];
    if (!item || !item.video) return;
    const settings = { ...computedSettings() };
    item.job.status = "running";
    item.job.phase = "extracting";
    item.job.progress_percent = 0;
    item.job.current_output_frame = 0;
    item.job.elapsed_seconds = 0;
    item.job.error_message = null;
    item.job.estimated_output_frames = estimateForJob(item.video);
    try {
      await invoke("start_extraction", {
        jobId: item.job.id,
        video: item.video,
        settings,
      });
    } catch (e) {
      item.job.status = "failed";
      item.job.error_message = String(e);
      lastError.value = String(e);
      attemptNext();
    }
  }

  function attemptNext(): void {
    if (pendingCount.value > 0) {
      void startNext();
    }
  }

  function applyProgress(ev: ProgressEvent): void {
    const item = queue.value.find((q) => q.job.id === ev.job_id);
    if (!item) return;
    item.job.phase = ev.phase ?? "extracting";
    // 前處理階段的 frame 是「已檢查張數」，不是輸出張數，不要覆蓋
    if (item.job.phase === "extracting") {
      item.job.current_output_frame = ev.frame;
    }
    item.job.progress_percent = Math.max(0, Math.min(100, ev.percent ?? 0));
    if (ev.elapsed !== undefined) item.job.elapsed_seconds = ev.elapsed;
    item.job.status = "running";
  }

  function applyFinish(
    payload: {
      job_id: string;
      status: JobStatus;
      output_directory: string;
      actual_frame_count: number;
      error_message: string | null;
      elapsed_seconds: number;
    },
  ): void {
    const item = queue.value.find((q) => q.job.id === payload.job_id);
    if (item) {
      item.job.status = payload.status;
      item.job.phase = "extracting";
      item.job.progress_percent = payload.status === "completed" ? 100 : item.job.progress_percent;
      item.job.current_output_frame = payload.actual_frame_count;
      item.job.estimated_output_frames = payload.actual_frame_count || item.job.estimated_output_frames;
      item.job.error_message = payload.error_message;
      item.job.elapsed_seconds = payload.elapsed_seconds;
    }
    // 完成且設定自動開啟輸出資料夾（規格 §6）
    if (payload.status === "completed" && computedSettings().open_folder_after_completion) {
      revealItemInDir(payload.output_directory).catch((e) => console.error(e));
    }
    attemptNext();
  }

  async function cancelRunning(): Promise<void> {
    const id = runningJob.value?.id;
    if (!id) return;
    try {
      await invoke("cancel_extraction", { jobId: id });
    } catch (e) {
      console.error("cancel failed", e);
    }
  }

  function removeAt(index: number): void {
    const item = queue.value[index];
    if (item && item.job.status === "pending") queue.value.splice(index, 1);
  }
  function moveUp(index: number): void {
    if (index <= 0) return;
    // 只有等待中的項目可以重新排序（執行中／已完成的不能被推走）
    if (queue.value[index]?.job.status !== "pending") return;
    if (queue.value[index - 1].job.status !== "pending") return;
    [queue.value[index - 1], queue.value[index]] = [queue.value[index], queue.value[index - 1]];
  }
  function moveDown(index: number): void {
    if (index >= queue.value.length - 1) return;
    if (queue.value[index]?.job.status !== "pending") return;
    if (queue.value[index + 1].job.status !== "pending") return;
    [queue.value[index + 1], queue.value[index]] = [queue.value[index], queue.value[index + 1]];
  }
  function retryAt(index: number): void {
    const item = queue.value[index];
    if (!item || item.job.status !== "failed") return;
    item.job.status = "pending";
    item.job.phase = "extracting";
    item.job.error_message = null;
    item.job.progress_percent = 0;
    attemptNext();
  }
  function clearCompleted(): void {
    queue.value = queue.value.filter(
      (q) => q.job.status !== "completed" && q.job.status !== "cancelled",
    );
  }
  function getById(id: string): QueueItem | undefined {
    return queue.value.find((q) => q.job.id === id);
  }
  function reset(): void {
    queue.value = [];
  }

  return {
    queue,
    lastError,
    runningJob,
    runningItem,
    hasRunning,
    pendingCount,
    pendingItems,
    currentVideo,
    analyzeAndAdd,
    startNext,
    attemptNext,
    applyProgress,
    applyFinish,
    cancelRunning,
    removeAt,
    moveUp,
    moveDown,
    retryAt,
    clearCompleted,
    getById,
    reset,
  };
});