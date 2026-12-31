import { useEffect, useId, useRef, useState } from "react";
import { Minus, Plus, RotateCcw, ZoomIn } from "lucide-react";
import {
  formatUiScalePercent,
  UI_SCALE_DEFAULT,
  UI_SCALE_MAX,
  UI_SCALE_MIN,
  UI_SCALE_PRESETS,
} from "../lib/uiScale";

interface UiScaleControlProps {
  scale: number;
  modKey?: "⌘" | "Ctrl";
  onSetScale: (next: number) => void;
  onZoomIn: () => void;
  onZoomOut: () => void;
  onReset: () => void;
}

export function UiScaleControl({
  scale,
  modKey = "Ctrl",
  onSetScale,
  onZoomIn,
  onZoomOut,
  onReset,
}: UiScaleControlProps) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const panelId = useId();
  const isCustom = scale !== UI_SCALE_DEFAULT;

  useEffect(() => {
    if (!open) return;
    const handlePointerDown = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("mousedown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [open]);

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-controls={panelId}
        aria-label="ปรับขนาดหน้าจอ"
        title={`ปรับขนาดหน้าจอและตัวอักษร (${modKey} + / - / 0)`}
        onClick={() => setOpen((v) => !v)}
        className={`inline-flex min-h-9 items-center gap-1.5 rounded-[var(--radius-control)] border px-2.5 py-1 text-xs font-medium transition-colors duration-[var(--motion-fast)] cursor-pointer ${
          isCustom || open
            ? "border-[var(--accent-primary)]/50 bg-[var(--accent-tint)] text-[var(--accent-primary)]"
            : "border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--ink-primary)]"
        }`}
      >
        <ZoomIn className="h-3.5 w-3.5 shrink-0" strokeWidth={1.6} />
        <span>ขนาดจอ</span>
        {isCustom && (
          <span className="font-mono tabular-nums">{formatUiScalePercent(scale)}</span>
        )}
      </button>

      {open && (
        <div
          id={panelId}
          role="dialog"
          aria-label="ปรับขนาดหน้าจอ"
          className="tw-floating-popover absolute right-0 top-[calc(100%+0.45rem)] z-40 w-[22rem] rounded-[var(--radius-panel)] border border-[var(--border-strong)] bg-[var(--surface-panel)] p-3.5"
        >
          <div className="flex items-center justify-between gap-2">
            <span className="text-xs font-semibold text-[var(--ink-primary)]">
              ปรับขนาดหน้าจอ
            </span>
            <span className="font-mono text-xs text-[var(--accent-primary)] tabular-nums">
              {isCustom ? formatUiScalePercent(scale) : "อัตโนมัติ"}
            </span>
          </div>

          <div className="mt-2.5 flex items-center gap-1.5">
            <button
              type="button"
              aria-label="ลดขนาดหน้าจอ"
              disabled={scale <= UI_SCALE_MIN}
              onClick={onZoomOut}
              className="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-primary)] transition-colors hover:border-[var(--border-strong)] hover:bg-[var(--surface-hover)] disabled:opacity-40 cursor-pointer disabled:cursor-not-allowed"
            >
              <Minus className="h-3.5 w-3.5" strokeWidth={1.75} />
            </button>

            <div className="flex-1 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] px-2.5 py-1.5 text-center font-mono text-xs text-[var(--ink-primary)] tabular-nums">
              {formatUiScalePercent(scale)}
            </div>

            <button
              type="button"
              aria-label="เพิ่มขนาดหน้าจอ"
              disabled={scale >= UI_SCALE_MAX}
              onClick={onZoomIn}
              className="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-primary)] transition-colors hover:border-[var(--border-strong)] hover:bg-[var(--surface-hover)] disabled:opacity-40 cursor-pointer disabled:cursor-not-allowed"
            >
              <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
            </button>

            <button
              type="button"
              aria-label="คืนค่าอัตโนมัติ"
              title={`คืนค่าอัตโนมัติ (${modKey} + 0)`}
              disabled={!isCustom}
              onClick={onReset}
              className="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-secondary)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink-primary)] disabled:opacity-35 cursor-pointer disabled:cursor-not-allowed"
            >
              <RotateCcw className="h-3.5 w-3.5" strokeWidth={1.6} />
            </button>
          </div>

          <div className="mt-2.5 grid grid-cols-4 gap-1.5">
            {UI_SCALE_PRESETS.map((preset) => {
              const active = Math.abs(scale - preset.value) < 0.005;
              return (
                <button
                  key={preset.value}
                  type="button"
                  onClick={() => onSetScale(preset.value)}
                  className={`whitespace-nowrap rounded-[var(--radius-tag)] border px-2 py-1 text-center text-xs transition-colors cursor-pointer ${
                    active
                      ? "border-[var(--accent-primary)]/70 bg-[var(--accent-tint)] font-semibold text-[var(--accent-primary)]"
                      : "border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--ink-primary)]"
                  }`}
                >
                  {preset.label}
                </button>
              );
            })}
          </div>

          <div className="mt-2.5 border-t border-[var(--border-subtle)] pt-2 text-xs text-[var(--ink-muted)]">
            ขยายอัตโนมัติตามหน้าต่าง · คีย์ลัด{" "}
            <kbd className="font-mono text-[var(--ink-secondary)]">{modKey} + / - / 0</kbd>
          </div>
        </div>
      )}
    </div>
  );
}
