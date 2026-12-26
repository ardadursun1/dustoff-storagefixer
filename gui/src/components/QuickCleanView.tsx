import { Loader2, ShieldAlert, Trash2 } from "lucide-react";

import {
  ecosystemLabel,
  formatBytes,
  formatRelativeTime,
  type Ecosystem,
  type ScanReport,
} from "../types";

interface QuickCleanViewProps {
  report: ScanReport | null;
  loading: boolean;
  error: string | null;
  includeSystem: boolean;
  selected: Set<string>;
  onToggleSystem: () => void;
  onToggleItem: (path: string) => void;
  onToggleAll: () => void;
  onRequestDelete: (permanent: boolean) => void;
}

function badgeStyle(ecosystem: Ecosystem): React.CSSProperties {
  switch (ecosystem) {
    case "SystemCache":
      return {
        color: "#c084fc",
        borderColor: "rgba(192, 132, 252, 0.4)",
        background: "rgba(192, 132, 252, 0.1)",
      };
    case "Rust":
      return {
        color: "#f59e0b",
        borderColor: "rgba(245, 158, 11, 0.4)",
        background: "rgba(245, 158, 11, 0.1)",
      };
    case "Node":
      return {
        color: "#4ade80",
        borderColor: "rgba(74, 222, 128, 0.38)",
        background: "rgba(74, 222, 128, 0.1)",
      };
    case "Python":
      return {
        color: "#60a5fa",
        borderColor: "rgba(96, 165, 250, 0.38)",
        background: "rgba(96, 165, 250, 0.1)",
      };
    default:
      return {
        color: "var(--text-muted)",
        borderColor: "var(--border)",
        background: "var(--bg)",
      };
  }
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
  const items = report?.items ?? [];
  const allSelected = items.length > 0 && selected.size === items.length;
  const selectedSize = items
    .filter((item) => selected.has(item.path))
    .reduce((acc, item) => acc + item.size_bytes, 0);

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div
        className="flex flex-wrap items-center justify-between gap-3 border-b px-5 py-3"
        style={{ borderColor: "var(--border)" }}
      >
        <label className="flex cursor-pointer items-center gap-2 text-xs">
          <input
            type="checkbox"
            checked={includeSystem}
            onChange={onToggleSystem}
            className="h-3.5 w-3.5 cursor-pointer accent-amber-500"
          />
          <span style={{ color: "var(--text)" }}>
            Sistem Önbelleklerini Dahil Et
          </span>
          <code
            className="rounded border px-1.5 py-0.5 text-[10px]"
            style={{
              background: "var(--bg)",
              borderColor: "var(--border)",
              color: "var(--text-muted)",
            }}
          >
            --system
          </code>
        </label>

        {report && (
          <div
            className="tabular flex items-center gap-4 text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            <span>
              Bulunan:{" "}
              <strong style={{ color: "var(--text)" }}>
                {report.items.length} öğe
              </strong>
            </span>
            <span>
              Toplam:{" "}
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
            className="m-5 rounded-md border p-4 text-xs"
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
            className="flex h-64 items-center justify-center gap-2 text-sm"
            style={{ color: "var(--text-muted)" }}
          >
            <Loader2 className="h-4 w-4 animate-spin" />
            <span>Geliştirici artıkları taranıyor...</span>
          </div>
        )}

        {!loading && !error && report && items.length === 0 && (
          <div
            className="flex h-64 items-center justify-center text-sm"
            style={{ color: "var(--text-muted)" }}
          >
            Temizlenebilir geliştirici artığı bulunamadı.
          </div>
        )}

        {items.length > 0 && (
          <table className="w-full border-collapse text-left text-xs">
            <thead
              className="sticky top-0 z-10 border-b text-[11px] uppercase tracking-wider"
              style={{
                background: "var(--surface)",
                borderColor: "var(--border)",
                color: "var(--text-muted)",
              }}
            >
              <tr>
                <th className="w-10 px-5 py-2.5">
                  <input
                    type="checkbox"
                    checked={allSelected}
                    onChange={onToggleAll}
                    aria-label="Tümünü seç"
                    className="h-3.5 w-3.5 cursor-pointer accent-amber-500"
                  />
                </th>
                <th className="w-28 px-2 py-2.5 font-medium">Ekosistem</th>
                <th className="w-28 px-3 py-2.5 text-right font-medium">Boyut</th>
                <th className="w-28 px-3 py-2.5 text-right font-medium">Son Değiş.</th>
                <th className="px-5 py-2.5 font-medium">Yol</th>
              </tr>
            </thead>
            <tbody>
              {items.map((item) => {
                const isSelected = selected.has(item.path);
                return (
                  <tr
                    key={item.path}
                    onClick={() => onToggleItem(item.path)}
                    className="cursor-pointer border-b transition-colors"
                    style={{
                      borderColor: "var(--border)",
                      background: isSelected ? "var(--accent-soft)" : "transparent",
                    }}
                  >
                    <td className="px-5 py-2.5">
                      <input
                        type="checkbox"
                        checked={isSelected}
                        onChange={() => onToggleItem(item.path)}
                        onClick={(e) => e.stopPropagation()}
                        className="h-3.5 w-3.5 cursor-pointer accent-amber-500"
                      />
                    </td>
                    <td className="px-2 py-2.5">
                      <span
                        className="inline-flex rounded border px-1.5 py-0.5 text-[10px] font-semibold"
                        style={badgeStyle(item.ecosystem)}
                      >
                        {ecosystemLabel(item.ecosystem)}
                      </span>
                    </td>
                    <td
                      className="tabular px-3 py-2.5 text-right font-medium"
                      style={{ color: "var(--text)" }}
                    >
                      {formatBytes(item.size_bytes)}
                    </td>
                    <td
                      className="tabular px-3 py-2.5 text-right"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {formatRelativeTime(item.last_modified)}
                    </td>
                    <td
                      className="truncate px-5 py-2.5 font-mono text-[11px]"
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
  const disabled = selectedCount === 0;
  return (
    <div
      className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t px-5 py-3"
      style={{
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      <div className="tabular text-xs" style={{ color: "var(--text-muted)" }}>
        {disabled ? (
          <span>Silmek için listeden öğe seçin</span>
        ) : (
          <span>
            Seçili:{" "}
            <strong style={{ color: "var(--text)" }}>{selectedCount} öğe</strong>{" "}
            — Açılacak alan:{" "}
            <strong style={{ color: "var(--accent)" }}>
              {formatBytes(selectedSize)}
            </strong>
          </span>
        )}
      </div>

      <div className="flex items-center gap-2">
        <button
          type="button"
          disabled={disabled}
          onClick={() => onRequestDelete(true)}
          className="flex cursor-pointer items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium transition-opacity disabled:cursor-not-allowed disabled:opacity-40"
          style={{
            background: "var(--danger-bg)",
            borderColor: "var(--danger-border)",
            color: "var(--danger)",
          }}
        >
          <ShieldAlert className="h-3.5 w-3.5" />
          <span>Kalıcı Sil</span>
        </button>

        <button
          type="button"
          disabled={disabled}
          onClick={() => onRequestDelete(false)}
          className="flex cursor-pointer items-center gap-1.5 rounded-md px-3.5 py-1.5 text-xs font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-40"
          style={{
            background: "var(--accent)",
            color: "var(--accent-fg)",
          }}
        >
          <Trash2 className="h-3.5 w-3.5" />
          <span>Çöp Kutusuna Taşı</span>
        </button>
      </div>
    </div>
  );
}
