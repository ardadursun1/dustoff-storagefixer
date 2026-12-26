import { useState } from "react";
import { AlertTriangle, FolderSearch, Loader2, Sparkles } from "lucide-react";

import { useI18n } from "../i18n";
import {
  formatBytes,
  formatRelativeTime,
  type DuplicateScanReport,
} from "../types";
import { ActionFooter } from "./QuickCleanView";
import { TableFilterInput } from "./TableFilterInput";

const THRESHOLDS = [
  { label: "1 MB", value: 1 },
  { label: "10 MB", value: 10 },
  { label: "50 MB", value: 50 },
  { label: "100 MB", value: 100 },
];

interface DuplicatesViewProps {
  report: DuplicateScanReport | null;
  loading: boolean;
  error: string | null;
  minSizeMb: number;
  selected: Set<string>;
  onChangeThreshold: (mb: number) => void;
  onToggleItem: (path: string) => void;
  onAutoSelectCopies: (paths: string[]) => void;
  onRevealInExplorer: (path: string) => void;
  onRequestDelete: (permanent: boolean) => void;
}

export function DuplicatesView({
  report,
  loading,
  error,
  minSizeMb,
  selected,
  onChangeThreshold,
  onToggleItem,
  onAutoSelectCopies,
  onRevealInExplorer,
  onRequestDelete,
}: DuplicatesViewProps) {
  const { locale, t } = useI18n();
  const [filterQuery, setFilterQuery] = useState("");
  const groups = report?.groups ?? [];
  const needle = filterQuery.trim().toLowerCase();

  const visibleGroups = needle
    ? groups.filter(
        (group) =>
          group.hash.toLowerCase().includes(needle) ||
          group.files.some((f) => f.path.toLowerCase().includes(needle)),
      )
    : groups;

  const sizeMap = new Map<string, number>();
  for (const group of groups) {
    for (const file of group.files) {
      sizeMap.set(file.path, group.file_size);
    }
  }
  const selectedSize = Array.from(selected).reduce(
    (acc, path) => acc + (sizeMap.get(path) ?? 0),
    0,
  );

  const handleAutoSelect = () => {
    const copies: string[] = [];
    for (const group of visibleGroups) {
      // Keep index 0 (oldest/original) unselected for safety.
      for (const file of group.files.slice(1)) {
        copies.push(file.path);
      }
    }
    onAutoSelectCopies(copies);
  };

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div
        className="flex flex-wrap items-center justify-between gap-3 border-b px-4 py-2"
        style={{ borderColor: "var(--border)" }}
      >
        <div className="flex flex-wrap items-center gap-3">
          <div className="flex items-center gap-2 text-xs">
            <span style={{ color: "var(--text-muted)" }}>{t("dup.min")}</span>
            <div className="flex items-center gap-1">
              {THRESHOLDS.map((t) => {
                const active = minSizeMb === t.value;
                return (
                  <button
                    key={t.value}
                    type="button"
                    onClick={() => onChangeThreshold(t.value)}
                    className="cursor-pointer rounded-md border px-2 py-0.5 font-mono text-[11px] transition-colors"
                    style={{
                      background: active ? "var(--surface-hover)" : "transparent",
                      borderColor: active ? "var(--accent)" : "var(--border)",
                      color: active ? "var(--text)" : "var(--text-muted)",
                    }}
                  >
                    {t.label}
                  </button>
                );
              })}
            </div>
          </div>

          {groups.length > 0 && (
            <>
              <TableFilterInput
                value={filterQuery}
                onChange={setFilterQuery}
                matchCount={visibleGroups.length}
                totalCount={groups.length}
                unit={t("common.unitGroup")}
              />

              <button
                type="button"
                onClick={handleAutoSelect}
                className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium transition-colors hover:bg-[var(--surface-hover)]"
                style={{
                  background: "var(--bg)",
                  borderColor: "var(--border)",
                  color: "var(--text)",
                }}
                title={t("dup.autoSelectTitle")}
              >
                <Sparkles className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
                <span>{t("dup.autoSelect")}</span>
              </button>
            </>
          )}
        </div>

        {report && (
          <div
            className="tabular flex items-center gap-4 font-mono text-[11px]"
            style={{ color: "var(--text-muted)" }}
          >
            <span>
              {t("dup.groups")}{" "}
              <strong style={{ color: "var(--text)" }}>{groups.length}</strong>
            </span>
            <span>
              {t("dup.copies")}{" "}
              <strong style={{ color: "var(--text)" }}>
                {report.total_duplicate_files}
              </strong>
            </span>
            <span>
              {t("dup.reclaimable")}{" "}
              <strong style={{ color: "var(--text)" }}>
                {formatBytes(report.total_wasted_bytes)}
              </strong>
            </span>
          </div>
        )}
      </div>

      <div className="min-h-0 flex-1 overflow-auto p-4">
        {error && (
          <div
            className="mb-3 rounded-md border p-3 text-xs"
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
            <span>{t("dup.loading")}</span>
          </div>
        )}

        {!loading && !error && report && visibleGroups.length === 0 && (
          <div
            className="flex h-64 items-center justify-center text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            {groups.length === 0 ? t("dup.empty") : t("dup.emptyFiltered")}
          </div>
        )}

        {visibleGroups.length > 0 && (
          <div className="flex flex-col gap-3">
            {visibleGroups.map((group) => {
              const allInGroupSelected =
                group.files.length > 0 &&
                group.files.every((f) => selected.has(f.path));

              return (
                <section
                  key={group.hash}
                  className="overflow-hidden rounded-md border"
                  style={{
                    background: "var(--surface)",
                    borderColor: allInGroupSelected
                      ? "var(--danger-border)"
                      : "var(--border)",
                  }}
                >
                  <div
                    className="flex flex-wrap items-center justify-between gap-2 border-b px-3 py-2 text-[11px]"
                    style={{
                      background: "var(--bg)",
                      borderColor: "var(--border)",
                    }}
                  >
                    <div className="tabular flex items-center gap-3 font-mono">
                      <span className="font-semibold" style={{ color: "var(--text)" }}>
                        {formatBytes(group.file_size)}
                      </span>
                      <span style={{ color: "var(--text-muted)" }}>
                        {t("dup.copyCount", { count: group.files.length })}
                      </span>
                      <span style={{ color: "var(--text-muted)" }}>
                        {t("dup.wasted")}{" "}
                        <strong style={{ color: "var(--text)" }}>
                          {formatBytes(group.wasted_bytes)}
                        </strong>
                      </span>
                    </div>

                    <div className="flex items-center gap-3">
                      {allInGroupSelected && (
                        <span
                          className="flex items-center gap-1 text-[11px] font-medium"
                          style={{ color: "var(--danger)" }}
                        >
                          <AlertTriangle className="h-3.5 w-3.5" />
                          {t("dup.allSelectedWarning")}
                        </span>
                      )}
                      <span
                        className="font-mono text-[10px]"
                        style={{ color: "var(--text-muted)" }}
                        title={group.hash}
                      >
                        #{group.hash.slice(0, 10)}
                      </span>
                    </div>
                  </div>

                  <div className="divide-y divide-[var(--border)]">
                    {group.files.map((file, idx) => {
                      const isSelected = selected.has(file.path);
                      return (
                        <div
                          key={file.path}
                          onClick={() => onToggleItem(file.path)}
                          className="group flex cursor-pointer items-center gap-3 px-3 py-1.5 text-xs transition-colors"
                          style={{
                            background: isSelected
                              ? "var(--surface-hover)"
                              : "transparent",
                          }}
                        >
                          <input
                            type="checkbox"
                            checked={isSelected}
                            onChange={() => onToggleItem(file.path)}
                            onClick={(e) => e.stopPropagation()}
                            className="h-3.5 w-3.5 shrink-0 cursor-pointer"
                            style={{ accentColor: "var(--accent)" }}
                          />

                          <span
                            className="min-w-0 flex-1 truncate font-mono text-[11px]"
                            style={{ color: "var(--text)" }}
                            title={file.path}
                          >
                            {file.path}
                          </span>

                          {idx === 0 && (
                            <span
                              className="shrink-0 rounded border px-1.5 py-0.5 text-[10px]"
                              style={{
                                background: "var(--bg)",
                                borderColor: "var(--border)",
                                color: "var(--text-muted)",
                              }}
                            >
                              {t("dup.original")}
                            </span>
                          )}

                          <span
                            className="tabular w-24 shrink-0 text-right font-mono text-[11px]"
                            style={{ color: "var(--text-muted)" }}
                          >
                            {formatRelativeTime(file.last_modified, locale)}
                          </span>

                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              onRevealInExplorer(file.path);
                            }}
                            title={t("common.revealInExplorer")}
                            aria-label={t("common.revealInExplorer")}
                            className="shrink-0 cursor-pointer rounded p-1 opacity-0 transition-opacity hover:bg-[var(--bg)] group-hover:opacity-100"
                            style={{ color: "var(--text-muted)" }}
                          >
                            <FolderSearch className="h-3.5 w-3.5" />
                          </button>
                        </div>
                      );
                    })}
                  </div>
                </section>
              );
            })}
          </div>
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
