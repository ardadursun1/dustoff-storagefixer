import { useState } from "react";
import { Loader2, ShieldAlert, Trash2 } from "lucide-react";

import { useI18n } from "../i18n";
import {
  ecosystemLabel,
  formatBytes,
  formatRelativeTime,
  type ScanReport,
} from "../types";
import { TableFilterInput } from "./TableFilterInput";

interface QuickCleanViewProps {
  report: ScanReport | null;
  loading: boolean;
  error: string | null;
  includeSystem: boolean;
  selected: Set<string>;
  onToggleSystem: () => void;
  onToggleItem: (path: string) => void;
  onToggleAll: (visiblePaths: string[]) => void;
  onRequestDelete: (permanent: boolean) => void;
}

export function QuickCleanView({
  report,
  loading,
  error,
  includeSystem,
  selected,
  onToggleSystem,
  onToggleItem,
  onToggleAll,
  onRequestDelete,
}: QuickCleanViewProps) {
  const { locale, t } = useI18n();
  const [filterQuery, setFilterQuery] = useState("");
  const items = report?.items ?? [];
  const needle = filterQuery.trim().toLowerCase();
  const visibleItems = needle
    ? items.filter(
        (item) =>
          item.path.toLowerCase().includes(needle) ||
          item.ecosystem.toLowerCase().includes(needle) ||
          ecosystemLabel(item.ecosystem).toLowerCase().includes(needle),
      )
    : items;
  const visiblePaths = visibleItems.map((item) => item.path);
  const allSelected =
    visibleItems.length > 0 &&
    visibleItems.every((item) => selected.has(item.path));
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
          <label className="flex cursor-pointer items-center gap-2 text-xs">
            <input
              type="checkbox"
              checked={includeSystem}
              onChange={onToggleSystem}
              className="h-3.5 w-3.5 cursor-pointer"
              style={{ accentColor: "var(--accent)" }}
            />
            <span style={{ color: "var(--text)" }}>
              {t("clean.includeSystem")}
            </span>
            <code
              className="rounded border px-1.5 py-0.5 font-mono text-[10px]"
              style={{
                background: "var(--bg)",
                borderColor: "var(--border)",
                color: "var(--text-muted)",
              }}
            >
              --system
            </code>
          </label>

          {items.length > 0 && (
            <TableFilterInput
              value={filterQuery}
              onChange={setFilterQuery}
              matchCount={visibleItems.length}
              totalCount={items.length}
              unit={t("common.unitItem")}
            />
          )}
        </div>

        {report && (
          <div
            className="tabular flex items-center gap-4 font-mono text-[11px]"
            style={{ color: "var(--text-muted)" }}
          >
            <span>
              {t("clean.found")}{" "}
              <strong style={{ color: "var(--text)" }}>
                {report.items.length}
              </strong>
            </span>
            <span>
              {t("clean.total")}{" "}
              <strong style={{ color: "var(--text)" }}>
                {formatBytes(report.total_size_bytes)}
              </strong>
            </span>
          </div>
        )}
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

        {loading && !report && (
          <div
            className="flex h-64 items-center justify-center gap-2 text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            <Loader2 className="h-4 w-4 animate-spin" />
            <span>{t("clean.loading")}</span>
          </div>
        )}

        {!loading && !error && report && items.length === 0 && (
          <div
            className="flex h-64 items-center justify-center text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            {t("clean.empty")}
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
                <th className="w-24 px-2 py-2 font-medium">{t("clean.colEcosystem")}</th>
                <th className="w-24 px-2 py-2 text-right font-medium">{t("clean.colSize")}</th>
                <th className="w-28 px-2 py-2 text-right font-medium">{t("clean.colModified")}</th>
                <th className="px-4 py-2 font-medium">{t("clean.colPath")}</th>
              </tr>
            </thead>
            <tbody>
              {visibleItems.map((item) => {
                const isSelected = selected.has(item.path);
                return (
                  <tr
                    key={item.path}
                    onClick={() => onToggleItem(item.path)}
                    className="cursor-pointer border-b transition-colors"
                    style={{
                      borderColor: "var(--border)",
                      background: isSelected ? "var(--surface-hover)" : "transparent",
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
                    <td className="px-2 py-1.5">
                      <span
                        className="inline-flex rounded border px-1.5 py-0.5 font-mono text-[10px]"
                        style={{
                          background: "var(--bg)",
                          borderColor: "var(--border)",
                          color:
                            item.ecosystem === "SystemCache"
                              ? "var(--accent)"
                              : "var(--text-muted)",
                        }}
                      >
                        {ecosystemLabel(item.ecosystem)}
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

interface ActionFooterProps {
  selectedCount: number;
  selectedSize: number;
  onRequestDelete: (permanent: boolean) => void;
}

export function ActionFooter({
  selectedCount,
  selectedSize,
  onRequestDelete,
}: ActionFooterProps) {
  const { t } = useI18n();
  const disabled = selectedCount === 0;
  return (
    <div
      className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t px-4 py-2.5"
      style={{
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      <div
        className="tabular font-mono text-[11px]"
        style={{ color: "var(--text-muted)" }}
      >
        {disabled ? (
          <span className="font-sans">{t("footer.selectPrompt")}</span>
        ) : (
          <span>
            {t("footer.selected")}{" "}
            <strong style={{ color: "var(--text)" }}>{selectedCount}</strong>{" "}
            — {t("footer.reclaim")}{" "}
            <strong style={{ color: "var(--text)" }}>
              {formatBytes(selectedSize)}
            </strong>
          </span>
        )}
      </div>

      <div className="flex items-center gap-1.5">
        <button
          type="button"
          disabled={disabled}
          onClick={() => onRequestDelete(true)}
          className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium transition-opacity disabled:cursor-not-allowed disabled:opacity-40"
          style={{
            background: "var(--danger-bg)",
            borderColor: "var(--danger-border)",
            color: "var(--danger)",
          }}
        >
          <ShieldAlert className="h-3.5 w-3.5" />
          <span>{t("common.permanentDelete")}</span>
        </button>

        <button
          type="button"
          disabled={disabled}
          onClick={() => onRequestDelete(false)}
          className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-3 text-xs font-medium transition-opacity disabled:cursor-not-allowed disabled:opacity-40"
          style={{
            background: "var(--accent)",
            color: "var(--accent-fg)",
          }}
        >
          <Trash2 className="h-3.5 w-3.5" />
          <span>{t("common.sendToTrash")}</span>
        </button>
      </div>
    </div>
  );
}
