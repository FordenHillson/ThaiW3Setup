import type { InstallOptions } from "./types";

/**
 * Reference 1920x1080 coordinates matching `gui/hud_layout_dialog.py` & `gui/preview.py`.
 */
export const REF_W = 1920;
export const REF_H = 1080;
export const LINE_PITCH = 1.08;

export const DIALOG_CENTER_Y = 937;
export const SUB_BASE_Y = 810;
export const SUB_HALF_W = 550;
export const CHOICES_RIGHT_X = 1660;
export const CHOICES_TOP_Y = 668;
export const CHOICES_STEP_Y = 42;
export const CHOICES_FONT_PX = 25;
export const CHOICES_BASE_W = 280;

export const SAMPLE_CHOICES: readonly string[] = [
  "ข้าไม่ชอบท่าทีของเจ้าเลย",
  "ว่ามาสิ มีเรื่องอะไร?",
  "ไว้คุยกันทีหลัง",
];

export const SAMPLE_SPEAKER = "เกรอลท์";
export const SAMPLE_LINE_TH = "ข้าไม่ได้มาเพื่อต่อสู้ แต่ถ้าเจ้าบังคับ ข้าก็จำเป็นต้องลงมือ";
export const SAMPLE_LINE_EN = "I didn't come here for a fight, but if you force my hand, so be it.";

export const OFFSET_STEP = 0.5;
export const OFFSET_MIN = -100;
export const OFFSET_MAX = 100;
export const SUB_WIDTH_MIN = 50;
export const SUB_WIDTH_MAX = 150;
export const CHOICE_SCALE_MIN = 50;
export const CHOICE_SCALE_MAX = 250;

export function roundHalfStep(val: number): number {
  return Math.round(val / OFFSET_STEP) * OFFSET_STEP;
}

export function clamp(val: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, val));
}

export function clampOffset(val: number): number {
  return clamp(roundHalfStep(val), OFFSET_MIN, OFFSET_MAX);
}

export function clampSubWidth(val: number): number {
  return clamp(Math.round(val), SUB_WIDTH_MIN, SUB_WIDTH_MAX);
}

export function clampChoiceScale(val: number): number {
  return clamp(Math.round(val), CHOICE_SCALE_MIN, CHOICE_SCALE_MAX);
}

export interface BoxRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export type HudElementKey = "sub" | "dialog" | "choices";
export type HudViewMode = "all" | "gameplay" | "dialog";

export function snapToZero(val: number, threshold = 1.5): { value: number; snapped: boolean } {
  if (Math.abs(val) <= threshold) {
    return { value: 0, snapped: true };
  }
  return { value: val, snapped: false };
}

export function isHudElementDirty(
  key: HudElementKey,
  opts: Pick<
    InstallOptions,
    | "sub_x"
    | "sub_y"
    | "sub_width"
    | "dialog_x"
    | "dialog_y"
    | "choice_x"
    | "choice_y"
    | "choice_scale"
  >,
): boolean {
  if (key === "sub") {
    return opts.sub_x !== 0 || opts.sub_y !== 0 || opts.sub_width !== 100;
  }
  if (key === "dialog") {
    return opts.dialog_x !== 0 || opts.dialog_y !== 0;
  }
  return opts.choice_x !== 0 || opts.choice_y !== 0 || opts.choice_scale !== 100;
}

export interface HudLayoutGeometry {
  sub: BoxRect;
  dialog: BoxRect;
  choices: BoxRect;
}

export function computeHudGeometry(opts: Pick<
  InstallOptions,
  | "mode"
  | "size1"
  | "size2"
  | "sub_x"
  | "sub_y"
  | "sub_width"
  | "dialog_x"
  | "dialog_y"
  | "choice_x"
  | "choice_y"
  | "choice_scale"
>): HudLayoutGeometry {
  const isDouble = opts.mode === "double";
  const subDx = (opts.sub_x / 100) * REF_W;
  const subDy = (opts.sub_y / 100) * REF_H;
  const dlgDx = (opts.dialog_x / 100) * REF_W;
  const dlgDy = (opts.dialog_y / 100) * REF_H;
  const chcDx = (opts.choice_x / 100) * REF_W;
  const chcDy = (opts.choice_y / 100) * REF_H;

  const boxWidth = SUB_HALF_W * 2 * (clampSubWidth(opts.sub_width) / 100);
  const subH = isDouble
    ? opts.size1 * LINE_PITCH + opts.size2 * LINE_PITCH + 12
    : opts.size1 * LINE_PITCH + 8;
  const dlgH = subH;

  const sub: BoxRect = {
    x: REF_W / 2 + subDx - boxWidth / 2,
    y: SUB_BASE_Y + subDy - subH / 2,
    w: boxWidth,
    h: subH,
  };

  const dialog: BoxRect = {
    x: REF_W / 2 + dlgDx - boxWidth / 2,
    y: DIALOG_CENTER_Y + dlgDy - dlgH / 2,
    w: boxWidth,
    h: dlgH,
  };

  const sc = clampChoiceScale(opts.choice_scale) / 100;
  const cw = CHOICES_BASE_W * sc;
  const ch = SAMPLE_CHOICES.length * CHOICES_STEP_Y * sc + 10;
  const choices: BoxRect = {
    x: CHOICES_RIGHT_X + chcDx - cw,
    y: CHOICES_TOP_Y + chcDy - 6,
    w: cw,
    h: ch,
  };

  return { sub, dialog, choices };
}

export function deltaPixelsToOffset(dxRef: number, dyRef: number): { dxPct: number; dyPct: number } {
  return {
    dxPct: clampOffset((dxRef / REF_W) * 100),
    dyPct: clampOffset((dyRef / REF_H) * 100),
  };
}

export function formatOffsetBadge(x: number, y: number): string {
  const fx = x > 0 ? `+${x.toFixed(1)}%` : `${x.toFixed(1)}%`;
  const fy = y > 0 ? `+${y.toFixed(1)}%` : `${y.toFixed(1)}%`;
  return `X ${fx}, Y ${fy}`;
}
