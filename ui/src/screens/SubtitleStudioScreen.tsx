import { SegmentedTabs } from "../design/primitives";
import type { Tone } from "../design/primitives";
import { DEFAULT_SUBTITLE_STYLE_OPTIONS } from "../lib/optionsDiff";
import type {
  FontAtlas,
  FontFamilyAtlas,
  FontsMeta,
  InstallOptions,
  NavTab,
  PreviewAssetsMeta,
  SubtitleSubTab,
} from "../lib/types";
import { InGamePreviewScreen } from "./InGamePreviewScreen";
import { SubtitleScreen } from "./SubtitleScreen";

interface SubtitleStudioScreenProps {
  subTab: SubtitleSubTab;
  onChangeSubTab: (sub: SubtitleSubTab) => void;
  options: InstallOptions;
  fontsMeta: FontsMeta | null;
  fontAtlas: FontAtlas | null;
  fontFamilies: Record<string, FontFamilyAtlas>;
  previewAssets: PreviewAssetsMeta | null;
  busy: boolean;
  ensureFontFamily: (fontKey: string) => Promise<FontFamilyAtlas | null>;
  onUpdateOptions: (patch: Partial<InstallOptions>) => void;
  onNavigateTab: (tab: NavTab) => void;
  onNotify: (message: string, tone?: Tone) => void;
}

export function SubtitleStudioScreen({
  subTab,
  onChangeSubTab,
  options,
  fontsMeta,
  fontAtlas,
  fontFamilies,
  previewAssets,
  busy,
  ensureFontFamily,
  onUpdateOptions,
  onNavigateTab,
  onNotify,
}: SubtitleStudioScreenProps) {
  return (
    <div className="space-y-4">
      <div className={subTab === "preview" ? "tw-container-studio" : "tw-container"}>
        <SegmentedTabs
          ariaLabel="หมวดซับ ฟอนต์ และจำลองในเกม"
          value={subTab}
          onChange={onChangeSubTab}
          items={[
            { id: "style", label: "ซับและฟอนต์" },
            { id: "preview", label: "จำลองในเกม 1:1" },
          ]}
        />
      </div>

      {subTab === "style" ? (
        <SubtitleScreen
          options={options}
          fontsMeta={fontsMeta}
          fontAtlas={fontAtlas}
          busy={busy}
          onUpdateOptions={onUpdateOptions}
          onResetStyle={() => onUpdateOptions(DEFAULT_SUBTITLE_STYLE_OPTIONS)}
          onOpenPreview={() => onChangeSubTab("preview")}
        />
      ) : (
        <InGamePreviewScreen
          options={options}
          fontsMeta={fontsMeta}
          fontFamilies={fontFamilies}
          previewAssets={previewAssets}
          busy={busy}
          ensureFontFamily={ensureFontFamily}
          onUpdateOptions={onUpdateOptions}
          onNavigateTab={onNavigateTab}
          onNotify={onNotify}
        />
      )}
    </div>
  );
}
