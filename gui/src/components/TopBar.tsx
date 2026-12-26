import { FolderOpen, Loader2, Moon, RefreshCw, Sun } from "lucide-react";

interface TopBarProps {
  currentPath: string;
  isScanning: boolean;
  theme: "dark" | "light";
  onPickFolder: () => void;
  onRefresh: () => void;
  onToggleTheme: () => void;
}

export function TopBar({
  currentPath,
  isScanning,
  theme,
  onPickFolder,
  onRefresh,
  onToggleTheme,
}: TopBarProps) {
  return (
    <header
      className="flex h-14 shrink-0 items-center gap-3 border-b px-4"
      style={{
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      <div
        className="flex min-w-0 flex-1 items-center gap-2 rounded-md border px-3 py-1.5 text-xs"
        style={{
          background: "var(--bg)",
          borderColor: "var(--border)",
        }}
        title={currentPath}
      >
        <span
          className="shrink-0 font-medium"
          style={{ color: "var(--text-muted)" }}
        >
          Dizin
        </span>
        <span className="truncate font-mono" style={{ color: "var(--text)" }}>
          {currentPath || "Yükleniyor..."}
        </span>
      </div>

      <div className="flex shrink-0 items-center gap-2">
        {isScanning && (
          <div
            className="flex items-center gap-1.5 rounded-md border px-2.5 py-1.5 text-xs font-medium"
            style={{
              background: "var(--accent-soft)",
              borderColor: "var(--accent)",
              color: "var(--accent)",
            }}
          >
            <Loader2 className="h-3.5 w-3.5 animate-spin" />
            <span>Taranıyor</span>
          </div>
        )}

        <button
          type="button"
          onClick={onPickFolder}
          className="flex cursor-pointer items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium transition-colors"
          style={{
            background: "var(--bg)",
            borderColor: "var(--border)",
            color: "var(--text)",
          }}
        >
          <FolderOpen className="h-3.5 w-3.5" />
          <span>Klasör Seç</span>
        </button>

        <button
          type="button"
          onClick={onRefresh}
          disabled={isScanning || !currentPath}
          className="flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-50"
          style={{
            background: "var(--accent)",
            color: "var(--accent-fg)",
          }}
        >
          <RefreshCw className={`h-3.5 w-3.5 ${isScanning ? "animate-spin" : ""}`} />
          <span>Tara</span>
        </button>

        <button
          type="button"
          onClick={onToggleTheme}
          aria-label="Temayı değiştir"
          className="flex h-8 w-8 cursor-pointer items-center justify-center rounded-md border transition-colors"
          style={{
            background: "var(--bg)",
            borderColor: "var(--border)",
            color: "var(--text-muted)",
          }}
        >
          {theme === "dark" ? (
            <Sun className="h-4 w-4" />
          ) : (
            <Moon className="h-4 w-4" />
          )}
        </button>
      </div>
    </header>
  );
}
