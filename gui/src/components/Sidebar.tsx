import {
  Copy,
  Download,
  FileSearch,
  HardDrive,
  Home,
  Settings,
  Trash2,
} from "lucide-react";

import { useI18n, type TranslationKey } from "../i18n";
import type { ActiveTab, QuickPath } from "../types";

interface SidebarProps {
  activeTab: ActiveTab;
  currentPath: string;
  quickPaths: QuickPath[];
  onSelectTab: (tab: ActiveTab) => void;
  onSelectPath: (path: string) => void;
}

const NAV_ITEMS: { id: ActiveTab; labelKey: TranslationKey; icon: typeof HardDrive }[] = [
  { id: "analyzer", labelKey: "nav.analyzer", icon: HardDrive },
  { id: "quick-clean", labelKey: "nav.quickClean", icon: Trash2 },
  { id: "large-files", labelKey: "nav.largeFiles", icon: FileSearch },
  { id: "duplicates", labelKey: "nav.duplicates", icon: Copy },
];

function quickIcon(kind: QuickPath["kind"]) {
  switch (kind) {
    case "home":
      return Home;
    case "downloads":
      return Download;
    default:
      return HardDrive;
  }
}

export function Sidebar({
  activeTab,
  currentPath,
  quickPaths,
  onSelectTab,
  onSelectPath,
}: SidebarProps) {
  const { t } = useI18n();
  const settingsActive = activeTab === "settings";

  return (
    <aside
      className="flex w-52 shrink-0 flex-col border-r"
      style={{
        background: "var(--sidebar)",
        borderColor: "var(--border)",
      }}
    >
      <div
        className="flex h-11 shrink-0 items-center justify-between border-b px-3.5"
        style={{ borderColor: "var(--border)" }}
      >
        <span
          className="text-sm font-semibold tracking-tight"
          style={{ color: "var(--text)" }}
        >
          Dustoff
        </span>
        <span
          className="font-mono text-[10px]"
          style={{ color: "var(--text-muted)" }}
        >
          v1.0.0
        </span>
      </div>

      <div className="flex flex-1 flex-col gap-5 overflow-y-auto px-2 py-3">
        <nav className="flex flex-col gap-0.5" aria-label={t("nav.tools")}>
          <div
            className="mb-1 px-2 text-[10px] font-medium uppercase tracking-wider"
            style={{ color: "var(--text-muted)" }}
          >
            {t("nav.tools")}
          </div>
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onSelectTab(item.id)}
                className="relative flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-xs transition-colors"
                style={{
                  background: active ? "var(--surface-hover)" : "transparent",
                  color: active ? "var(--text)" : "var(--text-muted)",
                  fontWeight: active ? 500 : 400,
                }}
              >
                {active && (
                  <span
                    className="absolute inset-y-1.5 left-0 w-[2px] rounded-full"
                    style={{ background: "var(--accent)" }}
                  />
                )}
                <Icon
                  className="h-3.5 w-3.5 shrink-0"
                  style={{ color: active ? "var(--accent)" : "var(--text-muted)" }}
                />
                <span className="truncate">{t(item.labelKey)}</span>
              </button>
            );
          })}
        </nav>

        {quickPaths.length > 0 && (
          <div className="flex flex-col gap-0.5">
            <div
              className="mb-1 px-2 text-[10px] font-medium uppercase tracking-wider"
              style={{ color: "var(--text-muted)" }}
            >
              {t("nav.quickLocations")}
            </div>
            {quickPaths.map((qp) => {
              const Icon = quickIcon(qp.kind);
              const label =
                qp.kind === "home"
                  ? t("quick.home")
                  : qp.kind === "downloads"
                    ? t("quick.downloads")
                    : qp.label;
              const isActive =
                currentPath.replace(/[\\/]+$/, "").toLowerCase() ===
                qp.path.replace(/[\\/]+$/, "").toLowerCase();
              return (
                <button
                  key={qp.path}
                  type="button"
                  onClick={() => onSelectPath(qp.path)}
                  title={qp.path}
                  className="flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-xs transition-colors"
                  style={{
                    background: isActive ? "var(--surface-hover)" : "transparent",
                    color: isActive ? "var(--text)" : "var(--text-muted)",
                  }}
                >
                  <Icon className="h-3.5 w-3.5 shrink-0" />
                  <span className="truncate font-mono text-[11px]">{label}</span>
                </button>
              );
            })}
          </div>
        )}
      </div>

      <div
        className="shrink-0 border-t px-2 py-2"
        style={{ borderColor: "var(--border)" }}
      >
        <button
          type="button"
          onClick={() => onSelectTab("settings")}
          className="relative flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-xs transition-colors"
          style={{
            background: settingsActive ? "var(--surface-hover)" : "transparent",
            color: settingsActive ? "var(--text)" : "var(--text-muted)",
            fontWeight: settingsActive ? 500 : 400,
          }}
        >
          {settingsActive && (
            <span
              className="absolute inset-y-1.5 left-0 w-[2px] rounded-full"
              style={{ background: "var(--accent)" }}
            />
          )}
          <Settings
            className="h-3.5 w-3.5 shrink-0"
            style={{ color: settingsActive ? "var(--accent)" : "var(--text-muted)" }}
          />
          <span className="truncate">{t("nav.settings")}</span>
        </button>
      </div>
    </aside>
  );
}
