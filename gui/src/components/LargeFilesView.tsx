import { useMemo, useState } from "react";
import { Loader2 } from "lucide-react";

import { useI18n } from "../i18n";
import {
  formatBytes,
  formatRelativeTime,
  type LargeFileItem,
} from "../types";
import { ActionFooter } from "./QuickCleanView";
import {
  SortableHeader,
  toggleSortState,
  type SortState,
} from "./SortableHeader";
import { TableFilterInput } from "./TableFilterInput";

type LargeSortKey = "name" | "ext" | "size" | "date" | "path";

const THRESHOLDS = [
  { label: "50 MB", value: 50 },
  { label: "100 MB", value: 100 },
  { label: "500 MB", value: 500 },
  { label: "1 GB", value: 1024 },
];

function extractFileName(filePath: string): string {
  const parts = filePath.split(/[\\/]/);
  return parts[parts.length - 1] || filePath;
}

interface LargeFilesViewProps {
  items: LargeFileItem[];
  loading: boolean;
  error: string | null;
  minSizeMb: number;
  selected: Set<string>;
  onChangeThreshold: (mb: number) => void;
  onToggleItem: (path: string) => void;
  onToggleAll: (visiblePaths: string[]) => void;
  onRequestDelete: (permanent: boolean) => void;
}

