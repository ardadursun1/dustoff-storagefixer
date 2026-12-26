import { useMemo, useState } from "react";
import {
  AlertTriangle,
  BarChart3,
  ChevronRight,
  File,
  Folder,
  FolderSearch,
  Loader2,
  PieChart,
  Trash2,
} from "lucide-react";

import { useI18n } from "../i18n";
import {
  formatBytes,
  formatRelativeTime,
  splitPathSegments,
  type DiskAnalysisReport,
} from "../types";
import { ActionFooter } from "./QuickCleanView";
import {
  SortableHeader,
  toggleSortState,
  type SortState,
} from "./SortableHeader";
import {
  MATTE_SLICE_COLORS,
  StorageDonutChart,
} from "./StorageDonutChart";
import { TableFilterInput } from "./TableFilterInput";

type AnalyzerSortKey = "name" | "size" | "files" | "date";
type ChartMode = "bar" | "donut";

const CHART_MODE_STORAGE_KEY = "dustoff.analyzerChartMode";

function getStoredChartMode(): ChartMode {
  try {
    const saved = window.localStorage.getItem(CHART_MODE_STORAGE_KEY);
    return saved === "bar" ? "bar" : "donut";
  } catch {
    return "donut";
  }
}

function setStoredChartMode(mode: ChartMode): void {
  try {
    window.localStorage.setItem(CHART_MODE_STORAGE_KEY, mode);
  } catch {
    // ignore storage errors
  }
}

interface DiskAnalyzerViewProps {
  report: DiskAnalysisReport | null;
  loading: boolean;
  error: string | null;
  selected: Set<string>;
  onNavigate: (path: string) => void;
  onToggleItem: (path: string) => void;
  onToggleAll: (visiblePaths: string[]) => void;
  onRevealInExplorer: (path: string) => void;
  onQuickTrash: (path: string, sizeBytes: number) => void;
  onRequestDelete: (permanent: boolean) => void;
}

