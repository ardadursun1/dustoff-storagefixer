import { AlertTriangle, ChevronRight, File, Folder, Loader2 } from "lucide-react";

import {
  formatBytes,
  formatRelativeTime,
  splitPathSegments,
  type DiskAnalysisReport,
} from "../types";

interface DiskAnalyzerViewProps {
  report: DiskAnalysisReport | null;
  loading: boolean;
  error: string | null;
  onNavigate: (path: string) => void;
}

export function DiskAnalyzerView({
  report,
  loading,
  error,
  onNavigate,
}: DiskAnalyzerViewProps) {
  const segments = report ? splitPathSegments(report.root) : [];

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div
        className="flex flex-wrap items-center justify-between gap-2 border-b px-5 py-3"
        style={{ borderColor: "var(--border)" }}
      >
        <div className="flex min-w-0 flex-wrap items-center gap-1 text-xs">
          {segments.map((seg, idx) => (
            <div key={seg.path} className="flex items-center gap-1">
              {idx > 0 && (
                <ChevronRight
                  className="h-3.5 w-3.5 shrink-0"
                  style={{ color: "var(--text-muted)" }}
                />
              )}
              <button
                type="button"
                onClick={() => onNavigate(seg.path)}
                className="cursor-pointer rounded px-1.5 py-0.5 font-mono transition-colors hover:underline"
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

        {report && (
          <div
            className="tabular flex shrink-0 items-center gap-4 text-xs"
            style={{ color: "var(--text-muted)" }}
          >
            <span>
              Toplam:{" "}
              <strong style={{ color: "var(--text)" }}>
                {formatBytes(report.total_size_bytes)}
              </strong>
            </span>
            <span>
              Dosya:{" "}
              <strong style={{ color: "var(--text)" }}>
                {report.total_file_count.toLocaleString("tr-TR")}
              </strong>
            </span>
            {report.error_count > 0 && (
              <span
                className="flex items-center gap-1"
                style={{ color: "var(--accent)" }}
              >
                <AlertTriangle className="h-3.5 w-3.5" />
                {report.error_count} atlandı
              </span>
            )}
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
            <span>Dizin analiz ediliyor...</span>
          </div>
        )}

        {!loading && !error && report && report.entries.length === 0 && (
          <div
            className="flex h-64 items-center justify-center text-sm"
            style={{ color: "var(--text-muted)" }}
          >
            Bu klasörde gösterilecek öğe bulunamadı.
          </div>
        )}

        {report && report.entries.length > 0 && (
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
                <th className="px-5 py-2.5 font-medium">Ad</th>
                <th className="w-56 px-3 py-2.5 font-medium">Dağılım</th>
                <th className="w-20 px-3 py-2.5 text-right font-medium">Yüzde</th>
                <th className="w-28 px-3 py-2.5 text-right font-medium">Boyut</th>
                <th className="w-24 px-3 py-2.5 text-right font-medium">Dosya</th>
                <th className="w-28 px-5 py-2.5 text-right font-medium">Tarih</th>
              </tr>
            </thead>
            <tbody>
              {report.entries.map((entry) => (
                <tr
                  key={entry.path}
                  onClick={() => {
                    if (entry.is_dir) onNavigate(entry.path);
                  }}
                  className={`border-b transition-colors ${entry.is_dir ? "cursor-pointer" : ""}`}
                  style={{ borderColor: "var(--border)" }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.background = "var(--surface-hover)";
                  }}
                  onMouseLeave={(e) => {
                    e.currentTarget.style.background = "transparent";
                  }}
                >
                  <td className="px-5 py-2.5">
                    <div className="flex items-center gap-2.5">
                      {entry.is_dir ? (
                        <Folder
                          className="h-4 w-4 shrink-0"
                          style={{ color: "var(--accent)" }}
                        />
                      ) : (
                        <File
                          className="h-4 w-4 shrink-0"
                          style={{ color: "var(--text-muted)" }}
                        />
                      )}
                      <span
                        className={`truncate font-medium ${entry.is_dir ? "" : "font-normal"}`}
                        style={{ color: "var(--text)" }}
                        title={entry.path}
                      >
                        {entry.name}
                      </span>
                    </div>
                  </td>
                  <td className="px-3 py-2.5">
                    <div
                      className="h-2 w-full overflow-hidden rounded-sm"
                      style={{ background: "var(--bar-track)" }}
                    >
                      <div
                        className="h-full rounded-sm transition-all duration-200"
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
                    className="tabular px-3 py-2.5 text-right"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {entry.percentage.toFixed(1)}%
                  </td>
                  <td
                    className="tabular px-3 py-2.5 text-right font-medium"
                    style={{ color: "var(--text)" }}
                  >
                    {formatBytes(entry.size_bytes)}
                  </td>
                  <td
                    className="tabular px-3 py-2.5 text-right"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {entry.file_count.toLocaleString("tr-TR")}
                  </td>
                  <td
                    className="tabular px-5 py-2.5 text-right"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {formatRelativeTime(entry.last_modified)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
