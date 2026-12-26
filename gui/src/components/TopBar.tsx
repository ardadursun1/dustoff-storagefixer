import { FolderOpen, Loader2, Moon, RefreshCw, Sun, X } from "lucide-react";

import { useI18n } from "../i18n";

interface TopBarProps {
  currentPath: string;
  isScanning: boolean;
  theme: "dark" | "light";
  onPickFolder: () => void;
  onRefresh: () => void;
  onCancel: () => void;
  onToggleTheme: () => void;
}

export function TopBar({
  currentPath,
  isScanning,
  theme,
  onPickFolder,
  onRefresh,
  onCancel,
  onToggleTheme,
}: TopBarProps) {
  const { t } = useI18n();

  return (
    <header
      className="relative flex h-11 shrink-0 items-center gap-2 border-b px-3"
      style={{
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      <div
        className="flex min-w-0 flex-1 items-center gap-2 rounded-md border px-2.5 py-1 text-xs"
        style={{
          background: "var(--bg)",
          borderColor: "var(--border)",
        }}
        title={currentPath}
      >
        <span className="truncate font-mono" style={{ color: "var(--text)" }}>
          {currentPath || "..."}
        </span>
      </div>

      <div className="flex shrink-0 items-center gap-1.5">
        <button
          type="button"
          onClick={onPickFolder}
          className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium transition-colors"
          style={{
            background: "var(--bg)",
            borderColor: "var(--border)",
            color: "var(--text)",
          }}
        >
          <FolderOpen className="h-3.5 w-3.5" style={{ color: "var(--text-muted)" }} />
          <span>{t("topbar.pickFolder")}</span>
        </button>

        {isScanning && (
          <button
            type="button"
            onClick={onCancel}
            className="flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2.5 text-xs font-medium transition-colors"
            style={{
              background: "var(--danger-bg)",
              borderColor: "var(--danger-border)",
              color: "var(--danger)",
            }}
          >
            <X className="h-3.5 w-3.5" />
            <span>{t("topbar.cancel")}</span>
          </button>
        )}

        <button
          type="button"
          onClick={onRefresh}
          disabled={isScanning || !currentPath}
          className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2.5 text-xs font-medium transition-opacity disabled:cursor-not-allowed disabled:opacity-60"
          style={{
            background: "var(--accent)",
            color: "var(--accent-fg)",
          }}
        >
          {isScanning ? (
            <>
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
              <span>{t("topbar.scanning")}</span>
            </>
          ) : (
            <>
              <RefreshCw className="h-3.5 w-3.5" />
              <span>{t("topbar.scan")}</span>
            </>
          )}
        </button>

        <button
          type="button"
          onClick={onToggleTheme}
          aria-label={t("topbar.toggleTheme")}
          className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border transition-colors"
          style={{
            background: "var(--bg)",
            borderColor: "var(--border)",
            color: "var(--text-muted)",
          }}
        >
          {theme === "dark" ? (
            <Sun className="h-3.5 w-3.5" />
          ) : (
            <Moon className="h-3.5 w-3.5" />
          )}
        </button>
      </div>

      {isScanning && (
        <div
          className="pointer-events-none absolute inset-x-0 bottom-0 h-[2px] overflow-hidden"
          style={{ background: "var(--bar-track)" }}
        >
          <div
            className="scan-bar-indicator h-full"
            style={{ background: "var(--accent)" }}
          />
        </div>
      )}
    </header>
  );
}