export function DiskAnalyzerView({
  report,
  loading,
  error,
  selected,
  onNavigate,
  onToggleItem,
  onToggleAll,
  onRevealInExplorer,
  onQuickTrash,
  onRequestDelete,
}: DiskAnalyzerViewProps) {
  const { locale, t } = useI18n();
  const [filterQuery, setFilterQuery] = useState("");
  const [sort, setSort] = useState<SortState<AnalyzerSortKey>>({
    key: "size",
    dir: "desc",
  });
  const [chartMode, setChartModeState] = useState<ChartMode>(() =>
    getStoredChartMode(),
  );

  const setChartMode = (mode: ChartMode) => {
    setChartModeState(mode);
    setStoredChartMode(mode);
  };

  const handleSort = (clickedKey: AnalyzerSortKey) => {
    const defaultDir = clickedKey === "name" ? "asc" : "desc";
    setSort((prev) => toggleSortState(prev, clickedKey, defaultDir));
  };

  const segments = report ? splitPathSegments(report.root) : [];
  const entries = report?.entries ?? [];

  // Keep summary distribution anchored to size-sorted entries regardless of table sort
  const sizeSortedEntries = useMemo(
    () => [...entries].sort((a, b) => b.size_bytes - a.size_bytes),
    [entries],
  );

  const visibleEntries = useMemo(() => {
    const needle = filterQuery.trim().toLowerCase();
    const filtered = needle
      ? entries.filter(
          (entry) =>
            entry.name.toLowerCase().includes(needle) ||
            entry.path.toLowerCase().includes(needle),
        )
      : [...entries];

    const factor = sort.dir === "asc" ? 1 : -1;
    filtered.sort((a, b) => {
      let cmp = 0;
      switch (sort.key) {
        case "name":
          cmp = a.name.localeCompare(b.name, undefined, {
            sensitivity: "base",
          });
          break;
        case "size":
          cmp = a.size_bytes - b.size_bytes;
          break;
        case "files":
          cmp = a.file_count - b.file_count;
          break;
        case "date":
          cmp =
            a.last_modified.secs_since_epoch -
              b.last_modified.secs_since_epoch ||
            a.last_modified.nanos_since_epoch -
              b.last_modified.nanos_since_epoch;
          break;
      }
      if (cmp !== 0) return cmp * factor;
      return b.size_bytes - a.size_bytes;
    });

    return filtered;
  }, [entries, filterQuery, sort]);

  const visiblePaths = visibleEntries.map((entry) => entry.path);
  const allSelected =
    visibleEntries.length > 0 &&
    visibleEntries.every((entry) => selected.has(entry.path));
  const selectedSize = entries
    .filter((entry) => selected.has(entry.path))
    .reduce((acc, entry) => acc + entry.size_bytes, 0);

  const topFive = sizeSortedEntries.slice(0, 5);
  const topFiveSum = topFive.reduce((acc, entry) => acc + entry.size_bytes, 0);
  const otherBytes = report
    ? Math.max(0, report.total_size_bytes - topFiveSum)
    : 0;

  return (
    <div className="flex h-full min-h-0 flex-col">
      {/* Breadcrumb & Filter bar */}
      <div
        className="flex flex-wrap items-center justify-between gap-2 border-b px-4 py-2"
        style={{ borderColor: "var(--border)" }}
      >
        <div className="flex min-w-0 flex-wrap items-center gap-0.5 text-xs">
          {segments.map((seg, idx) => (
            <div key={seg.path} className="flex items-center gap-0.5">
              {idx > 0 && (
                <ChevronRight
                  className="h-3 w-3 shrink-0"
                  style={{ color: "var(--text-muted)" }}
                />
              )}
              <button
                type="button"
                onClick={() => onNavigate(seg.path)}
                className="cursor-pointer rounded px-1 py-0.5 font-mono text-[11px] transition-colors hover:underline"
                style={{
                  color:
                    idx === segments.length - 1
                      ? "var(--text)"
                      : "var(--text-muted)",
                  fontWeight: idx === segments.length - 1 ? 600 : 400,
                }}
              >
                {seg.label}
              </button>
            </div>
          ))}
        </div>

        <div className="flex shrink-0 flex-wrap items-center gap-3">
          {entries.length > 0 && (
            <TableFilterInput
              value={filterQuery}
              onChange={setFilterQuery}
              matchCount={visibleEntries.length}
              totalCount={entries.length}
              unit={t("common.unitItem")}
            />
          )}

          {report && (
            <div
              className="tabular flex shrink-0 items-center gap-4 font-mono text-[11px]"
              style={{ color: "var(--text-muted)" }}
            >
              <span>
                {t("analyzer.total")}{" "}
                <strong style={{ color: "var(--text)" }}>
                  {formatBytes(report.total_size_bytes)}
                </strong>
              </span>
              <span>
                {t("analyzer.items")}{" "}
                <strong style={{ color: "var(--text)" }}>{entries.length}</strong>
              </span>
              <span>
                {t("analyzer.files")}{" "}
                <strong style={{ color: "var(--text)" }}>
                  {report.total_file_count.toLocaleString(
                    locale === "en" ? "en-US" : "tr-TR",
                  )}
                </strong>
              </span>
              {report.error_count > 0 && (
                <span
                  className="flex items-center gap-1"
                  style={{ color: "var(--text-muted)" }}
                  title={t("analyzer.errorsTooltip")}
                >
                  <AlertTriangle className="h-3 w-3" />
                  {t("analyzer.errors", { count: report.error_count })}
                </span>
              )}
            </div>
          )}

          {report && report.total_size_bytes > 0 && entries.length > 0 && (
            <div
              className="flex items-center overflow-hidden rounded-md border"
              style={{ borderColor: "var(--border)", background: "var(--bg)" }}
            >
              <button
                type="button"
                onClick={() => setChartMode("bar")}
                className="flex h-6 cursor-pointer items-center gap-1 px-2 text-[11px] transition-colors"
                style={{
                  background:
                    chartMode === "bar" ? "var(--surface-hover)" : "transparent",
                  color:
                    chartMode === "bar" ? "var(--text)" : "var(--text-muted)",
                }}
              >
                <BarChart3 className="h-3 w-3" />
                <span>{t("analyzer.viewBar")}</span>
              </button>
              <button
                type="button"
                onClick={() => setChartMode("donut")}
                className="flex h-6 cursor-pointer items-center gap-1 border-l px-2 text-[11px] transition-colors"
                style={{
                  borderColor: "var(--border)",
                  background:
                    chartMode === "donut"
                      ? "var(--surface-hover)"
                      : "transparent",
                  color:
                    chartMode === "donut" ? "var(--text)" : "var(--text-muted)",
                }}
              >
                <PieChart className="h-3 w-3" />
                <span>{t("analyzer.viewChart")}</span>
              </button>
            </div>
          )}
        </div>
      </div>

      {/* Storage Distribution Summary (Bar or Interactive SVG Donut) */}
      {report && report.total_size_bytes > 0 && entries.length > 0 && (
        <div
          className="border-b px-4 py-2.5"
          style={{ borderColor: "var(--border)", background: "var(--surface)" }}
        >
          {chartMode === "donut" ? (
            <StorageDonutChart
              entries={sizeSortedEntries}
              totalSizeBytes={report.total_size_bytes}
              onNavigate={onNavigate}
            />
          ) : (
            <>
              <div
                className="flex h-2.5 w-full overflow-hidden rounded-sm"
                style={{ background: "var(--bar-track)" }}
              >
                {topFive.map((entry, idx) => (
                  <div
                    key={entry.path}
                    onClick={() => {
                      if (entry.is_dir) onNavigate(entry.path);
                    }}
                    title={`${entry.name} — ${formatBytes(entry.size_bytes)} (${entry.percentage.toFixed(1)}%)`}
                    className={`h-full border-r last:border-r-0 ${entry.is_dir ? "cursor-pointer" : ""}`}
                    style={{
                      width: `${Math.max(0.5, entry.percentage)}%`,
                      background:
                        MATTE_SLICE_COLORS[idx % MATTE_SLICE_COLORS.length],
                      borderColor: "var(--bg)",
                    }}
                  />
                ))}
                {otherBytes > 0 && (
                  <div
                    title={`${t("common.other")} — ${formatBytes(otherBytes)}`}
                    className="h-full"
                    style={{
                      width: `${(otherBytes / report.total_size_bytes) * 100}%`,
                      background: MATTE_SLICE_COLORS[5],
                    }}
                  />
                )}
              </div>

              <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px]">
                {topFive.map((entry, idx) => (
                  <div
                    key={entry.path}
                    onClick={() => {
                      if (entry.is_dir) onNavigate(entry.path);
                    }}
                    className={`flex min-w-0 items-center gap-1.5 ${entry.is_dir ? "cursor-pointer hover:underline" : ""}`}
                  >
                    <span
                      className="h-2 w-2 shrink-0 rounded-[2px]"
                      style={{
                        background:
                          MATTE_SLICE_COLORS[idx % MATTE_SLICE_COLORS.length],
                      }}
                    />
                    <span
                      className="max-w-[140px] truncate"
                      style={{ color: "var(--text)" }}
                      title={entry.name}
                    >
                      {entry.name}
                    </span>
                    <span
                      className="tabular font-mono text-[10px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {formatBytes(entry.size_bytes)}
                    </span>
                  </div>
                ))}
                {otherBytes > 0 && (
                  <div className="flex items-center gap-1.5">
                    <span
                      className="h-2 w-2 shrink-0 rounded-[2px]"
                      style={{ background: MATTE_SLICE_COLORS[5] }}
                    />
                    <span style={{ color: "var(--text-muted)" }}>
                      {t("common.other")}
                    </span>
                    <span
                      className="tabular font-mono text-[10px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {formatBytes(otherBytes)}
                    </span>
                  </div>
                )}
              </div>
            </>
          )}
        </div>
      )}

      {/* Main table */}
      <div className="min-h-0 flex-1 overflow-auto">
        {error && (
          <div
            className="m-4 rounded-md border p-3 text-xs"
            style={{
              background: "var(--danger-bg)",
              borderColor: "var(--danger-border)",
              color: "var(--danger)",
            }}
          >
            {error}
          </div>
        )}

        {loading && !report && (
          <div
            className="flex h-64 items-center justify-center gap-2 text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            <Loader2 className="h-4 w-4 animate-spin" />
            <span>{t("analyzer.loading")}</span>
          </div>
        )}

        {!loading && !error && report && entries.length === 0 && (
          <div
            className="flex h-64 items-center justify-center text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            {t("analyzer.empty")}
          </div>
        )}

        {entries.length > 0 && (
          <table className="w-full table-fixed border-collapse text-left text-xs">
            <thead
              className="sticky top-0 z-10 border-b text-[10px] uppercase tracking-wider"
              style={{
                background: "var(--surface)",
                borderColor: "var(--border)",
                color: "var(--text-muted)",
              }}
            >
              <tr>
                <th className="w-10 px-4 py-2">
                  <input
                    type="checkbox"
                    checked={allSelected}
                    onChange={() => onToggleAll(visiblePaths)}
                    aria-label={t("common.selectAll")}
                    className="h-3.5 w-3.5 cursor-pointer"
                    style={{ accentColor: "var(--accent)" }}
                  />
                </th>
                <SortableHeader
                  label={t("analyzer.colName")}
                  sortKey="name"
                  currentSort={sort}
                  onSort={handleSort}
                  className="px-2 py-2"
                />
                <th className="w-40 px-3 py-2 font-medium">
                  {t("analyzer.colDistribution")}
                </th>
                <th className="w-16 px-2 py-2 text-right font-medium">%</th>
                <SortableHeader
                  label={t("analyzer.colSize")}
                  sortKey="size"
                  currentSort={sort}
                  onSort={handleSort}
                  align="right"
                  className="w-24 px-2 py-2"
                />
                <SortableHeader
                  label={t("analyzer.colFiles")}
                  sortKey="files"
                  currentSort={sort}
                  onSort={handleSort}
                  align="right"
                  className="w-20 px-2 py-2"
                />
                <SortableHeader
                  label={t("analyzer.colDate")}
                  sortKey="date"
                  currentSort={sort}
                  onSort={handleSort}
                  align="right"
                  className="w-24 px-2 py-2"
                />
                <th
                  className="w-16 px-3 py-2 text-right font-medium"
                  aria-label="Actions"
                />
              </tr>
            </thead>
            <tbody>
              {visibleEntries.map((entry) => {
                const isSelected = selected.has(entry.path);
                return (
                  <tr
                    key={entry.path}
                    onClick={() => {
                      if (entry.is_dir) onNavigate(entry.path);
                    }}
                    className={`group border-b transition-colors ${entry.is_dir ? "cursor-pointer" : ""}`}
                    style={{
                      borderColor: "var(--border)",
                      background: isSelected
                        ? "var(--surface-hover)"
                        : "transparent",
                    }}
                    onMouseEnter={(e) => {
                      if (!isSelected) {
                        e.currentTarget.style.background =
                          "var(--surface-hover)";
                      }
                    }}
                    onMouseLeave={(e) => {
                      if (!isSelected) {
                        e.currentTarget.style.background = "transparent";
                      }
                    }}
                  >
                    <td
                      className="px-4 py-1.5"
                      onClick={(e) => e.stopPropagation()}
                    >
                      <input
                        type="checkbox"
                        checked={isSelected}
                        onChange={() => onToggleItem(entry.path)}
                        aria-label={entry.name}
                        className="h-3.5 w-3.5 cursor-pointer"
                        style={{ accentColor: "var(--accent)" }}
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <div className="flex min-w-0 items-center gap-2">
                        {entry.is_dir ? (
                          <Folder
                            className="h-3.5 w-3.5 shrink-0"
                            style={{ color: "var(--accent)" }}
                          />
                        ) : (
                          <File
                            className="h-3.5 w-3.5 shrink-0"
                            style={{ color: "var(--text-muted)" }}
                          />
                        )}
                        <span
                          className={`truncate ${entry.is_dir ? "font-medium" : "font-normal"}`}
                          style={{ color: "var(--text)" }}
                          title={entry.path}
                        >
                          {entry.name}
                        </span>
                      </div>
                    </td>
                    <td className="px-3 py-1.5">
                      <div
                        className="h-1.5 w-full overflow-hidden rounded-[2px]"
                        style={{ background: "var(--bar-track)" }}
                      >
                        <div
                          className="h-full rounded-[2px]"
                          style={{
                            width: `${Math.max(entry.percentage > 0 ? 1.5 : 0, Math.min(100, entry.percentage))}%`,
                            background: entry.is_dir
                              ? "var(--accent)"
                              : "var(--text-muted)",
                          }}
                        />
                      </div>
                    </td>
                    <td
                      className="tabular px-2 py-1.5 text-right font-mono text-[11px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {entry.percentage.toFixed(1)}%
                    </td>
                    <td
                      className="tabular px-2 py-1.5 text-right font-mono text-[11px] font-medium"
                      style={{ color: "var(--text)" }}
                    >
                      {formatBytes(entry.size_bytes)}
                    </td>
                    <td
                      className="tabular px-2 py-1.5 text-right font-mono text-[11px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {entry.file_count.toLocaleString(
                        locale === "en" ? "en-US" : "tr-TR",
                      )}
                    </td>
                    <td
                      className="tabular px-2 py-1.5 text-right font-mono text-[11px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {formatRelativeTime(entry.last_modified, locale)}
                    </td>
                    <td
                      className="px-3 py-1.5 text-right"
                      onClick={(e) => e.stopPropagation()}
                    >
                      <div className="flex items-center justify-end gap-0.5 opacity-0 transition-opacity group-hover:opacity-100">
                        <button
                          type="button"
                          onClick={() => onRevealInExplorer(entry.path)}
                          title={t("common.revealInExplorer")}
                          aria-label={t("common.revealInExplorer")}
                          className="cursor-pointer rounded p-1 transition-colors hover:bg-[var(--bg)]"
                          style={{ color: "var(--text-muted)" }}
                        >
                          <FolderSearch className="h-3.5 w-3.5" />
                        </button>
                        <button
                          type="button"
                          onClick={() =>
                            onQuickTrash(entry.path, entry.size_bytes)
                          }
                          title={t("common.sendToTrash")}
                          aria-label={t("common.sendToTrash")}
                          className="cursor-pointer rounded p-1 transition-colors hover:bg-[var(--danger-bg)] hover:text-[var(--danger)]"
                          style={{ color: "var(--text-muted)" }}
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>

      {selected.size > 0 && (
        <ActionFooter
          selectedCount={selected.size}
          selectedSize={selectedSize}
          onRequestDelete={onRequestDelete}
        />
      )}
    </div>
  );
}
