import { AlertTriangle, Loader2, Trash2 } from "lucide-react";

import { useI18n } from "../i18n";
import { formatBytes } from "../types";

interface ConfirmDeleteModalProps {
  count: number;
  totalBytes: number;
  permanent: boolean;
  isDeleting: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}

export function ConfirmDeleteModal({
  count,
  totalBytes,
  permanent,
  isDeleting,
  onCancel,
  onConfirm,
}: ConfirmDeleteModalProps) {
  const { t } = useI18n();
  const size = formatBytes(totalBytes);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4"
      style={{ background: "rgba(0, 0, 0, 0.65)" }}
    >
      <div
        className="w-full max-w-md rounded-lg border p-5"
        style={{
          background: "var(--surface)",
          borderColor: permanent ? "var(--danger-border)" : "var(--border)",
        }}
        role="dialog"
        aria-modal="true"
      >
        <div className="mb-3 flex items-center gap-2.5">
          {permanent ? (
            <AlertTriangle className="h-5 w-5" style={{ color: "var(--danger)" }} />
          ) : (
            <Trash2 className="h-5 w-5" style={{ color: "var(--accent)" }} />
          )}
          <h2 className="text-sm font-semibold" style={{ color: "var(--text)" }}>
            {permanent ? t("modal.titlePermanent") : t("modal.titleTrash")}
          </h2>
        </div>

        <p className="mb-4 text-xs leading-relaxed" style={{ color: "var(--text-muted)" }}>
          {permanent
            ? t("modal.descPermanent", { count, size })
            : t("modal.descTrash", { count, size })}
        </p>

        <div className="flex items-center justify-end gap-2">
          <button
            type="button"
            disabled={isDeleting}
            onClick={onCancel}
            className="cursor-pointer rounded-md border px-3 py-1.5 text-xs font-medium disabled:opacity-50"
            style={{
              background: "var(--bg)",
              borderColor: "var(--border)",
              color: "var(--text)",
            }}
          >
            {t("common.cancel")}
          </button>

          <button
            type="button"
            disabled={isDeleting}
            onClick={onConfirm}
            className="flex cursor-pointer items-center gap-1.5 rounded-md px-3.5 py-1.5 text-xs font-semibold disabled:opacity-60"
            style={{
              background: permanent ? "var(--danger)" : "var(--accent)",
              color: permanent ? "#ffffff" : "var(--accent-fg)",
            }}
          >
            {isDeleting && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
            <span>
              {permanent ? t("modal.confirmPermanent") : t("modal.confirmTrash")}
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}
