import { afterEach, describe, expect, it } from "vitest";
import {
  applyUiScaleToDocument,
  clampUiScale,
  formatUiScalePercent,
  loadSavedUiScale,
  saveUiScale,
  stepUiScale,
  UI_SCALE_DEFAULT,
  UI_SCALE_MAX,
  UI_SCALE_MIN,
  UI_SCALE_STEP,
  UI_SCALE_STORAGE_KEY,
} from "./uiScale";

describe("uiScale helpers", () => {
  afterEach(() => {
    window.localStorage.removeItem(UI_SCALE_STORAGE_KEY);
    document.documentElement.style.removeProperty("--ui-scale");
  });

  it("clamps and rounds scale values within safe bounds", () => {
    expect(clampUiScale(0.2)).toBe(UI_SCALE_MIN);
    expect(clampUiScale(2.5)).toBe(UI_SCALE_MAX);
    expect(clampUiScale(Number.NaN)).toBe(UI_SCALE_DEFAULT);
    expect(clampUiScale(1.154)).toBe(1.15);
  });

  it("steps scale cleanly by 5% increments", () => {
    expect(stepUiScale(1, UI_SCALE_STEP)).toBe(1.05);
    expect(stepUiScale(1, -UI_SCALE_STEP)).toBe(0.95);
    expect(stepUiScale(UI_SCALE_MAX, UI_SCALE_STEP)).toBe(UI_SCALE_MAX);
    expect(stepUiScale(UI_SCALE_MIN, -UI_SCALE_STEP)).toBe(UI_SCALE_MIN);
  });

  it("persists custom scales and removes key on default reset", () => {
    expect(loadSavedUiScale()).toBe(1);
    saveUiScale(1.2);
    expect(loadSavedUiScale()).toBe(1.2);
    expect(formatUiScalePercent(1.2)).toBe("120%");

    saveUiScale(1);
    expect(window.localStorage.getItem(UI_SCALE_STORAGE_KEY)).toBeNull();
    expect(loadSavedUiScale()).toBe(1);
  });

  it("applies --ui-scale CSS custom property to documentElement", () => {
    applyUiScaleToDocument(1.15);
    expect(document.documentElement.style.getPropertyValue("--ui-scale")).toBe("1.15");
  });
});
