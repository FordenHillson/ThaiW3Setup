import { SegmentedTabs, type Tone } from "../design/primitives";
import type {
  CompatModDto,
  InstallOptions,
  PatchStatusDto,
  TranslationSubTab,
} from "../lib/types";
import { CompatPatchesScreen } from "./CompatPatchesScreen";
import { CustomSheetsScreen } from "./CustomSheetsScreen";

interface TranslationCompatScreenProps {
  subTab: TranslationSubTab;
  onChangeSubTab: (sub: TranslationSubTab) => void;
  options: InstallOptions;
  compatMods: CompatModDto[];
  compatStatuses: PatchStatusDto[];
  busy: boolean;
  onUpdateOptions: (patch: Partial<InstallOptions>) => void;
  onExportCompatZip: (key: string, outDir: string, source?: string) => void;
  onNotify: (message: string, tone?: Tone) => void;
  onRequestConfirm: (state: {
    title: string;
    message: string;
    confirmLabel?: string;
    danger?: boolean;
    onConfirm: () => void;
  }) => void;
}

export function TranslationCompatScreen({
  subTab,
  onChangeSubTab,
  options,
  compatMods,
  compatStatuses,
  busy,
  onUpdateOptions,
  onExportCompatZip,
  onNotify,
  onRequestConfirm,
}: TranslationCompatScreenProps) {
  const hasCompatAlert = compatStatuses.some(
    (s) => s.tone === "Bad" || s.tone === "Warn" || s.state === "no_patch",
  );

  return (
    <div className="space-y-4">
      <div className="mx-auto max-w-5xl">
        <SegmentedTabs
          ariaLabel="หมวดคำแปลและแพตช์ใช้ร่วม"
          value={subTab}
          onChange={onChangeSubTab}
          items={[
            { id: "names", label: "คำแปลและชื่อเฉพาะ" },
            { id: "compat", label: "แพตช์ใช้ร่วม", dot: hasCompatAlert },
          ]}
        />
      </div>

      {subTab === "names" ? (
        <CustomSheetsScreen
          options={options}
          onUpdateOptions={onUpdateOptions}
          onNotify={onNotify}
          onRequestConfirm={onRequestConfirm}
        />
      ) : (
        <CompatPatchesScreen
          options={options}
          compatMods={compatMods}
          compatStatuses={compatStatuses}
          busy={busy}
          onUpdateOptions={onUpdateOptions}
          onExportCompatZip={onExportCompatZip}
        />
      )}
    </div>
  );
}
