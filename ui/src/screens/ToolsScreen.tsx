import { RotateCcw } from "lucide-react";
import { Button, Panel, SegmentedTabs, type Tone } from "../design/primitives";
import type { InstallOptions, ToolsSubTab } from "../lib/types";
import { ProfilesScreen } from "./ProfilesScreen";
import { SearchScreen } from "./SearchScreen";

interface ToolsScreenProps {
  subTab: ToolsSubTab;
  onChangeSubTab: (sub: ToolsSubTab) => void;
  options: InstallOptions;
  gameSupported: boolean;
  busy: boolean;
  onApplyProfile: (next: InstallOptions) => void;
  onRequestResetAll: () => void;
  onNotify: (message: string, tone?: Tone) => void;
  onRequestConfirm: (state: {
    title: string;
    message: string;
    confirmLabel?: string;
    danger?: boolean;
    onConfirm: () => void;
  }) => void;
}

export function ToolsScreen({
  subTab,
  onChangeSubTab,
  options,
  gameSupported,
  busy,
  onApplyProfile,
  onRequestResetAll,
  onNotify,
  onRequestConfirm,
}: ToolsScreenProps) {
  return (
    <div
      className={
        subTab === "search"
          ? "flex min-h-0 flex-1 flex-col gap-4"
          : "space-y-4"
      }
    >
      <div className={subTab === "search" ? "shrink-0" : "mx-auto max-w-5xl"}>
        <SegmentedTabs
          ariaLabel="หมวดค้นหาและโปรไฟล์"
          value={subTab}
          onChange={onChangeSubTab}
          items={[
            { id: "search", label: "ค้นหาคำแปล" },
            { id: "profiles", label: "โปรไฟล์และรีเซ็ต" },
          ]}
        />
      </div>

      {subTab === "search" ? (
        <div className="flex min-h-0 flex-1 flex-col">
          <SearchScreen options={options} gameSupported={gameSupported} />
        </div>
      ) : (
        <div className="space-y-5">
          <ProfilesScreen
            options={options}
            onApplyProfile={onApplyProfile}
            onNotify={onNotify}
            onRequestConfirm={onRequestConfirm}
          />
          <div className="mx-auto max-w-5xl">
            <Panel title="คืนค่าเริ่มต้นทั้งหมด">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <span className="text-xs text-[var(--ink-secondary)]">
                  ล้างการตั้งค่าฟอนต์ สี HUD ชีตเสริม และแพตช์ใช้ร่วม (ไม่ลบโปรไฟล์ที่บันทึกไว้)
                </span>
                <Button size="sm" variant="danger" disabled={busy} onClick={onRequestResetAll}>
                  <RotateCcw className="h-4 w-4" strokeWidth={1.5} />
                  คืนค่าเริ่มต้นทั้งหมด
                </Button>
              </div>
            </Panel>
          </div>
        </div>
      )}
    </div>
  );
}
