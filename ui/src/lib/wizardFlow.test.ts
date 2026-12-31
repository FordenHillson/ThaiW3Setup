import { describe, expect, it } from "vitest";
import { COMMUNITY_SHEET_ID } from "./optionsDiff";
import type { GameInfo, InstallOptions } from "./types";
import {
  applyFontPreset,
  applyProperNamePreset,
  applyProperNameTabChoice,
  applySingleFont,
  buildWizardSummaryItems,
  detectProperNamePreset,
  formatProperNameSummary,
  getInitialWizardStep,
  needsGameSelectionStep,
} from "./wizardFlow";

function makeOptions(overrides: Partial<InstallOptions> = {}): InstallOptions {
  return {
    game_path: "C:\\Games\\Witcher3",
    font: "CSPraKas",
    mix_fonts: false,
    font_dialog: "",
    font_title: "",
    font_book: "",
    mode: "thai",
    thai_first: true,
    inline_names: true,
    color1: "#FFFFFF",
    color2: "#808080",
    size1: 28,
    size2: 24,
    speaker_colors: true,
    speaker_color_geralt: "#5ACCF7",
    speaker_color_ciri: "#FC5593",
    speaker_color_other: "#F8FF56",
    show_speaker_dialog: true,
    show_speaker_sub: true,
    storybook: true,
    subtitle_style: true,
    thai_logo: false,
    sub_x: 0,
    sub_y: 0,
    sub_width: 100,
    dialog_x: 0,
    dialog_y: 0,
    choice_x: 0,
    choice_y: 0,
    choice_scale: 100,
    layout_bg: "photo1",
    hide_upgrade_notice_v2: false,
    hide_done_notice_v2: false,
    slot: "tr",
    compat: [],
    compat_sources: {},
    custom_sheets: [
      {
        sheet_id: COMMUNITY_SHEET_ID,
        name: "แปลชื่อตัวละคร",
        enabled: true,
        tab: "ชื่อตัวละคร",
        gid: 1,
        name_mode: "double",
      },
      {
        sheet_id: COMMUNITY_SHEET_ID,
        name: "แปลชื่อเมือง",
        enabled: true,
        tab: "ชื่อเมือง",
        gid: 2,
        name_mode: "double",
      },
      {
        sheet_id: "other-sheet",
        name: "คำแปลเสริมอื่น",
        enabled: true,
        tab: "",
        gid: null,
        name_mode: "",
      },
    ],
    known_default_sheets: [],
    ...overrides,
  };
}

const SUPPORTED_GAME: GameInfo = {
  path: "C:\\Games\\Witcher3",
  edition: "remastered",
  store: "Steam",
  label: "The Witcher 3: Wild Hunt - Remastered",
  supported: true,
  notes: [],
  version: "5.0.2",
  staleContent: [],
  looseContent: [],
};

describe("wizardFlow", () => {
  it("skips Step 0 when a supported game is already selected", () => {
    expect(needsGameSelectionStep(SUPPORTED_GAME, [SUPPORTED_GAME])).toBe(false);
    expect(getInitialWizardStep(SUPPORTED_GAME, [SUPPORTED_GAME])).toBe("subtitle_mode");
  });

  it("requires Step 0 when no game or an unsupported game is selected", () => {
    expect(needsGameSelectionStep(null, [])).toBe(true);
    expect(getInitialWizardStep(null, [])).toBe("game");
    expect(
      needsGameSelectionStep({ ...SUPPORTED_GAME, supported: false, edition: "xbox_unsupported" }, []),
    ).toBe(true);
  });

  it("applies and detects proper name presets and custom per-category overrides", () => {
    const base = makeOptions();
    expect(detectProperNamePreset(base)).toBe("double");

    const thaiOpts = { ...base, ...applyProperNamePreset(base, "thai") };
    expect(detectProperNamePreset(thaiOpts)).toBe("thai");
    expect(thaiOpts.inline_names).toBe(true);
    expect(thaiOpts.custom_sheets.find((s) => s.sheet_id === "other-sheet")?.enabled).toBe(true);

    const engOpts = { ...base, ...applyProperNamePreset(base, "english") };
    expect(detectProperNamePreset(engOpts)).toBe("english");
    expect(engOpts.inline_names).toBe(false);
    expect(engOpts.custom_sheets.find((s) => s.sheet_id === "other-sheet")?.enabled).toBe(true);

    const mixedOpts = {
      ...base,
      ...applyProperNameTabChoice(base, "ชื่อเมือง", "english"),
    };
    expect(detectProperNamePreset(mixedOpts)).toBe("custom");
    expect(formatProperNameSummary(mixedOpts)).toBe("กำหนดเอง (1/2 หมวด)");
  });

  it("applies font mix presets and single fonts cleanly", () => {
    const presetPatch = applyFontPreset("classic-fantasy");
    expect(presetPatch).toMatchObject({
      mix_fonts: true,
      font: "CSPraKas",
      font_dialog: "Prompt",
      font_title: "Mahaniyom",
      font_book: "Srisakdi",
    });

    const singlePatch = applySingleFont("Sarabun");
    expect(singlePatch).toEqual({
      mix_fonts: false,
      font: "Sarabun",
      font_dialog: "",
      font_title: "",
      font_book: "",
    });
  });

  it("builds concise 5-item summary labels", () => {
    const opts = makeOptions({ mode: "double", thai_first: false, size1: 32, dialog_y: -10 });
    const items = buildWizardSummaryItems(opts, null, []);
    expect(items).toHaveLength(5);
    expect(items[0].value).toBe("2 ภาษา (อังกฤษบน)");
    expect(items[1].value).toBe("2 ภาษา · แปลในประโยค");
    expect(items[2].value).toBe("CSPraKas");
    expect(items[3].value).toBe("32px · แยกสีผู้พูด");
    expect(items[4].value).toBe("ปรับ HUD เอง · Storybook");
  });
});
