import { describe, expect, it } from "vitest";
import {
  clampChoiceScale,
  clampOffset,
  clampSubWidth,
  computeHudGeometry,
  deltaPixelsToOffset,
  isHudElementDirty,
  REF_H,
  REF_W,
  snapToZero,
} from "./hudMath";

describe("hudMath 1920x1080 coordinate calculations", () => {
  it("clamps offsets to 0.5% steps within [-100, 100]", () => {
    expect(clampOffset(1.26)).toBe(1.5);
    expect(clampOffset(-1.24)).toBe(-1.0);
    expect(clampOffset(145)).toBe(100);
    expect(clampOffset(-145)).toBe(-100);
  });

  it("clamps subtitle width and choice scale to backend limits", () => {
    expect(clampSubWidth(30)).toBe(50);
    expect(clampSubWidth(200)).toBe(150);
    expect(clampChoiceScale(20)).toBe(50);
    expect(clampChoiceScale(400)).toBe(250);
  });

  it("maps center positions and drag deltas cleanly", () => {
    const geo = computeHudGeometry({
      mode: "double",
      size1: 28,
      size2: 28,
      sub_x: 0,
      sub_y: 0,
      sub_width: 100,
      dialog_x: 0,
      dialog_y: 0,
      choice_x: 0,
      choice_y: 0,
      choice_scale: 100,
    });
    expect(geo.sub.x + geo.sub.w / 2).toBeCloseTo(REF_W / 2, 1);
    expect(geo.dialog.y + geo.dialog.h / 2).toBeCloseTo(937, 1);
    expect(geo.choices.x + geo.choices.w).toBeCloseTo(1660, 1);

    const shifted = deltaPixelsToOffset(REF_W * 0.1, -REF_H * 0.05);
    expect(shifted.dxPct).toBe(10);
    expect(shifted.dyPct).toBe(-5);
  });

  it("snaps small horizontal offsets to zero within threshold", () => {
    expect(snapToZero(1.0)).toEqual({ value: 0, snapped: true });
    expect(snapToZero(-1.5)).toEqual({ value: 0, snapped: true });
    expect(snapToZero(2.0)).toEqual({ value: 2.0, snapped: false });
  });

  it("detects per-element HUD modifications accurately", () => {
    const clean = {
      sub_x: 0,
      sub_y: 0,
      sub_width: 100,
      dialog_x: 0,
      dialog_y: 0,
      choice_x: 0,
      choice_y: 0,
      choice_scale: 100,
    };
    expect(isHudElementDirty("sub", clean)).toBe(false);
    expect(isHudElementDirty("dialog", clean)).toBe(false);
    expect(isHudElementDirty("choices", clean)).toBe(false);

    expect(isHudElementDirty("sub", { ...clean, sub_width: 110 })).toBe(true);
    expect(isHudElementDirty("dialog", { ...clean, dialog_y: -3 })).toBe(true);
    expect(isHudElementDirty("choices", { ...clean, choice_scale: 90 })).toBe(true);
  });
});
