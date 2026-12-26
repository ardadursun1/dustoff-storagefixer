import { useState } from "react";
import { File, Folder } from "lucide-react";

import { useI18n } from "../i18n";
import { formatBytes, type DirEntrySummary } from "../types";

export const MATTE_SLICE_COLORS = [
  "#3b82f6", // matte slate-blue
  "#2a9d8f", // matte teal
  "#7c83bc", // muted indigo-slate
  "#b08968", // muted warm sand
  "#64748b", // cool slate
  "#474c59", // neutral 'Other'
];

interface DonutSlice {
  key: string;
  name: string;
  path: string | null;
  isDir: boolean;
  sizeBytes: number;
  percentage: number;
  color: string;
}

interface StorageDonutChartProps {
  entries: DirEntrySummary[];
  totalSizeBytes: number;
  onNavigate: (path: string) => void;
}

export function StorageDonutChart({
  entries,
  totalSizeBytes,
  onNavigate,
}: StorageDonutChartProps) {
  const { t } = useI18n();
  const [hoveredKey, setHoveredKey] = useState<string | null>(null);

  const topFive = entries.slice(0, 5);
  const topFiveSum = topFive.reduce((acc, entry) => acc + entry.size_bytes, 0);
  const otherBytes = Math.max(0, totalSizeBytes - topFiveSum);

  const slices: DonutSlice[] = topFive.map((entry, idx) => ({
    key: entry.path,
    name: entry.name,
    path: entry.path,
    isDir: entry.is_dir,
    sizeBytes: entry.size_bytes,
    percentage:
      totalSizeBytes > 0 ? (entry.size_bytes / totalSizeBytes) * 100 : 0,
    color: MATTE_SLICE_COLORS[idx % MATTE_SLICE_COLORS.length],
  }));

  if (otherBytes > 0 && totalSizeBytes > 0) {
    slices.push({
      key: "__other__",
      name: t("common.other"),
      path: null,
      isDir: false,
      sizeBytes: otherBytes,
      percentage: (otherBytes / totalSizeBytes) * 100,
      color: MATTE_SLICE_COLORS[5],
    });
  }

  const size = 116;
  const center = size / 2;
  const radius = 44;
  const circumference = 2 * Math.PI * radius;
  const nonZeroSlices = slices.filter((s) => s.sizeBytes > 0);
  const gapPx = nonZeroSlices.length > 1 ? 1.5 : 0;

  let cumulativeFraction = 0;
  const renderedArcs = nonZeroSlices.map((slice) => {
    const fraction = totalSizeBytes > 0 ? slice.sizeBytes / totalSizeBytes : 0;
    const rawLength = fraction * circumference;
    const visibleLength = Math.max(0.5, rawLength - gapPx);
    const dashOffset = -cumulativeFraction * circumference;
    cumulativeFraction += fraction;
    return {
      slice,
      dashArray: `${visibleLength} ${Math.max(0, circumference - visibleLength)}`,
      dashOffset,
    };
  });

  const activeSlice =
    hoveredKey !== null
      ? slices.find((s) => s.key === hoveredKey) ?? null
      : null;

  return (
    <div className="flex flex-wrap items-center gap-5">
      {/* Pure SVG Donut */}
      <div className="relative flex h-[116px] w-[116px] shrink-0 items-center justify-center">
        <svg
          width={size}
          height={size}
          viewBox={`0 0 ${size} ${size}`}
          className="-rotate-90 overflow-visible"
          role="img"
          aria-label={t("analyzer.colDistribution")}
        >
          <circle
            cx={center}
            cy={center}
            r={radius}
            fill="none"
            stroke="var(--bar-track)"
            strokeWidth={13}
          />
          {renderedArcs.map(({ slice, dashArray, dashOffset }) => {
            const isHovered = hoveredKey === slice.key;
            const clickable = slice.isDir && slice.path !== null;
            return (
              <circle
                key={slice.key}
                cx={center}
                cy={center}
                r={radius}
                fill="none"
                stroke={slice.color}
                strokeWidth={isHovered ? 15.5 : 13}
                strokeDasharray={dashArray}
                strokeDashoffset={dashOffset}
                strokeLinecap="butt"
                style={{
                  pointerEvents: "visibleStroke",
                  cursor: clickable ? "pointer" : "default",
                  opacity:
                    hoveredKey === null || isHovered ? 1 : 0.45,
                  transition:
                    "stroke-width 150ms ease, opacity 150ms ease",
                }}
                onMouseEnter={() => setHoveredKey(slice.key)}
                onMouseLeave={() => setHoveredKey(null)}
                onClick={() => {
                  if (clickable && slice.path) {
                    onNavigate(slice.path);
                  }
                }}
              >
                <title>
                  {`${slice.name} — ${formatBytes(slice.sizeBytes)} (${slice.percentage.toFixed(1)}%)`}
                </title>
              </circle>
            );
          })}
        </svg>

        {/* Center Readout */}
        <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center px-3 text-center">
          {activeSlice ? (
            <>
              <span
                className="max-w-[72px] truncate text-[10px] font-medium leading-tight"
                style={{ color: "var(--text)" }}
              >
                {activeSlice.name}
              </span>
              <span
                className="tabular mt-0.5 font-mono text-[11px] font-semibold leading-tight"
                style={{ color: "var(--text)" }}
              >
                {formatBytes(activeSlice.sizeBytes)}
              </span>
              <span
                className="tabular font-mono text-[10px] leading-tight"
                style={{ color: "var(--text-muted)" }}
              >
                {activeSlice.percentage.toFixed(1)}%
              </span>
            </>
          ) : (
            <>
              <span
                className="tabular font-mono text-[11px] font-semibold leading-tight"
                style={{ color: "var(--text)" }}
              >
                {formatBytes(totalSizeBytes)}
              </span>
              <span
                className="mt-0.5 text-[10px] leading-tight"
                style={{ color: "var(--text-muted)" }}
              >
                {t("analyzer.itemCount", { count: entries.length })}
              </span>
            </>
          )}
        </div>
      </div>

      {/* Right-side Top 5 + Other interactive legend */}
      <div className="grid min-w-[240px] flex-1 grid-cols-1 gap-1 sm:grid-cols-2">
        {slices.map((slice) => {
          const isHovered = hoveredKey === slice.key;
          const clickable = slice.isDir && slice.path !== null;
          return (
            <div
              key={slice.key}
              onMouseEnter={() => setHoveredKey(slice.key)}
              onMouseLeave={() => setHoveredKey(null)}
              onClick={() => {
                if (clickable && slice.path) {
                  onNavigate(slice.path);
                }
              }}
              title={
                clickable
                  ? `${slice.name} — ${t("analyzer.drillDownHint")}`
                  : slice.name
              }
              className={`flex items-center justify-between gap-2 rounded px-2 py-1 text-[11px] transition-colors ${
                clickable ? "cursor-pointer" : ""
              }`}
              style={{
                background: isHovered ? "var(--surface-hover)" : "transparent",
              }}
            >
              <div className="flex min-w-0 items-center gap-1.5">
                <span
                  className="h-2.5 w-2.5 shrink-0 rounded-[2px]"
                  style={{ background: slice.color }}
                />
                {slice.path !== null &&
                  (slice.isDir ? (
                    <Folder
                      className="h-3 w-3 shrink-0"
                      style={{ color: "var(--text-muted)" }}
                    />
                  ) : (
                    <File
                      className="h-3 w-3 shrink-0"
                      style={{ color: "var(--text-muted)" }}
                    />
                  ))}
                <span
                  className={`truncate ${clickable ? "font-medium hover:underline" : ""}`}
                  style={{
                    color:
                      slice.path === null
                        ? "var(--text-muted)"
                        : "var(--text)",
                  }}
                >
                  {slice.name}
                </span>
              </div>

              <div className="tabular flex shrink-0 items-center gap-2 font-mono text-[10px]">
                <span style={{ color: "var(--text)" }}>
                  {formatBytes(slice.sizeBytes)}
                </span>
                <span
                  className="w-10 text-right"
                  style={{ color: "var(--text-muted)" }}
                >
                  {slice.percentage.toFixed(1)}%
                </span>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
