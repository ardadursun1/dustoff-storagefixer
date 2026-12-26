import { FileSearch, HardDrive, ShieldCheck, Trash2 } from "lucide-react";

import type { ActiveTab } from "../types";

interface SidebarProps {
  activeTab: ActiveTab;
  onSelectTab: (tab: ActiveTab) => void;
}

const NAV_ITEMS: { id: ActiveTab; label: string; desc: string; icon: typeof HardDrive }[] = [
  {
    id: "analyzer",
    label: "Disk Analizi",
    desc: "Klasör boyut dağılımı",
    icon: HardDrive,
  },
  {
    id: "quick-clean",
    label: "Hızlı Temizlik",
    desc: "Geliştirici artıkları",
    icon: Trash2,
  },
  {
    id: "large-files",
    label: "Büyük Dosyalar",
    desc: "Boyut eşiğine göre",
    icon: FileSearch,
  },
];

export function Sidebar({ activeTab, onSelectTab }: SidebarProps) {
  return (
    <aside
      className="flex w-56 shrink-0 flex-col justify-between border-r p-3"
      style={{
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      <div>
        <div className="mb-5 flex items-center gap-2.5 px-2 pt-1">
          <div
            className="flex h-7 w-7 items-center justify-center rounded-md text-xs font-bold tracking-tight"
            style={{
              background: "var(--accent)",
              color: "var(--accent-fg)",
            }}
          >
            D
          </div>
          <div className="leading-tight">
            <div className="text-sm font-semibold tracking-tight" style={{ color: "var(--text)" }}>
              Dustoff
            </div>
            <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
              v1.0.0
            </div>
          </div>
        </div>

        <nav className="flex flex-col gap-1" aria-label="Ana menü">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onSelectTab(item.id)}
                className="flex w-full cursor-pointer items-center gap-2.5 rounded-md border px-2.5 py-2 text-left transition-colors"
                style={{
                  background: active ? "var(--accent-soft)" : "transparent",
                  borderColor: active ? "var(--accent)" : "transparent",
                  color: active ? "var(--text)" : "var(--text-muted)",
                }}
              >
                <Icon
                  className="h-4 w-4 shrink-0"
                  style={{ color: active ? "var(--accent)" : "var(--text-muted)" }}
                />
                <div className="min-w-0">
                  <div className="truncate text-xs font-medium">{item.label}</div>
                  <div
                    className="truncate text-[11px]"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {item.desc}
                  </div>
                </div>
              </button>
            );
          })}
        </nav>
      </div>

      <div
        className="flex items-start gap-2 rounded-md border p-2.5 text-[11px] leading-snug"
        style={{
          background: "var(--bg)",
          borderColor: "var(--border)",
          color: "var(--text-muted)",
        }}
      >
        <ShieldCheck className="mt-0.5 h-3.5 w-3.5 shrink-0" style={{ color: "var(--success)" }} />
        <span>
          Varsayılan silme modu <strong>Çöp Kutusu</strong>. İşaretçi doğrulaması aktiftir.
        </span>
      </div>
    </aside>
  );
}
