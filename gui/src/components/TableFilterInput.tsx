import { Search, X } from "lucide-react";

import { useI18n } from "../i18n";

interface TableFilterInputProps {
  value: string;
  onChange: (value: string) => void;
  matchCount: number;
  totalCount: number;
  unit?: string;
}

export function TableFilterInput({
  value,
  onChange,
  matchCount,
  totalCount,
  unit,
}: TableFilterInputProps) {
  const { t } = useI18n();
  const displayUnit = unit ?? t("common.unitItem");

  return (
    <div className="flex items-center gap-2">
      <div
        className="flex h-7 w-52 items-center gap-1.5 rounded-md border px-2 text-xs"
        style={{
          background: "var(--bg)",
          borderColor: "var(--border)",
        }}
      >
        <Search className="h-3.5 w-3.5 shrink-0" style={{ color: "var(--text-muted)" }} />
        <input
          type="text"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={t("common.filterPlaceholder")}
          className="min-w-0 flex-1 bg-transparent text-xs outline-none placeholder:text-[var(--text-muted)]"
          style={{ color: "var(--text)" }}
        />
        {value && (
          <button
            type="button"
            onClick={() => onChange("")}
            aria-label={t("common.clearFilter")}
            className="cursor-pointer rounded p-0.5 hover:bg-[var(--surface-hover)]"
            style={{ color: "var(--text-muted)" }}
          >
            <X className="h-3 w-3" />
          </button>
        )}
      </div>

      {value.trim() !== "" && (
        <span
          className="tabular shrink-0 font-mono text-[11px]"
          style={{ color: "var(--text-muted)" }}
        >
          {matchCount} / {totalCount} {displayUnit}
        </span>
      )}
    </div>
  );
}
