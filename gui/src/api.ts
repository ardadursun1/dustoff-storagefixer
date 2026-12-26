import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type {
  ConfigResponse,
  DeleteReport,
  DiskAnalysisReport,
  DuplicateScanReport,
  DustoffConfig,
  LargeFileItem,
  QuickPath,
  ScanReport,
} from "./types";

export async function getConfig(): Promise<ConfigResponse> {
  return invoke<ConfigResponse>("get_config");
}

export async function saveConfig(config: DustoffConfig): Promise<ConfigResponse> {
  return invoke<ConfigResponse>("save_config", { config });
}

export async function getDefaultPath(): Promise<string> {
  return invoke<string>("get_default_path");
}

export async function getQuickPaths(): Promise<QuickPath[]> {
  return invoke<QuickPath[]>("get_quick_paths");
}

export async function revealInExplorer(path: string): Promise<void> {
  return invoke<void>("reveal_in_explorer", { path });
}

export async function deleteAnalyzedPaths(
  paths: string[],
  permanent: boolean,
): Promise<DeleteReport> {
  return invoke<DeleteReport>("delete_analyzed_paths", { paths, permanent });
}

export async function cancelScan(): Promise<void> {
  return invoke<void>("cancel_scan");
}

export async function analyzeDir(
  path: string,
): Promise<DiskAnalysisReport | null> {
  return invoke<DiskAnalysisReport | null>("analyze_dir", { path });
}

export async function scanArtifacts(
  path: string,
  includeSystem: boolean,
  minAgeDays: number | null,
): Promise<ScanReport | null> {
  return invoke<ScanReport | null>("scan_artifacts", {
    path,
    includeSystem,
    minAgeDays,
  });
}

export async function scanLargeFiles(
  path: string,
  minSizeMb: number,
): Promise<LargeFileItem[] | null> {
  return invoke<LargeFileItem[] | null>("scan_large_files", { path, minSizeMb });
}

export async function scanDuplicates(
  path: string,
  minSizeMb: number,
): Promise<DuplicateScanReport | null> {
  return invoke<DuplicateScanReport | null>("scan_duplicates", {
    path,
    minSizeMb,
  });
}

export async function deletePaths(
  paths: string[],
  permanent: boolean,
): Promise<DeleteReport> {
  return invoke<DeleteReport>("delete_paths", { paths, permanent });
}

export async function pickDirectory(defaultPath?: string): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    defaultPath,
  });
  return typeof selected === "string" ? selected : null;
}