export function LargeFilesView({
  items,
  loading,
  error,
  minSizeMb,
  selected,
  onChangeThreshold,
  onToggleItem,
  onToggleAll,
  onRequestDelete,
}: LargeFilesViewProps) {
  const { locale, t } = useI18n();
  const [filterQuery, setFilterQuery] = useState("");
  const [sort, setSort] = useState<SortState<LargeSortKey>>({
    key: "size",
    dir: "desc",
  });

  const handleSort = (clickedKey: LargeSortKey) => {
    const defaultDir =
      clickedKey === "name" || clickedKey === "ext" || clickedKey === "path"
        ? "asc"
        : "desc";
    setSort((prev) => toggleSortState(prev, clickedKey, defaultDir));
  };

  const visibleItems = useMemo(() => {
    const needle = filterQuery.trim().toLowerCase();
    const filtered = needle
      ? items.filter(
          (item) =>
            item.path.toLowerCase().includes(needle) ||
            (item.extension ?? "").toLowerCase().includes(needle),
        )
      : [...items];

    const factor = sort.dir === "asc" ? 1 : -1;
    filtered.sort((a, b) => {
      let cmp = 0;
      switch (sort.key) {
        case "name":
          cmp = extractFileName(a.path).localeCompare(
            extractFileName(b.path),
            undefined,
            { sensitivity: "base" },
          );
          break;
        case "ext":
          cmp = (a.extension ?? "").localeCompare(
            b.extension ?? "",
            undefined,
            { sensitivity: "base" },
          );
          break;
        case "size":
          cmp = a.size_bytes - b.size_bytes;
          break;
        case "date":
          cmp =
            a.last_modified.secs_since_epoch -
              b.last_modified.secs_since_epoch ||
            a.last_modified.nanos_since_epoch -
              b.last_modified.nanos_since_epoch;
          break;
        case "path":
          cmp = a.path.localeCompare(b.path, undefined, {
            sensitivity: "base",
          });
          break;
      }
      if (cmp !== 0) return cmp * factor;
      return b.size_bytes - a.size_bytes;
    });

    return filtered;
  }, [items, filterQuery, sort]);

  const visiblePaths = visibleItems.map((item) => item.path);
  const allSelected =
    visibleItems.length > 0 &&
    visibleItems.every((item) => selected.has(item.path));
  const totalSize = items.reduce((acc, item) => acc + item.size_bytes, 0);
  const selectedSize = items
    .filter((item) => selected.has(item.path))
    .reduce((acc, item) => acc + item.size_bytes, 0);

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div
        className="flex flex-wrap items-center justify-between gap-3 border-b px-4 py-2"
        style={{ borderColor: "var(--border)" }}
      >
        <div className="flex flex-wrap items-center gap-3">
          <div className="flex items-center gap-2 text-xs">
            <span style={{ color: "var(--text-muted)" }}>{t("large.min")}</span>
            <div className="flex items-center gap-1">
              {THRESHOLDS.map((th) => {
                const active = minSizeMb === th.value;
                return (
                  <button
                    key={th.value}
                    type="button"
                    onClick={() => onChangeThreshold(th.value)}
                    className="cursor-pointer rounded-md border px-2 py-0.5 font-mono text-[11px] transition-colors"
                    style={{
                      background: active
                        ? "var(--surface-hover)"
                        : "transparent",
                      borderColor: active ? "var(--accent)" : "var(--border)",
                      color: active ? "var(--text)" : "var(--text-muted)",
                    }}
                  >
                    {th.label}
                  </button>
                );
              })}
            </div>
          </div>

          {items.length > 0 && (
            <TableFilterInput
              value={filterQuery}
              onChange={setFilterQuery}
              matchCount={visibleItems.length}
              totalCount={items.length}
              unit={t("common.unitFile")}
            />
          )}
        </div>

        <div
          className="tabular flex items-center gap-4 font-mono text-[11px]"
          style={{ color: "var(--text-muted)" }}
        >
          <span>
            {t("large.found")}{" "}
            <strong style={{ color: "var(--text)" }}>{items.length}</strong>
          </span>
          <span>
            {t("large.total")}{" "}
            <strong style={{ color: "var(--text)" }}>
              {formatBytes(totalSize)}
            </strong>
          </span>
        </div>
      </div>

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

        {loading && items.length === 0 && (
          <div
            className="flex h-64 items-center justify-center gap-2 text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            <Loader2 className="h-4 w-4 animate-spin" />
            <span>{t("large.loading")}</span>
          </div>
        )}

        {!loading && !error && items.length === 0 && (
          <div
            className="flex h-64 items-center justify-center text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            {t("large.empty")}
          </div>
        )}

        {items.length > 0 && (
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
                  label={t("large.colName")}
                  sortKey="name"
                  currentSort={sort}
                  onSort={handleSort}
                  className="w-44 px-2 py-2"
                />
                <SortableHeader
                  label={t("large.colExt")}
                  sortKey="ext"
                  currentSort={sort}
                  onSort={handleSort}
                  className="w-20 px-2 py-2"
                />
                <SortableHeader
                  label={t("large.colSize")}
                  sortKey="size"
                  currentSort={sort}
                  onSort={handleSort}
                  align="right"
                  className="w-24 px-2 py-2"
                />
                <SortableHeader
                  label={t("large.colDate")}
                  sortKey="date"
                  currentSort={sort}
                  onSort={handleSort}
                  align="right"
                  className="w-28 px-2 py-2"
                />
                <SortableHeader
                  label={t("large.colPath")}
                  sortKey="path"
                  currentSort={sort}
                  onSort={handleSort}
                  className="px-4 py-2"
                />
              </tr>
            </thead>
            <tbody>
              {visibleItems.map((item) => {
                const isSelected = selected.has(item.path);
                const fileName = extractFileName(item.path);
                return (
                  <tr
                    key={item.path}
                    onClick={() => onToggleItem(item.path)}
                    className="cursor-pointer border-b transition-colors"
                    style={{
                      borderColor: "var(--border)",
                      background: isSelected
                        ? "var(--surface-hover)"
                        : "transparent",
                    }}
                  >
                    <td className="px-4 py-1.5">
                      <input
                        type="checkbox"
                        checked={isSelected}
                        onChange={() => onToggleItem(item.path)}
                        onClick={(e) => e.stopPropagation()}
                        className="h-3.5 w-3.5 cursor-pointer"
                        style={{ accentColor: "var(--accent)" }}
                      />
                    </td>
                    <td
                      className="truncate px-2 py-1.5 font-medium"
                      style={{ color: "var(--text)" }}
                      title={fileName}
                    >
                      {fileName}
                    </td>
                    <td className="px-2 py-1.5">
                      <span
                        className="inline-flex rounded border px-1.5 py-0.5 font-mono text-[10px] uppercase"
                        style={{
                          background: "var(--bg)",
                          borderColor: "var(--border)",
                          color: "var(--text-muted)",
                        }}
                      >
                        {item.extension ?? "—"}
                      </span>
                    </td>
                    <td
                      className="tabular px-2 py-1.5 text-right font-mono text-[11px] font-medium"
                      style={{ color: "var(--text)" }}
                    >
                      {formatBytes(item.size_bytes)}
                    </td>
                    <td
                      className="tabular px-2 py-1.5 text-right font-mono text-[11px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {formatRelativeTime(item.last_modified, locale)}
                    </td>
                    <td
                      className="truncate px-4 py-1.5 font-mono text-[11px]"
                      style={{ color: "var(--text-muted)" }}
                      title={item.path}
                    >
                      {item.path}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>

      <ActionFooter
        selectedCount={selected.size}
        selectedSize={selectedSize}
        onRequestDelete={onRequestDelete}
      />
    </div>
  );
}
