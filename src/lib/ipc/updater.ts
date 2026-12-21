import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { isTauriRuntime } from "./window";

export interface UpdateCheckResult {
  readonly currentVersion: string;
  readonly latestVersion: string;
  readonly updateAvailable: boolean;
  readonly releaseName: string;
  readonly releaseUrl: string;
  readonly releaseNotes: string;
  readonly publishedAt: string | null;
  readonly assetName: string | null;
  readonly assetSize: number | null;
  readonly downloadUrl: string | null;
  readonly expectedSha256: string | null;
}

export interface UpdateProgressEvent {
  readonly stage: "downloading" | "installing";
  readonly downloadedBytes: number;
  readonly totalBytes: number;
  readonly percent: number;
}

declare global {
  interface Window {
    __mockUpdateCheck?: UpdateCheckResult;
  }
}

export async function checkForUpdate(): Promise<UpdateCheckResult> {
  if (isTauriRuntime()) {
    return invoke<UpdateCheckResult>("check_for_update");
  }
  if (typeof window !== "undefined" && window.__mockUpdateCheck) {
    return window.__mockUpdateCheck;
  }
  return {
    currentVersion: "0.4.2",
    latestVersion: "0.4.2",
    updateAvailable: false,
    releaseName: "Vistra v0.4.2",
    releaseUrl: "https://github.com/zypherianastrid/Vistra/releases",
    releaseNotes: "",
    publishedAt: null,
    assetName: null,
    assetSize: null,
    downloadUrl: null,
    expectedSha256: null,
  };
}

export async function downloadAndInstallUpdate(
  result: UpdateCheckResult,
  onProgress?: (event: UpdateProgressEvent) => void,
): Promise<string> {
  if (!result.downloadUrl || !result.assetName) {
    throw new Error("Installer pembaruan tidak ditemukan pada rilis GitHub ini.");
  }
  if (!isTauriRuntime()) {
    const total = result.assetSize ?? 6_250_000;
    onProgress?.({ stage: "downloading", downloadedBytes: Math.round(total * 0.5), totalBytes: total, percent: 50 });
    await new Promise((r) => window.setTimeout(r, 80));
    onProgress?.({ stage: "installing", downloadedBytes: total, totalBytes: total, percent: 100 });
    return `mock://${result.assetName}`;
  }

  let unlisten: (() => void) | null = null;
  if (onProgress) {
    unlisten = await listen<UpdateProgressEvent>("vistra://update-progress", (e) => {
      onProgress(e.payload);
    });
  }
  try {
    return await invoke<string>("download_and_install_update", {
      downloadUrl: result.downloadUrl,
      assetName: result.assetName,
      expectedSize: result.assetSize,
      expectedSha256: result.expectedSha256,
    });
  } finally {
    unlisten?.();
  }
}

export function formatMb(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0.0 MB";
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
