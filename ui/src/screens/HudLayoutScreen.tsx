import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { AlignCenterHorizontal, Maximize2, Minimize2, Minus, Plus, RotateCcw } from "lucide-react";
import { Banner, Button, Panel, Select, Slider } from "../design/primitives";
import { renderHudLayoutScene } from "../lib/fontCanvas";
import {
  CHOICE_SCALE_MAX,
  CHOICE_SCALE_MIN,
  clampChoiceScale,
  clampOffset,
  clampSubWidth,
  computeHudGeometry,
  deltaPixelsToOffset,
  formatOffsetBadge,
  HudElementKey,
  HudViewMode,
  isHudElementDirty,
  OFFSET_STEP,
  REF_H,
  REF_W,
  snapToZero,
  SUB_WIDTH_MAX,
  SUB_WIDTH_MIN,
} from "../lib/hudMath";
import type { FontAtlas, FontsMeta, InstallOptions } from "../lib/types";

interface Props {
  options: InstallOptions;
  fontsMeta: FontsMeta | null;
  fontAtlas: FontAtlas | null;
  embedded?: boolean;
  onUpdateOptions: (patch: Partial<InstallOptions>) => void;
}

interface DragState {
  target: HudElementKey;
  startClientX: number;
  startClientY: number;
  origX: number;
  origY: number;
}

const LAYERS: { key: HudElementKey; label: string; description: string }[] = [
  {
    key: "sub",
    label: "ซับระหว่างเล่น",
    description: "ซับที่ขึ้นขณะเดินสำรวจหรือต่อสู้ นอกฉากสนทนา",
  },
  {
    key: "dialog",
    label: "ซับฉากสนทนา",
    description: "ซับบทพูดของตัวละครระหว่างฉากสนทนา",
  },
  {
    key: "choices",
    label: "กล่องตัวเลือกบทสนทนา",
    description: "รายการคำตอบให้เลือกในฉากสนทนา",
  },
];

const VIEW_MODES: { id: HudViewMode; label: string }[] = [
  { id: "all", label: "ทั้งหมด" },
  { id: "gameplay", label: "ฉากเดินเล่น" },
  { id: "dialog", label: "ฉากสนทนา" },
];

function isElementVisible(key: HudElementKey, mode: HudViewMode): boolean {
  if (mode === "all") return true;
  if (mode === "gameplay") return key === "sub";
  return key === "dialog" || key === "choices";
}

interface AxisStepperSliderProps {
  label: string;
  value: number;
  onChange: (next: number) => void;
}

function AxisStepperSlider({ label, value, onChange }: AxisStepperSliderProps) {
  const min = Math.min(-50, Math.floor(value));
  const max = Math.max(50, Math.ceil(value));
  return (
    <div className="space-y-1.5">
      <div className="flex items-center justify-between gap-2">
        <span className="text-helper text-[var(--ink-secondary)]">{label}</span>
        <div className="flex items-center gap-1">
          <button
            type="button"
            aria-label={`ลด${label}`}
            onClick={() => onChange(clampOffset(value - OFFSET_STEP))}
            className="inline-flex h-6 w-6 items-center justify-center rounded-[var(--radius-tag)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-secondary)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink-primary)] cursor-pointer"
          >
            <Minus className="h-3.5 w-3.5" strokeWidth={1.5} />
          </button>
          <span className="min-w-[54px] text-center font-mono text-xs text-[var(--ink-primary)] tabular-nums">
            {value > 0 ? `+${value.toFixed(1)}%` : `${value.toFixed(1)}%`}
          </span>
          <button
            type="button"
            aria-label={`เพิ่ม${label}`}
            onClick={() => onChange(clampOffset(value + OFFSET_STEP))}
            className="inline-flex h-6 w-6 items-center justify-center rounded-[var(--radius-tag)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-secondary)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink-primary)] cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" strokeWidth={1.5} />
          </button>
        </div>
      </div>
      <input
        type="range"
        aria-label={label}
        className="tw-range w-full"
        min={min}
        max={max}
        step={OFFSET_STEP}
        value={value}
        onChange={(e) => onChange(clampOffset(Number(e.target.value)))}
      />
    </div>
  );
}

