import { AlertTriangle, CheckCircle2, X } from "lucide-react";

import { useI18n } from "../i18n";
import { formatBytes, type DeleteReport } from "../types";

interface DeleteResultBannerProps {
  report: DeleteReport;
  onDismiss: () => void;
}

export function DeleteResultBanner({ report, onDismiss }: DeleteResultBannerProps) {
  const { t } = useI18n();
  const hasErrors = report.failed_items.length > 0;

  return (
    <div
      className="mx-4 mt-3 rounded-md border px-3.5 py-2.5 text-xs"
      style={{
        background: hasErrors ? "var(--accent-soft)" : "var(--success-bg)",
        borderColor: hasErrors ? "var(--accent)" : "var(--success)",
      }}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="flex items-start gap-2">
          {hasErrors ? (
            <AlertTriangle
              className="mt-0.5 h-4 w-4 shrink-0"
              style={{ color: "var(--accent)" }}
            />
          ) : (
            <CheckCircle2
              className="mt-0.5 h-4 w-4 shrink-0"
              style={{ color: "var(--success)" }}
            />
          )}
          <div>
            <div className="tabular font-medium" style={{ color: "var(--text)" }}>
              {t("banner.summary", {
                count: report.deleted_items.length,
                size: formatBytes(report.reclaimed_bytes),
              })}{" "}
              {report.mode === "Permanent"
                ? t("banner.modePermanent")
                : t("banner.modeTrash")}
            </div>
            {hasErrors && (
              <ul className="mt-1 space-y-0.5 text-[11px]" style={{ color: "var(--danger)" }}>
                {report.failed_items.slice(0, 5).map((item) => (
                  <li key={item.path} className="font-mono">
                    {item.path}: {item.reason}
                  </li>
                ))}
                {report.failed_items.length > 5 && (
                  <li>
                    {t("banner.moreErrors", { count: report.failed_items.length - 5 })}
                  </li>
                )}
              </ul>
            )}
          </div>
        </div>

        <button
          type="button"
          onClick={onDismiss}
          aria-label={t("banner.dismiss")}
          className="cursor-pointer rounded p-0.5"
          style={{ color: "var(--text-muted)" }}
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </div>
  );
}
