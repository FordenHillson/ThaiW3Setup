import { useEffect, useMemo, useRef, useState } from "react";
import { MonitorPlay, RotateCcw } from "lucide-react";
import {
  Banner,
  Button,
  Collapsible,
  ColorPicker,
  Panel,
  Select,
  Slider,
  Switch,
} from "../design/primitives";
import { renderSubtitlePreview } from "../lib/fontCanvas";
import type { FontAtlas, FontsMeta, InstallOptions } from "../lib/types";

interface Props {
  options: InstallOptions;
  fontsMeta: FontsMeta | null;
  fontAtlas: FontAtlas | null;
  busy?: boolean;
  onUpdateOptions: (patch: Partial<InstallOptions>) => void;
  onResetStyle: () => void;
  onOpenPreview?: () => void;
}

export function SubtitleScreen({
  options,
  fontsMeta,
  fontAtlas,
  busy = false,
  onUpdateOptions,
  onResetStyle,
  onOpenPreview,
}: Props) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const bgImgRef = useRef<HTMLImageElement | null>(null);
  const [previewFlashTick, setPreviewFlashTick] = useState(0);

  const previewBgUrl = useMemo(
    () => fontsMeta?.backgroundDataUrls?.photo1 ?? null,
    [fontsMeta],
  );

  useEffect(() => {
    if (!previewBgUrl) {
      bgImgRef.current = null;
      return;
    }
    const img = new Image();
    img.onload = () => {
      bgImgRef.current = img;
      if (canvasRef.current) {
        renderSubtitlePreview(canvasRef.current, options, fontAtlas, img);
      }
    };
    img.src = previewBgUrl;
  }, [previewBgUrl]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    let raf = requestAnimationFrame(() => {
      renderSubtitlePreview(canvas, options, fontAtlas, bgImgRef.current);
    });
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() =>
        renderSubtitlePreview(canvas, options, fontAtlas, bgImgRef.current),
      );
    });
    observer.observe(canvas);
    return () => {
      cancelAnimationFrame(raf);
      observer.disconnect();
    };
  }, [options, fontAtlas]);

  const fonts = fontsMeta?.fonts ?? [{ key: options.font, label: options.font }];
  const styleEnabled = options.subtitle_style;

  const handleReset = () => {
    onResetStyle();
    setPreviewFlashTick((t) => t + 1);
  };

  return (
    <div className="mx-auto max-w-5xl space-y-3.5">
      <div
        key={previewFlashTick}
        className={`overflow-hidden rounded-[var(--radius-panel)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] [box-shadow:var(--highlight-top)] ${
          previewFlashTick > 0 ? "tw-pulse-once" : ""
        }`}
      >
        <canvas ref={canvasRef} className="block h-[100px] w-full" />
        <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border-subtle)] bg-[var(--surface-panel)] px-4 py-2">
          <div className="min-w-0">
            <div className="text-[13px] font-medium text-[var(--ink-primary)]">
              ตัวอย่างฟอนต์และซับในเกม
            </div>
            <div className="text-xs text-[var(--ink-secondary)]">
              {fontAtlas && Object.keys(fontAtlas.glyphs).length > 0
                ? `แสดงเส้นฟอนต์จริงจากเกม (${fontAtlas.name})`
                : "แสดงตัวอย่างด้วยฟอนต์ระบบ (ฟอนต์จริงจากเกมจะโหลดอัตโนมัติในแอป)"}
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {onOpenPreview && (
              <Button size="sm" variant="secondary" disabled={busy} onClick={onOpenPreview}>
                <MonitorPlay className="h-4 w-4" strokeWidth={1.5} />
                จำลองในเกม 1:1
              </Button>
            )}
            <Button size="sm" variant="ghost" disabled={busy} onClick={handleReset}>
              <RotateCcw className="h-4 w-4" strokeWidth={1.5} />
              คืนค่าเฉพาะซับและฟอนต์
            </Button>
          </div>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2 lg:items-start">
        <Panel title="ฟอนต์และขนาดซับ">
          <div className="space-y-3.5">
            <div>
              <div className="mb-1.5 text-[13px] font-medium text-[var(--ink-secondary)]">
                รูปแบบซับไตเติล
              </div>
              <div className="inline-flex w-full rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-1">
                {(
                  [
                    ["double", "ซับสองภาษา (ไทย + อังกฤษ)"],
                    ["thai", "ภาษาไทยอย่างเดียว"],
                  ] as const
                ).map(([val, label]) => {
                  const active = options.mode === val;
                  return (
                    <button
                      key={val}
                      type="button"
                      disabled={busy}
                      onClick={() => onUpdateOptions({ mode: val })}
                      className={`flex-1 rounded-[var(--radius-tag)] px-3 py-1.5 text-[13px] transition-colors duration-[var(--motion-fast)] cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed ${
                        active
                          ? "bg-[var(--surface-elevated)] font-medium text-[var(--ink-primary)] [box-shadow:var(--highlight-top)]"
                          : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                      }`}
                    >
                      {label}
                    </button>
                  );
                })}
              </div>
              <Collapsible open={options.mode === "double"}>
                <div className="pt-2">
                  <Switch
                    checked={options.thai_first}
                    disabled={busy}
                    onChange={(v) => onUpdateOptions({ thai_first: v })}
                    label="ให้ภาษาไทยอยู่บรรทัดแรก"
                  />
                </div>
              </Collapsible>
            </div>

            <div className="border-t border-[var(--border-subtle)] pt-3">
              <Select
                label="ฟอนต์ภาษาไทย"
                value={options.font}
                disabled={busy}
                onChange={(e) => {
                  onUpdateOptions({ font: e.target.value });
                  setPreviewFlashTick((t) => t + 1);
                }}
              >
                {fonts.map((f) => (
                  <option key={f.key} value={f.key}>
                    {f.label}
                  </option>
                ))}
              </Select>
            </div>

            <div className="border-t border-[var(--border-subtle)] pt-2.5">
              <Switch
                checked={options.subtitle_style}
                disabled={busy}
                onChange={(v) => onUpdateOptions({ subtitle_style: v })}
                label="ปรับสี ขนาด และตำแหน่งซับ"
                description="ปิดสวิตช์นี้หากใช้ร่วมกับม็อดอื่นที่แก้ไฟล์ HUD script เดียวกัน"
              />
            </div>

            {styleEnabled ? (
              <div
                className={`grid grid-cols-1 gap-3.5 border-t border-[var(--border-subtle)] pt-3 ${
                  options.mode === "double" ? "sm:grid-cols-2" : ""
                }`}
              >
                <div className="space-y-2.5">
                  <ColorPicker
                    label={options.mode === "double" ? "สีบรรทัดที่ 1" : "สีข้อความซับ"}
                    value={options.color1}
                    disabled={busy}
                    onChange={(c) => onUpdateOptions({ color1: c })}
                  />
                  <Slider
                    label={options.mode === "double" ? "ขนาดบรรทัดที่ 1" : "ขนาดข้อความซับ"}
                    min={16}
                    max={48}
                    unit=" px"
                    value={options.size1}
                    disabled={busy}
                    onChange={(v) => onUpdateOptions({ size1: v })}
                  />
                </div>

                {options.mode === "double" && (
                  <div className="space-y-2.5">
                    <ColorPicker
                      label="สีบรรทัดที่ 2"
                      value={options.color2}
                      disabled={busy}
                      onChange={(c) => onUpdateOptions({ color2: c })}
                    />
                    <Slider
                      label="ขนาดบรรทัดที่ 2"
                      min={16}
                      max={48}
                      unit=" px"
                      value={options.size2}
                      disabled={busy}
                      onChange={(v) => onUpdateOptions({ size2: v })}
                    />
                  </div>
                )}
              </div>
            ) : (
              <Banner tone="neutral" title="ใช้ขนาดและสีซับมาตรฐานของเกม">
                เมื่อปิดการปรับแต่ง script ตัวเกมจะแสดงฟอนต์ไทยตามขนาดและสีดั้งเดิมของเกม
              </Banner>
            )}
          </div>
        </Panel>

        <Panel title="ชื่อผู้พูดและสีแยกตัวละคร">
          {styleEnabled ? (
            <div className="space-y-2.5">
              <Switch
                checked={options.show_speaker_dialog}
                disabled={busy}
                onChange={(v) => onUpdateOptions({ show_speaker_dialog: v })}
                label="แสดงชื่อผู้พูดในฉากสนทนา / คัตซีน"
              />
              <Switch
                checked={options.show_speaker_sub}
                disabled={busy}
                onChange={(v) => onUpdateOptions({ show_speaker_sub: v })}
                label="แสดงชื่อผู้พูดระหว่างเล่น (นอกฉากสนทนา)"
              />

              <div className="border-t border-[var(--border-subtle)] pt-2.5">
                <Switch
                  checked={options.speaker_colors}
                  disabled={busy}
                  onChange={(v) => onUpdateOptions({ speaker_colors: v })}
                  label="แยกสีชื่อผู้พูดตามตัวละคร"
                  description="ช่วยให้แยกแยะผู้พูดในฉากที่มีตัวละครคุยหลายคนได้ทันที"
                />
                <Collapsible open={options.speaker_colors}>
                  <div className="grid grid-cols-1 gap-2 pt-2.5 sm:grid-cols-2">
                    <ColorPicker
                      label="เกรอลท์"
                      value={options.speaker_color_geralt}
                      disabled={busy}
                      onChange={(c) => onUpdateOptions({ speaker_color_geralt: c })}
                    />
                    <ColorPicker
                      label="ซิริ"
                      value={options.speaker_color_ciri}
                      disabled={busy}
                      onChange={(c) => onUpdateOptions({ speaker_color_ciri: c })}
                    />
                    <ColorPicker
                      label="อื่น ๆ"
                      value={options.speaker_color_other}
                      disabled={busy}
                      onChange={(c) => onUpdateOptions({ speaker_color_other: c })}
                    />
                  </div>
                </Collapsible>
              </div>
            </div>
          ) : (
            <div className="rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-4 text-[13px] text-[var(--ink-secondary)]">
              เปิดสวิตช์ <strong>"ปรับสี ขนาด และตำแหน่งซับ"</strong> ทางด้านซ้ายเพื่อปรับแต่งชื่อผู้พูดและสีแยกตัวละคร
            </div>
          )}
        </Panel>
      </div>
    </div>
  );
}