export function HudLayoutScreen({
  options,
  fontsMeta,
  fontAtlas,
  embedded = false,
  onUpdateOptions,
}: Props) {
  const workspaceRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const bgImgRef = useRef<HTMLImageElement | null>(null);
  const [selected, setSelected] = useState<HudElementKey>("dialog");
  const [hovered, setHovered] = useState<HudElementKey | null>(null);
  const [dragging, setDragging] = useState<DragState | null>(null);
  const [viewMode, setViewMode] = useState<HudViewMode>("all");
  const [snappedCenterX, setSnappedCenterX] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [selectionPulse, setSelectionPulse] = useState(0);
  const [displayOverrides, setDisplayOverrides] = useState<Partial<InstallOptions> | null>(null);
  const pulseRafRef = useRef<number | null>(null);
  const lerpRafRef = useRef<number | null>(null);

  const previewOptions = useMemo(
    () => (displayOverrides ? { ...options, ...displayOverrides } : options),
    [options, displayOverrides],
  );

  const prefersReducedMotion = () =>
    typeof window !== "undefined" &&
    window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;

  const triggerSelectionPulse = useCallback(() => {
    if (prefersReducedMotion()) return;
    if (pulseRafRef.current !== null) cancelAnimationFrame(pulseRafRef.current);
    const start = performance.now();
    const duration = 280;
    const tick = (now: number) => {
      const t = Math.min(1, (now - start) / duration);
      setSelectionPulse(1 - t);
      if (t < 1) {
        pulseRafRef.current = requestAnimationFrame(tick);
      } else {
        pulseRafRef.current = null;
      }
    };
    setSelectionPulse(1);
    pulseRafRef.current = requestAnimationFrame(tick);
  }, []);

  const animatePreviewReset = useCallback((patch: Partial<InstallOptions>) => {
    if (prefersReducedMotion()) return;
    if (lerpRafRef.current !== null) cancelAnimationFrame(lerpRafRef.current);
    const keys = Object.keys(patch) as (keyof InstallOptions)[];
    const fromVals: Record<string, number> = {};
    const toVals: Record<string, number> = {};
    for (const k of keys) {
      const cur = options[k];
      const target = patch[k];
      if (typeof cur === "number" && typeof target === "number" && cur !== target) {
        fromVals[k] = cur;
        toVals[k] = target;
      }
    }
    const animKeys = Object.keys(toVals);
    if (animKeys.length === 0) return;

    const start = performance.now();
    const duration = 160;
    const tick = (now: number) => {
      const raw = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - raw, 3);
      if (raw >= 1) {
        setDisplayOverrides(null);
        lerpRafRef.current = null;
        return;
      }
      const frame: Record<string, number> = {};
      for (const k of animKeys) {
        frame[k] = fromVals[k] + (toVals[k] - fromVals[k]) * eased;
      }
      setDisplayOverrides(frame as Partial<InstallOptions>);
      lerpRafRef.current = requestAnimationFrame(tick);
    };
    lerpRafRef.current = requestAnimationFrame(tick);
  }, [options]);

  useEffect(() => {
    return () => {
      if (pulseRafRef.current !== null) cancelAnimationFrame(pulseRafRef.current);
      if (lerpRafRef.current !== null) cancelAnimationFrame(lerpRafRef.current);
    };
  }, []);

  const bgUrl = useMemo(() => {
    if (!fontsMeta || options.layout_bg === "gradient") return null;
    return fontsMeta.backgroundDataUrls[options.layout_bg] ?? null;
  }, [fontsMeta, options.layout_bg]);

  useEffect(() => {
    if (!bgUrl) {
      bgImgRef.current = null;
      return;
    }
    const img = new Image();
    img.onload = () => {
      bgImgRef.current = img;
      if (canvasRef.current) {
        renderHudLayoutScene(canvasRef.current, previewOptions, fontAtlas, img, selected, hovered, {
          viewMode,
          snappedCenterX,
          draggingKey: dragging?.target ?? null,
          selectionPulse,
        });
      }
    };
    img.src = bgUrl;
  }, [bgUrl]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const sceneOpts = {
      viewMode,
      snappedCenterX,
      draggingKey: dragging?.target ?? null,
      selectionPulse,
    };
    let raf = requestAnimationFrame(() => {
      renderHudLayoutScene(
        canvas,
        previewOptions,
        fontAtlas,
        bgImgRef.current,
        selected,
        hovered,
        sceneOpts,
      );
    });
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() =>
        renderHudLayoutScene(
          canvas,
          previewOptions,
          fontAtlas,
          bgImgRef.current,
          selected,
          hovered,
          sceneOpts,
        ),
      );
    });
    observer.observe(canvas);
    return () => {
      cancelAnimationFrame(raf);
      observer.disconnect();
    };
  }, [previewOptions, fontAtlas, selected, hovered, fullscreen, viewMode, snappedCenterX, dragging, selectionPulse]);

  const toRefPoint = useCallback((clientX: number, clientY: number) => {
    const canvas = canvasRef.current;
    if (!canvas) return { x: 0, y: 0 };
    const rect = canvas.getBoundingClientRect();
    const x = ((clientX - rect.left) / Math.max(1, rect.width)) * REF_W;
    const y = ((clientY - rect.top) / Math.max(1, rect.height)) * REF_H;
    return { x, y };
  }, []);

  const hitTest = useCallback(
    (refX: number, refY: number): HudElementKey | null => {
      const geo = computeHudGeometry(options);
      const order: HudElementKey[] = ["choices", "dialog", "sub"];
      const padX = 14;
      const padY = 10;
      for (const key of order) {
        if (!isElementVisible(key, viewMode)) continue;
        const b = geo[key];
        if (
          refX >= b.x - padX &&
          refX <= b.x + b.w + padX &&
          refY >= b.y - padY &&
          refY <= b.y + b.h + padY
        ) {
          return key;
        }
      }
      return null;
    },
    [options, viewMode],
  );

  const anyDirty =
    isHudElementDirty("sub", options) ||
    isHudElementDirty("dialog", options) ||
    isHudElementDirty("choices", options);

  const selectedDirty = isHudElementDirty(selected, options);

  const resetAll = useCallback(() => {
    if (!anyDirty) return;
    const patch: Partial<InstallOptions> = {
      sub_x: 0,
      sub_y: 0,
      sub_width: 100,
      dialog_x: 0,
      dialog_y: 0,
      choice_x: 0,
      choice_y: 0,
      choice_scale: 100,
    };
    animatePreviewReset(patch);
    onUpdateOptions(patch);
  }, [animatePreviewReset, anyDirty, onUpdateOptions]);

  const resetSelected = useCallback(() => {
    const patch: Partial<InstallOptions> =
      selected === "sub"
        ? { sub_x: 0, sub_y: 0, sub_width: 100 }
        : selected === "dialog"
        ? { dialog_x: 0, dialog_y: 0 }
        : { choice_x: 0, choice_y: 0, choice_scale: 100 };
    animatePreviewReset(patch);
    onUpdateOptions(patch);
  }, [animatePreviewReset, onUpdateOptions, selected]);

  const centerSelectedX = useCallback(() => {
    const patch: Partial<InstallOptions> =
      selected === "sub"
        ? { sub_x: 0 }
        : selected === "dialog"
        ? { dialog_x: 0 }
        : { choice_x: 0 };
    animatePreviewReset(patch);
    onUpdateOptions(patch);
  }, [animatePreviewReset, onUpdateOptions, selected]);

  const setElementOffset = useCallback(
    (key: HudElementKey, patch: { x?: number; y?: number }) => {
      if (key === "sub") {
        onUpdateOptions({
          ...(patch.x !== undefined ? { sub_x: patch.x } : {}),
          ...(patch.y !== undefined ? { sub_y: patch.y } : {}),
        });
      } else if (key === "dialog") {
        onUpdateOptions({
          ...(patch.x !== undefined ? { dialog_x: patch.x } : {}),
          ...(patch.y !== undefined ? { dialog_y: patch.y } : {}),
        });
      } else {
        onUpdateOptions({
          ...(patch.x !== undefined ? { choice_x: patch.x } : {}),
          ...(patch.y !== undefined ? { choice_y: patch.y } : {}),
        });
      }
    },
    [onUpdateOptions],
  );

  const handleViewModeChange = (nextMode: HudViewMode) => {
    setViewMode(nextMode);
    if (!isElementVisible(selected, nextMode)) {
      setSelected(nextMode === "gameplay" ? "sub" : "dialog");
      triggerSelectionPulse();
    }
  };

  const handleSelectLayer = (key: HudElementKey) => {
    setSelected(key);
    triggerSelectionPulse();
    if (!isElementVisible(key, viewMode)) {
      setViewMode("all");
    }
  };

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLSelectElement ||
        e.target instanceof HTMLTextAreaElement
      ) {
        return;
      }
      if (e.key === "Escape" && fullscreen) {
        setFullscreen(false);
        return;
      }
      const activeEl = document.activeElement;
      const inWorkspace = Boolean(
        workspaceRef.current && activeEl && workspaceRef.current.contains(activeEl),
      );
      if (!inWorkspace && !fullscreen) return;

      if (e.key === "F5") {
        e.preventDefault();
        resetAll();
      } else if (e.key === "Tab" && !e.ctrlKey && !e.altKey) {
        if (activeEl !== canvasRef.current) return;
        e.preventDefault();
        const visibleCycle = (["sub", "dialog", "choices"] as HudElementKey[]).filter((k) =>
          isElementVisible(k, viewMode),
        );
        if (visibleCycle.length > 0) {
          const idx = visibleCycle.indexOf(selected);
          setSelected(visibleCycle[(idx + 1) % visibleCycle.length]);
          triggerSelectionPulse();
        }
      } else if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.key)) {
        e.preventDefault();
        const step = e.shiftKey ? 2 : OFFSET_STEP;
        const dx = e.key === "ArrowRight" ? step : e.key === "ArrowLeft" ? -step : 0;
        const dy = e.key === "ArrowDown" ? step : e.key === "ArrowUp" ? -step : 0;
        const curX =
          selected === "sub" ? options.sub_x : selected === "dialog" ? options.dialog_x : options.choice_x;
        const curY =
          selected === "sub" ? options.sub_y : selected === "dialog" ? options.dialog_y : options.choice_y;
        setElementOffset(selected, {
          x: clampOffset(curX + dx),
          y: clampOffset(curY + dy),
        });
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [fullscreen, options, resetAll, selected, setElementOffset, triggerSelectionPulse, viewMode]);

  const handlePointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    e.currentTarget.focus({ preventScroll: true });
    const pt = toRefPoint(e.clientX, e.clientY);
    const hit = hitTest(pt.x, pt.y);
    if (!hit) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    if (hit !== selected) {
      setSelected(hit);
      triggerSelectionPulse();
    }
    const [origX, origY] =
      hit === "sub"
        ? [options.sub_x, options.sub_y]
        : hit === "dialog"
        ? [options.dialog_x, options.dialog_y]
        : [options.choice_x, options.choice_y];
    setDragging({
      target: hit,
      startClientX: e.clientX,
      startClientY: e.clientY,
      origX,
      origY,
    });
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    if (dragging) {
      const rect = canvas.getBoundingClientRect();
      let dxRef = ((e.clientX - dragging.startClientX) / Math.max(1, rect.width)) * REF_W;
      let dyRef = ((e.clientY - dragging.startClientY) / Math.max(1, rect.height)) * REF_H;

      if (e.shiftKey) {
        if (Math.abs(dxRef) >= Math.abs(dyRef)) {
          dyRef = 0;
        } else {
          dxRef = 0;
        }
      }

      const { dxPct, dyPct } = deltaPixelsToOffset(dxRef, dyRef);
      const rawX = e.shiftKey && dxRef === 0 ? dragging.origX : clampOffset(dragging.origX + dxPct);
      const rawY = e.shiftKey && dyRef === 0 ? dragging.origY : clampOffset(dragging.origY + dyPct);

      let nextX = rawX;
      let snapped = false;
      if (!e.altKey && dragging.target !== "choices") {
        const res = snapToZero(rawX, 1.5);
        nextX = res.value;
        snapped = res.snapped;
      }

      setSnappedCenterX(snapped);
      setElementOffset(dragging.target, { x: nextX, y: rawY });
      return;
    }
    const pt = toRefPoint(e.clientX, e.clientY);
    setHovered(hitTest(pt.x, pt.y));
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (dragging) {
      e.currentTarget.releasePointerCapture(e.pointerId);
      setDragging(null);
      setSnappedCenterX(false);
    }
  };

  const activeOffset =
    selected === "sub"
      ? { x: options.sub_x, y: options.sub_y }
      : selected === "dialog"
      ? { x: options.dialog_x, y: options.dialog_y }
      : { x: options.choice_x, y: options.choice_y };

  const activeMeta = LAYERS.find((l) => l.key === selected)!;

  const content = (
    <div
      ref={workspaceRef}
      className={
        fullscreen
          ? "fixed inset-0 z-50 flex flex-col justify-center gap-3 overflow-y-auto bg-[var(--surface-canvas)] p-4 sm:p-5"
          : "tw-container-studio space-y-4"
      }
    >
      {!options.subtitle_style && (
        <Banner
          tone="warn"
          title='โหมด "ปรับสี ขนาด และตำแหน่งซับ" ถูกปิดอยู่'
          action={
            <Button
              size="sm"
              variant="primary"
              onClick={() => onUpdateOptions({ subtitle_style: true })}
            >
              เปิดใช้งานตอนนี้
            </Button>
          }
        >
          สามารถจัดตำแหน่งล่วงหน้าได้ แต่ต้องเปิดสวิตช์นี้จึงจะแสดงผลในเกม
        </Banner>
      )}

      <div className="flex flex-col gap-4 min-[900px]:flex-row min-[900px]:items-start">
        {/* Left: Full-Width 16:9 Studio Canvas */}
        <Panel className="min-w-0 flex-1">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <div
                role="group"
                aria-label="มุมมองฉากตัวอย่าง"
                className="inline-flex rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-0.5 text-xs"
              >
                {VIEW_MODES.map((m) => (
                  <button
                    key={m.id}
                    type="button"
                    onClick={() => handleViewModeChange(m.id)}
                    className={`rounded-[var(--radius-tag)] px-2.5 py-1 transition-colors cursor-pointer ${
                      viewMode === m.id
                        ? "bg-[var(--surface-elevated)] font-medium text-[var(--accent-primary)] [box-shadow:var(--highlight-top)]"
                        : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                    }`}
                  >
                    {m.label}
                  </button>
                ))}
              </div>

              {fullscreen && (
                <div
                  role="group"
                  aria-label="เลือกองค์ประกอบ"
                  className="inline-flex rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-0.5 text-xs"
                >
                  {LAYERS.map((layer) => (
                    <button
                      key={layer.key}
                      type="button"
                      onClick={() => handleSelectLayer(layer.key)}
                      className={`rounded-[var(--radius-tag)] px-2.5 py-1 transition-colors cursor-pointer ${
                        selected === layer.key
                          ? "bg-[var(--surface-elevated)] font-medium text-[var(--ink-primary)]"
                          : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                      }`}
                    >
                      {layer.label}
                    </button>
                  ))}
                </div>
              )}
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <div className="w-32">
                <Select
                  aria-label="เลือกฉากพื้นหลัง"
                  value={options.layout_bg}
                  onChange={(e) => onUpdateOptions({ layout_bg: e.target.value })}
                >
                  <option value="photo1">ฉากเกม 1</option>
                  <option value="photo2">ฉากเกม 2</option>
                  <option value="gradient">พื้นมืดเรียบ</option>
                </Select>
              </div>

              <Button size="sm" variant="secondary" disabled={!anyDirty} onClick={resetAll}>
                <RotateCcw className="h-4 w-4" strokeWidth={1.5} />
                รีเซ็ตทั้งหมด
              </Button>

              <Button
                size="sm"
                variant="secondary"
                onClick={() => setFullscreen((f) => !f)}
                aria-label={fullscreen ? "ย่อหน้าต่าง" : "ขยายเต็มจอ"}
                title={fullscreen ? "ย่อหน้าต่าง (Esc)" : "ขยายเต็มจอ"}
              >
                {fullscreen ? (
                  <Minimize2 className="h-4 w-4" strokeWidth={1.5} />
                ) : (
                  <Maximize2 className="h-4 w-4" strokeWidth={1.5} />
                )}
              </Button>
            </div>
          </div>

          <div
            className="mx-auto w-full overflow-hidden rounded-[var(--radius-control)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]"
            style={{
              maxWidth: fullscreen
                ? "max(24rem, calc((100dvh - 11.5rem) * 16 / 9))"
                : embedded
                ? "max(24rem, calc((100dvh - 28rem) * 16 / 9))"
                : "max(24rem, calc((100dvh - 17.5rem) * 16 / 9))",
            }}
          >
            <canvas
              ref={canvasRef}
              tabIndex={0}
              aria-label="พื้นที่ลากจัดตำแหน่ง HUD"
              onPointerDown={handlePointerDown}
              onPointerMove={handlePointerMove}
              onPointerUp={handlePointerUp}
              onPointerLeave={() => {
                if (!dragging) setHovered(null);
              }}
              style={{ cursor: dragging ? "grabbing" : hovered ? "grab" : "default" }}
              className="block w-full aspect-video touch-none select-none focus-visible:outline-2 focus-visible:outline-[var(--accent-primary)] focus-visible:outline-offset-[-2px]"
            />
          </div>

          <div className="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1.5 text-xs text-[var(--ink-muted)]">
            <span>ลากวาง</span>
            <span className="inline-flex items-center gap-1.5">
              <kbd className="rounded-[var(--radius-tag)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-1.5 py-0.5 font-mono text-xs text-[var(--ink-secondary)]">
                Shift
              </kbd>
              ล็อกแกน
            </span>
            <span className="inline-flex items-center gap-1.5">
              <kbd className="rounded-[var(--radius-tag)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-1.5 py-0.5 font-mono text-xs text-[var(--ink-secondary)]">
                ←↑↓→
              </kbd>
              ขยับ 0.5%
            </span>
            <span className="inline-flex items-center gap-1.5">
              <kbd className="rounded-[var(--radius-tag)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-1.5 py-0.5 font-mono text-xs text-[var(--ink-secondary)]">
                Tab
              </kbd>
              สลับชิ้น (ในภาพ)
            </span>
            <span className="inline-flex items-center gap-1.5">
              <kbd className="rounded-[var(--radius-tag)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-1.5 py-0.5 font-mono text-xs text-[var(--ink-secondary)]">
                F5
              </kbd>
              รีเซ็ต
            </span>
          </div>
        </Panel>

        {/* Right: Fluid rem-Width Layer Inspector (hidden in fullscreen) */}
        {!fullscreen && (
          <Panel
            title="องค์ประกอบ HUD"
            subtitle="เลือกชั้นที่ต้องการปรับละเอียด"
            className="w-full shrink-0 min-[900px]:w-[21rem] xl:w-[24rem]"
          >
            <div className="space-y-3">
              {/* 3-Row Vertical Layer List */}
              <div role="listbox" aria-label="รายการองค์ประกอบ HUD" className="space-y-1.5">
                {LAYERS.map((layer) => {
                  const active = selected === layer.key;
                  const dirty = isHudElementDirty(layer.key, options);
                  const lx =
                    layer.key === "sub"
                      ? options.sub_x
                      : layer.key === "dialog"
                      ? options.dialog_x
                      : options.choice_x;
                  const ly =
                    layer.key === "sub"
                      ? options.sub_y
                      : layer.key === "dialog"
                      ? options.dialog_y
                      : options.choice_y;

                  return (
                    <button
                      key={layer.key}
                      type="button"
                      role="option"
                      aria-selected={active}
                      onClick={() => handleSelectLayer(layer.key)}
                      className={`flex w-full items-center justify-between gap-2 rounded-[var(--radius-control)] border px-3 py-2 text-left transition-colors duration-[var(--motion-fast)] cursor-pointer ${
                        active
                          ? "border-[var(--accent-primary)]/70 bg-[var(--accent-tint)] [box-shadow:var(--highlight-top)]"
                          : "border-[var(--border-subtle)] bg-[var(--surface-elevated)] hover:border-[var(--border-strong)] hover:bg-[var(--surface-hover)]"
                      }`}
                    >
                      <span className="flex items-center gap-2 min-w-0">
                        <span
                          aria-hidden="true"
                          className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                            dirty ? "bg-[var(--accent-primary)]" : "bg-transparent"
                          }`}
                        />
                        <span
                          className={`truncate text-helper ${
                            active
                              ? "font-medium text-[var(--ink-primary)]"
                              : "text-[var(--ink-secondary)]"
                          }`}
                        >
                          {layer.label}
                        </span>
                      </span>
                      <span className="shrink-0 font-mono text-xs text-[var(--ink-muted)] tabular-nums">
                        {formatOffsetBadge(lx, ly)}
                      </span>
                    </button>
                  );
                })}
              </div>

              {/* Selected Layer Controls */}
              <div className="border-t border-[var(--border-subtle)] pt-3 space-y-2.5">
                <div>
                  <div className="text-sm font-medium text-[var(--ink-primary)]">
                    {activeMeta.label}
                  </div>
                  <div className="mt-0.5 text-xs text-[var(--ink-secondary)]">
                    {activeMeta.description}
                  </div>
                </div>

                <AxisStepperSlider
                  label="แนวนอน (X)"
                  value={activeOffset.x}
                  onChange={(val) => setElementOffset(selected, { x: val })}
                />

                <AxisStepperSlider
                  label="แนวตั้ง (Y)"
                  value={activeOffset.y}
                  onChange={(val) => setElementOffset(selected, { y: val })}
                />

                {selected === "sub" && (
                  <Slider
                    label="ความกว้างกล่องซับ"
                    min={SUB_WIDTH_MIN}
                    max={SUB_WIDTH_MAX}
                    step={5}
                    unit="%"
                    value={options.sub_width}
                    onChange={(v) => onUpdateOptions({ sub_width: clampSubWidth(v) })}
                  />
                )}

                {selected === "choices" && (
                  <Slider
                    label="ขนาดกล่องตัวเลือก"
                    min={CHOICE_SCALE_MIN}
                    max={CHOICE_SCALE_MAX}
                    step={5}
                    unit="%"
                    value={options.choice_scale}
                    onChange={(v) => onUpdateOptions({ choice_scale: clampChoiceScale(v) })}
                  />
                )}

                <div className="grid grid-cols-2 gap-2 border-t border-[var(--border-subtle)] pt-3">
                  <Button
                    size="sm"
                    variant="secondary"
                    disabled={activeOffset.x === 0}
                    onClick={centerSelectedX}
                  >
                    <AlignCenterHorizontal className="h-4 w-4" strokeWidth={1.5} />
                    จัดกลาง X = 0%
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={!selectedDirty}
                    onClick={resetSelected}
                  >
                    <RotateCcw className="h-4 w-4" strokeWidth={1.5} />
                    รีเซ็ตชิ้นนี้
                  </Button>
                </div>
              </div>
            </div>
          </Panel>
        )}
      </div>
    </div>
  );

  return fullscreen && typeof document !== "undefined"
    ? createPortal(content, document.body)
    : content;
}
