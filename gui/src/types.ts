export interface SystemTimeValue {
  secs_since_epoch: number;
  nanos_since_epoch: number;
}

export type Ecosystem =
  | "Node"
  | "Rust"
  | "Python"
  | "Unity"
  | "Java"
  | "SystemCache"
  | "Custom";

export interface ArtifactItem {
  path: string;
  project_root: string;
  ecosystem: Ecosystem;
  size_bytes: number;
  file_count: number;
  last_modified: SystemTimeValue;
}

export interface ScanErrorEntry {
  path: string | null;
  message: string;
}

export interface ScanReport {
  items: ArtifactItem[];
  total_size_bytes: number;
  errors: ScanErrorEntry[];
}

export interface DirEntrySummary {
  path: string;
  name: string;
  is_dir: boolean;
  size_bytes: number;
  file_count: number;
  percentage: number;
  last_modified: SystemTimeValue;
}

export interface DiskAnalysisReport {
  root: string;
  total_size_bytes: number;
  total_file_count: number;
  entries: DirEntrySummary[];
  error_count: number;
  errors: ScanErrorEntry[];
}

export interface LargeFileItem {
  path: string;
  size_bytes: number;
  extension: string | null;
  last_modified: SystemTimeValue;
}

export interface FailedItem {
  path: string;
  reason: string;
}

export type DeleteMode = "Trash" | "Permanent" | "DryRun";

export interface DeleteReport {
  mode: DeleteMode;
  deleted_items: ArtifactItem[];
  failed_items: FailedItem[];
  reclaimed_bytes: number;
}

export interface DuplicateFile {
  path: string;
  last_modified: SystemTimeValue;
}

export interface DuplicateGroup {
  hash: string;
  file_size: number;
  wasted_bytes: number;
  files: DuplicateFile[];
}

export interface DuplicateScanReport {
  root: string;
  min_size_bytes: number;
  groups: DuplicateGroup[];
  total_wasted_bytes: number;
  total_duplicate_files: number;
  error_count: number;
  errors: ScanErrorEntry[];
}

export type ActiveTab =
  | "analyzer"
  | "quick-clean"
  | "large-files"
  | "duplicates"
  | "settings";

export interface CustomRule {
  name: string;
  target_dirs: string[];
  project_markers: string[];
}

export interface DustoffConfig {
  default_path: string | null;
  ignore_paths: string[];
  min_age_days: number | null;
  custom_rules: CustomRule[];
}

export interface ConfigResponse {
  config: DustoffConfig;
  path: string;
}

export interface QuickPath {
  label: string;
  path: string;
  kind: "home" | "downloads" | "drive";
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  const idx = Math.min(
    Math.floor(Math.log(bytes) / Math.log(1024)),
    units.length - 1,
  );
  const value = bytes / 1024 ** idx;
  return `${idx === 0 ? value : value.toFixed(2)} ${units[idx]}`;
}

export function formatRelativeTime(
  value: SystemTimeValue,
  locale: "tr" | "en" = "tr",
): string {
  const nowSecs = Math.floor(Date.now() / 1000);
  const elapsed = Math.max(0, nowSecs - value.secs_since_epoch);
  if (locale === "en") {
    if (elapsed < 60) return "just now";
    if (elapsed < 3600) return `${Math.floor(elapsed / 60)}m ago`;
    if (elapsed < 86400) return `${Math.floor(elapsed / 3600)}h ago`;
    if (elapsed < 86400 * 30) return `${Math.floor(elapsed / 86400)}d ago`;
    if (elapsed < 86400 * 365) return `${Math.floor(elapsed / (86400 * 30))}mo ago`;
    return `${Math.floor(elapsed / (86400 * 365))}y ago`;
  }
  if (elapsed < 60) return "az önce";
  if (elapsed < 3600) return `${Math.floor(elapsed / 60)} dk önce`;
  if (elapsed < 86400) return `${Math.floor(elapsed / 3600)} sa önce`;
  if (elapsed < 86400 * 30) return `${Math.floor(elapsed / 86400)} gün önce`;
  if (elapsed < 86400 * 365) return `${Math.floor(elapsed / (86400 * 30))} ay önce`;
  return `${Math.floor(elapsed / (86400 * 365))} yıl önce`;
}

export function ecosystemLabel(ecosystem: Ecosystem): string {
  switch (ecosystem) {
    case "Node":
      return "Node.js";
    case "Rust":
      return "Rust";
    case "Python":
      return "Python";
    case "Unity":
      return "Unity";
    case "Java":
      return "Java";
    case "SystemCache":
      return "SysCache";
    case "Custom":
      return "Custom";
  }
}

export function splitPathSegments(path: string): { label: string; path: string }[] {
  const normalized = path.replace(/\\/g, "/");
  const isWindowsDrive = /^[a-zA-Z]:/.test(normalized);
  const rawParts = normalized.split("/").filter(Boolean);
  const segments: { label: string; path: string }[] = [];

  if (isWindowsDrive) {
    let acc = "";
    rawParts.forEach((part, idx) => {
      acc = idx === 0 ? `${part}\\` : `${acc}${part}\\`;
      segments.push({ label: part, path: idx === 0 ? `${part}\\` : acc.slice(0, -1) });
    });
  } else {
    let acc = normalized.startsWith("/") ? "/" : "";
    if (acc === "/") {
      segments.push({ label: "/", path: "/" });
    }
    rawParts.forEach((part) => {
      acc = acc === "/" ? `/${part}` : acc ? `${acc}/${part}` : part;
      segments.push({ label: part, path: acc });
    });
  }

  return segments.length > 0 ? segments : [{ label: path, path }];
}
