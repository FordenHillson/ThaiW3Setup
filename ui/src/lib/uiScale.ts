export const UI_SCALE_STORAGE_KEY = "thaiw3_ui_scale";
export const UI_SCALE_MIN = 0.85;
export const UI_SCALE_MAX = 1.35;
export const UI_SCALE_STEP = 0.05;
export const UI_SCALE_DEFAULT = 1;

export interface UiScalePreset {
  value: number;
  label: string;
}

export const UI_SCALE_PRESETS: UiScalePreset[] = [
  { value: 0.9, label: "เล็ก" },
  { value: 1, label: "อัตโนมัติ" },
  { value: 1.15, label: "ใหญ่" },
  { value: 1.3, label: "ใหญ่มาก" },
];

export function clampUiScale(value: number): number {
  if (!Number.isFinite(value)) return UI_SCALE_DEFAULT;
  const clamped = Math.min(UI_SCALE_MAX, Math.max(UI_SCALE_MIN, value));
  return Math.round(clamped * 100) / 100;
}

export function stepUiScale(current: number, delta: number): number {
  return clampUiScale(Math.round((current + delta) / UI_SCALE_STEP) * UI_SCALE_STEP);
}

export function formatUiScalePercent(scale: number): string {
  return `${Math.round(clampUiScale(scale) * 100)}%`;
}

export function loadSavedUiScale(): number {
  try {
    const raw = window.localStorage.getItem(UI_SCALE_STORAGE_KEY);
    if (!raw) return UI_SCALE_DEFAULT;
    const parsed = Number.parseFloat(raw);
    return Number.isFinite(parsed) ? clampUiScale(parsed) : UI_SCALE_DEFAULT;
  } catch {
    return UI_SCALE_DEFAULT;
  }
}

export function saveUiScale(scale: number): void {
  try {
    const next = clampUiScale(scale);
    if (next === UI_SCALE_DEFAULT) {
      window.localStorage.removeItem(UI_SCALE_STORAGE_KEY);
    } else {
      window.localStorage.setItem(UI_SCALE_STORAGE_KEY, String(next));
    }
  } catch {
    // Ignore storage failures in restricted contexts
  }
}

export function applyUiScaleToDocument(scale: number): void {
  if (typeof document === "undefined") return;
  document.documentElement.style.setProperty("--ui-scale", String(clampUiScale(scale)));
}
