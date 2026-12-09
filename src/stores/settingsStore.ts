import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { ExtractionSettings, ToolingStatus } from "@/types/extraction";
import { defaultSettings } from "@/types/extraction";

interface AppPrefs {
  checkOnLaunch: boolean;
  rememberSettings: boolean;
  language: "zh-Hant" | "zh-CN" | "en";
}

export interface AppConfig {
  ffmpeg_path: string | null;
  ffprobe_path: string | null;
}

const STORAGE_KEY = "frame-extractor-settings";
const PREFS_KEY = "frame-extractor-prefs";

function loadPersisted(): ExtractionSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return defaultSettings();
    return { ...defaultSettings(), ...(JSON.parse(raw) as Partial<ExtractionSettings>) };
  } catch {
    return defaultSettings();
  }
}
function loadPrefs(): AppPrefs {
  const def: AppPrefs = { checkOnLaunch: true, rememberSettings: true, language: "zh-Hant" };
  try {
    const raw = localStorage.getItem(PREFS_KEY);
    if (!raw) return def;
    return { ...def, ...JSON.parse(raw) };
  } catch {
    return def;
  }
}

export const useSettingsStore = defineStore("settings", () => {
  const settings = ref<ExtractionSettings>(loadPersisted());
  const appPrefs = ref<AppPrefs>(loadPrefs());
  const tooling = ref<ToolingStatus | null>(null);
  const appConfig = ref<AppConfig>({ ffmpeg_path: null, ffprobe_path: null });

  watch(
    settings,
    (s) => {
      if (!appPrefs.value.rememberSettings) return;
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(s));
      } catch {
        /* ignore */
      }
    },
    { deep: true },
  );
  watch(
    appPrefs,
    (p) => {
      try {
        localStorage.setItem(PREFS_KEY, JSON.stringify(p));
      } catch {
        /* ignore */
      }
    },
    { deep: true },
  );

  async function refreshTooling(): Promise<void> {
    try {
      tooling.value = await invoke<ToolingStatus>("check_tooling");
    } catch (e) {
      console.error("check_tooling failed", e);
    }
  }

  async function loadAppConfig(): Promise<void> {
    try {
      appConfig.value = await invoke<AppConfig>("get_app_config");
    } catch (e) {
      console.error("get_app_config failed", e);
    }
  }

  async function saveAppConfig(): Promise<void> {
    try {
      await invoke<AppConfig>("set_app_config", {
        ffmpegPath: appConfig.value.ffmpeg_path,
        ffprobePath: appConfig.value.ffprobe_path,
      });
      await refreshTooling();
    } catch (e) {
      console.error("set_app_config failed", e);
    }
  }

  async function resetAppConfig(): Promise<void> {
    try {
      await invoke<AppConfig>("reset_app_config");
      appConfig.value = { ffmpeg_path: null, ffprobe_path: null };
      await refreshTooling();
    } catch (e) {
      console.error("reset_app_config failed", e);
    }
  }

  return {
    settings,
    appPrefs,
    tooling,
    appConfig,
    refreshTooling,
    loadAppConfig,
    saveAppConfig,
    resetAppConfig,
  };
});