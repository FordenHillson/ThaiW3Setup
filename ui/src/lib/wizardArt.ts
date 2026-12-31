import ciriCloseupImg from "../assets/wizard_bg/ciri_closeup.webp";
import cityVistaImg from "../assets/wizard_bg/city_vista.webp";
import combatSignsImg from "../assets/wizard_bg/combat_signs.webp";
import geraltCloseupImg from "../assets/wizard_bg/geralt_closeup.webp";
import horsebackImg from "../assets/wizard_bg/horseback.webp";
import hosDialogueImg from "../assets/wizard_bg/hos_dialogue.webp";
import hosManorImg from "../assets/wizard_bg/hos_manor.webp";
import kaerMorhenImg from "../assets/wizard_bg/kaer_morhen.webp";
import meditationImg from "../assets/wizard_bg/meditation.webp";
import novigradGateImg from "../assets/wizard_bg/novigrad_gate.webp";
import skelligeBoatImg from "../assets/wizard_bg/skellige_boat.webp";
import swampCombatImg from "../assets/wizard_bg/swamp_combat.webp";
import theBearImg from "../assets/wizard_bg/the_bear.webp";
import toussaintSunsetImg from "../assets/wizard_bg/toussaint_sunset.webp";
import toussaintValleyImg from "../assets/wizard_bg/toussaint_valley.webp";
import velenRoadImg from "../assets/wizard_bg/velen_road.webp";
import type { FontsMeta, PreviewAssetsMeta, PreviewSceneId } from "./types";

export type WizardArtSlotId =
  | "landing_easy"
  | "landing_advance"
  | "step0_game"
  | "step1_thai"
  | "step1_double_th"
  | "step1_double_en"
  | "step2_names_double"
  | "step2_names_thai"
  | "step2_names_en"
  | "step3_font_default"
  | "step3_font_custom"
  | "step4_style_default"
  | "step4_style_custom"
  | "step5_hud_default"
  | "step5_hud_custom"
  | "summary_hero";

export type WizardArtSource =
  | { kind: "bundled"; url: string }
  | { kind: "layout_bg"; key: "photo1" | "photo2" }
  | { kind: "preview"; scene: PreviewSceneId };

export interface WizardArtSpec {
  id: WizardArtSlotId;
  source: WizardArtSource;
  objectPosition?: string;
  credit?: string;
}

const CDPR_CREDIT = "CD PROJEKT RED Press Center";

/**
 * Central art-slot registry for Landing and Easy Setup Wizard cards.
 * Uses official clean 16:9 screenshots from CD PROJEKT RED Press Center
 * (`The Witcher 3: Wild Hunt - Remastered`), optimized as WebP under `ui/src/assets/wizard_bg/`.
 */
export const WIZARD_CARD_ART: Record<WizardArtSlotId, WizardArtSpec> = {
  landing_easy: {
    id: "landing_easy",
    source: { kind: "bundled", url: kaerMorhenImg },
    objectPosition: "center 35%",
    credit: CDPR_CREDIT,
  },
  landing_advance: {
    id: "landing_advance",
    source: { kind: "bundled", url: geraltCloseupImg },
    objectPosition: "center 18%",
    credit: CDPR_CREDIT,
  },
  step0_game: {
    id: "step0_game",
    source: { kind: "bundled", url: novigradGateImg },
    objectPosition: "center 38%",
    credit: CDPR_CREDIT,
  },
  step1_thai: {
    id: "step1_thai",
    source: { kind: "bundled", url: hosDialogueImg },
    objectPosition: "center 20%",
    credit: CDPR_CREDIT,
  },
  step1_double_th: {
    id: "step1_double_th",
    source: { kind: "bundled", url: ciriCloseupImg },
    objectPosition: "center 18%",
    credit: CDPR_CREDIT,
  },
  step1_double_en: {
    id: "step1_double_en",
    source: { kind: "bundled", url: meditationImg },
    objectPosition: "center 25%",
    credit: CDPR_CREDIT,
  },
  step2_names_double: {
    id: "step2_names_double",
    source: { kind: "bundled", url: cityVistaImg },
    objectPosition: "center 42%",
    credit: CDPR_CREDIT,
  },
  step2_names_thai: {
    id: "step2_names_thai",
    source: { kind: "bundled", url: toussaintValleyImg },
    objectPosition: "center 38%",
    credit: CDPR_CREDIT,
  },
  step2_names_en: {
    id: "step2_names_en",
    source: { kind: "bundled", url: theBearImg },
    objectPosition: "center 30%",
    credit: CDPR_CREDIT,
  },
  step3_font_default: {
    id: "step3_font_default",
    source: { kind: "bundled", url: toussaintSunsetImg },
    objectPosition: "center 45%",
    credit: CDPR_CREDIT,
  },
  step3_font_custom: {
    id: "step3_font_custom",
    source: { kind: "bundled", url: hosManorImg },
    objectPosition: "center 35%",
    credit: CDPR_CREDIT,
  },
  step4_style_default: {
    id: "step4_style_default",
    source: { kind: "bundled", url: velenRoadImg },
    objectPosition: "center 42%",
    credit: CDPR_CREDIT,
  },
  step4_style_custom: {
    id: "step4_style_custom",
    source: { kind: "bundled", url: combatSignsImg },
    objectPosition: "center 35%",
    credit: CDPR_CREDIT,
  },
  step5_hud_default: {
    id: "step5_hud_default",
    source: { kind: "bundled", url: skelligeBoatImg },
    objectPosition: "center 38%",
    credit: CDPR_CREDIT,
  },
  step5_hud_custom: {
    id: "step5_hud_custom",
    source: { kind: "bundled", url: swampCombatImg },
    objectPosition: "center 38%",
    credit: CDPR_CREDIT,
  },
  summary_hero: {
    id: "summary_hero",
    source: { kind: "bundled", url: horsebackImg },
    objectPosition: "center 32%",
    credit: CDPR_CREDIT,
  },
};

export interface ResolvedWizardArt {
  src: string | null;
  objectPosition: string;
  credit?: string;
}

export function resolveWizardArt(
  slotId: WizardArtSlotId,
  fontsMeta: FontsMeta | null,
  previewAssets: PreviewAssetsMeta | null,
): ResolvedWizardArt {
  const spec = WIZARD_CARD_ART[slotId];
  let src: string | null = null;
  if (spec.source.kind === "bundled") {
    src = spec.source.url;
  } else if (spec.source.kind === "layout_bg") {
    src = fontsMeta?.backgroundDataUrls?.[spec.source.key] ?? null;
  } else {
    const sceneAsset = previewAssets?.scenes?.[spec.source.scene];
    src = sceneAsset?.cleanDataUrl ?? sceneAsset?.refDataUrl ?? null;
  }
  if (!src) {
    src = fontsMeta?.backgroundDataUrls?.photo1 ?? null;
  }
  return {
    src,
    objectPosition: spec.objectPosition ?? "center center",
    credit: spec.credit,
  };
}
