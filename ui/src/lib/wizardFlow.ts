import { FONT_MIX_PRESETS, formatFontSummary, matchesFontMixPreset } from "./fontMix";
import { isCommunityNameTab, isHudCustomized } from "./optionsDiff";
import type {
  FontsMeta,
  GameInfo,
  InstallOptions,
  PatchStatusDto,
  ProperNamePreset,
  WizardStepId,
} from "./types";

export const CORE_WIZARD_STEPS: readonly { id: Exclude<WizardStepId, "game">; shortLabel: string; number: number }[] = [
  { id: "subtitle_mode", shortLabel: "ซับ", number: 1 },
  { id: "proper_names", shortLabel: "ชื่อเฉพาะ", number: 2 },
  { id: "font", shortLabel: "ฟอนต์", number: 3 },
  { id: "subtitle_style", shortLabel: "สี/ขนาด", number: 4 },
  { id: "hud_extras", shortLabel: "HUD", number: 5 },
  { id: "summary", shortLabel: "ติดตั้ง", number: 6 },
] as const;

/**
 * Step 0 (Game Folder Selection) is only needed when no valid supported game is currently selected.
 */
export function needsGameSelectionStep(
  currentGame: GameInfo | null,
  games: GameInfo[],
): boolean {
  if (currentGame?.supported) return false;
  if (games.length === 0) return true;
  return true;
}

export function getWizardSteps(needsGameStep: boolean): WizardStepId[] {
  const core: WizardStepId[] = CORE_WIZARD_STEPS.map((s) => s.id);
  return needsGameStep ? ["game", ...core] : core;
}

export function getInitialWizardStep(
  currentGame: GameInfo | null,
  games: GameInfo[],
): WizardStepId {
  return needsGameSelectionStep(currentGame, games) ? "game" : "subtitle_mode";
}

export function detectProperNamePreset(opts: InstallOptions): ProperNamePreset {
  const nameSheets = opts.custom_sheets.filter(isCommunityNameTab);
  if (nameSheets.length === 0) {
    return opts.inline_names ? "double" : "english";
  }
  const enabledSheets = nameSheets.filter((s) => s.enabled);
  if (enabledSheets.length === 0) {
    return opts.inline_names ? "custom" : "english";
  }
  if (enabledSheets.length !== nameSheets.length) {
    return "custom";
  }
  const allThai = enabledSheets.every((s) => s.name_mode === "thai");
  const allDouble = enabledSheets.every((s) => s.name_mode !== "thai");
  if (allThai && opts.inline_names) return "thai";
  if (allDouble && opts.inline_names) return "double";
  return "custom";
}

export function applyProperNamePreset(
  opts: InstallOptions,
  preset: Exclude<ProperNamePreset, "custom">,
): Partial<InstallOptions> {
  if (preset === "english") {
    return {
      inline_names: false,
      custom_sheets: opts.custom_sheets.map((s) =>
        isCommunityNameTab(s) ? { ...s, enabled: false } : s,
      ),
    };
  }
  const mode = preset === "thai" ? "thai" : "double";
  return {
    inline_names: true,
    custom_sheets: opts.custom_sheets.map((s) =>
      isCommunityNameTab(s) ? { ...s, enabled: true, name_mode: mode } : s,
    ),
  };
}

export function applyProperNameTabChoice(
  opts: InstallOptions,
  tabName: string,
  choice: "double" | "thai" | "english",
): Partial<InstallOptions> {
  return {
    custom_sheets: opts.custom_sheets.map((s) => {
      if (!isCommunityNameTab(s) || s.tab !== tabName) return s;
      if (choice === "english") return { ...s, enabled: false };
      return { ...s, enabled: true, name_mode: choice };
    }),
  };
}

export function applyFontPreset(presetId: string): Partial<InstallOptions> | null {
  const preset = FONT_MIX_PRESETS.find((p) => p.id === presetId);
  if (!preset) return null;
  return {
    mix_fonts: true,
    font: preset.font,
    font_dialog: preset.font_dialog,
    font_title: preset.font_title,
    font_book: preset.font_book,
  };
}

export function applySingleFont(fontKey: string): Partial<InstallOptions> {
  return {
    mix_fonts: false,
    font: fontKey,
    font_dialog: "",
    font_title: "",
    font_book: "",
  };
}

export function formatSubtitleModeSummary(opts: InstallOptions): string {
  if (opts.mode === "thai") return "ไทยอย่างเดียว";
  return opts.thai_first ? "2 ภาษา (ไทยบน)" : "2 ภาษา (อังกฤษบน)";
}

export function formatProperNameSummary(opts: InstallOptions): string {
  const preset = detectProperNamePreset(opts);
  if (preset === "thai") return "ไทยล้วน";
  if (preset === "english") return "อังกฤษเดิม";
  if (preset === "custom") {
    const nameSheets = opts.custom_sheets.filter(isCommunityNameTab);
    const enabledCount = nameSheets.filter((s) => s.enabled).length;
    return nameSheets.length > 0
      ? `กำหนดเอง (${enabledCount}/${nameSheets.length} หมวด)`
      : "กำหนดเอง";
  }
  return opts.inline_names ? "2 ภาษา · แปลในประโยค" : "2 ภาษา";
}

export function formatWizardFontSummary(
  opts: InstallOptions,
  fontsMeta: FontsMeta | null,
): string {
  const matched = FONT_MIX_PRESETS.find((p) => matchesFontMixPreset(opts, p));
  if (matched) return matched.label;
  const labelFor = (key: string) =>
    fontsMeta?.fonts.find((f) => f.key === key)?.label ?? key;
  return formatFontSummary(opts, labelFor);
}

export function formatSubtitleStyleSummary(opts: InstallOptions): string {
  if (!opts.subtitle_style) return "สไตล์เดิมของเกม";
  return `${opts.size1}px · ${opts.speaker_colors ? "แยกสีผู้พูด" : "สีเดียว"}`;
}

export function formatHudExtrasSummary(
  opts: InstallOptions,
  compatStatuses: PatchStatusDto[],
): string {
  const parts: string[] = [isHudCustomized(opts) ? "ปรับ HUD เอง" : "HUD มาตรฐาน"];
  if (opts.storybook) parts.push("Storybook");
  const hasDetectedCompat = compatStatuses.some((s) => s.state !== "not_installed" && s.state !== "no_patch_needed");
  if (hasDetectedCompat && opts.compat.length > 0) {
    parts.push("แพตช์ใช้ร่วม");
  }
  return parts.join(" · ");
}

export interface WizardSummaryItem {
  stepId: Exclude<WizardStepId, "game" | "summary">;
  label: string;
  value: string;
}

export function buildWizardSummaryItems(
  opts: InstallOptions,
  fontsMeta: FontsMeta | null,
  compatStatuses: PatchStatusDto[],
): WizardSummaryItem[] {
  return [
    {
      stepId: "subtitle_mode",
      label: "ซับไตเติล",
      value: formatSubtitleModeSummary(opts),
    },
    {
      stepId: "proper_names",
      label: "ชื่อเฉพาะ",
      value: formatProperNameSummary(opts),
    },
    {
      stepId: "font",
      label: "ฟอนต์",
      value: formatWizardFontSummary(opts, fontsMeta),
    },
    {
      stepId: "subtitle_style",
      label: "สีและขนาด",
      value: formatSubtitleStyleSummary(opts),
    },
    {
      stepId: "hud_extras",
      label: "HUD & เสริม",
      value: formatHudExtrasSummary(opts, compatStatuses),
    },
  ];
}
