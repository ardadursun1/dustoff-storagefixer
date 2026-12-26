export type SortDirection = "asc" | "desc";

export interface SortState<K extends string> {
  key: K;
  dir: SortDirection;
}

export function toggleSortState<K extends string>(
  current: SortState<K>,
  clickedKey: K,
  defaultDir: SortDirection = "desc",
): SortState<K> {
  if (current.key === clickedKey) {
    return {
      key: clickedKey,
      dir: current.dir === "desc" ? "asc" : "desc",
    };
  }
  return {
    key: clickedKey,
    dir: defaultDir,
  };
}

interface SortableHeaderProps<K extends string> {
  label: string;
  sortKey: K;
  currentSort: SortState<K>;
  onSort: (key: K) => void;
  align?: "left" | "right";
  className?: string;
}

export function SortableHeader<K extends string>({
  label,
  sortKey,
  currentSort,
  onSort,
  align = "left",
  className = "",
}: SortableHeaderProps<K>) {
  const isActive = currentSort.key === sortKey;
  const ariaSort = isActive
    ? currentSort.dir === "asc"
      ? "ascending"
      : "descending"
    : "none";

  return (
    <th
      aria-sort={ariaSort}
      className={`select-none font-medium ${className}`}
    >
      <button
        type="button"
        onClick={() => onSort(sortKey)}
        className={`inline-flex w-full cursor-pointer items-center gap-1 uppercase tracking-wider transition-colors hover:text-[var(--text)] ${
          align === "right" ? "justify-end text-right" : "justify-start text-left"
        }`}
        style={{
          color: isActive ? "var(--text)" : "var(--text-muted)",
        }}
      >
        <span>{label}</span>
        <span
          className="inline-block w-2.5 text-center font-mono text-[10px] leading-none"
          style={{
            color: isActive ? "var(--accent)" : "transparent",
          }}
          aria-hidden="true"
        >
          {isActive ? (currentSort.dir === "asc" ? "↑" : "↓") : "↓"}
        </span>
      </button>
    </th>
  );
}
