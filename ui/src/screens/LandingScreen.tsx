import { Archive, ArrowRight, RefreshCw, Sparkles } from "lucide-react";
import { AmbientBottomBackdrop } from "../components/AmbientBottomBackdrop";
import { OperationFooterBar } from "../components/OperationFooterBar";
import { TopUtilityBar } from "../components/TopUtilityBar";
import { Banner, Button, ImageChoiceCard } from "../design/primitives";
import type { UiScaleState } from "../hooks/useUiScale";
import { resolveWizardArt } from "../lib/wizardArt";
import type {
  AppInfo,
  FontsMeta,
  GameInfo,
  InstallStatus,
  PreviewAssetsMeta,
  UpdateCheckInfo,
} from "../lib/types";

interface LandingScreenProps {
  appInfo: AppInfo | null;
  games: GameInfo[];
  gamePath: string;
  currentGame: GameInfo | null;
  status: InstallStatus | null;
  fontsMeta: FontsMeta | null;
  previewAssets: PreviewAssetsMeta | null;
  updateInfo: UpdateCheckInfo | null;
  showSurveyDot: boolean;
  uiScale?: UiScaleState;
  busy: boolean;
  progress: number;
  statusMessage: string;
  lastError: string | null;
  onStartEasy: () => void;
  onEnterAdvance: () => void;
  onQuickUpdate: () => void;
  onQuickExportZip: () => void;
  onSelectGamePath: (path: string) => void;
  onBrowseGame: () => void;
  onOpenModsFolder: () => void;
  onOpenUpdateDialog: () => void;
  onOpenSurvey: () => void;
  onOpenReport: () => void;
  onOpenAbout: () => void;
  onCancel: () => void;
  onClearError: () => void;
}

export function LandingScreen({
  appInfo,
  games,
  gamePath,
  currentGame,
  status,
  fontsMeta,
  previewAssets,
  updateInfo,
  showSurveyDot,
  uiScale,
  busy,
  progress,
  statusMessage,
  lastError,
  onStartEasy,
  onEnterAdvance,
  onQuickUpdate,
  onQuickExportZip,
  onSelectGamePath,
  onBrowseGame,
  onOpenModsFolder,
  onOpenUpdateDialog,
  onOpenSurvey,
  onOpenReport,
  onOpenAbout,
  onCancel,
  onClearError,
}: LandingScreenProps) {
  const easyArt = resolveWizardArt("landing_easy", fontsMeta, previewAssets);
  const advanceArt = resolveWizardArt("landing_advance", fontsMeta, previewAssets);

  const hasUpdate = Boolean(updateInfo?.updateAvailable && updateInfo.release);
  const isInstalled = Boolean(status?.installed && currentGame?.supported);

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-[var(--surface-canvas)] text-[var(--ink-primary)]">
      <TopUtilityBar
        appInfo={appInfo}
        games={games}
        gamePath={gamePath}
        currentGame={currentGame}
        updateInfo={updateInfo}
        showSurveyDot={showSurveyDot}
        uiScale={uiScale}
        onLogoClick={() => {}}
        onSelectGamePath={onSelectGamePath}
        onBrowseGame={onBrowseGame}
        onOpenModsFolder={onOpenModsFolder}
        onOpenUpdateDialog={onOpenUpdateDialog}
        onOpenSurvey={onOpenSurvey}
        onOpenReport={onOpenReport}
        onOpenAbout={onOpenAbout}
      />

      <div className="relative flex min-h-0 flex-1 flex-col overflow-hidden">
        <AmbientBottomBackdrop />
        <main className="relative z-10 min-h-0 flex-1 overflow-y-auto px-[clamp(1.25rem,3dvw,3rem)] py-6">
          <div className="tw-container flex min-h-full flex-col justify-center">
          {lastError && (
            <div className="mb-4">
              <Banner
                tone="bad"
                title="เกิดข้อผิดพลาดในการดำเนินการ"
                action={
                  <div className="flex items-center gap-2">
                    <Button size="sm" variant="secondary" onClick={onOpenReport}>
                      ส่งรายงาน
                    </Button>
                    <Button size="sm" variant="ghost" onClick={onClearError}>
                      ปิด
                    </Button>
                  </div>
                }
              >
                {lastError}
              </Banner>
            </div>
          )}

          {/* Compact 1-line Update Highlight Bar */}
          {hasUpdate && updateInfo?.release && (
            <div className="mb-3.5 flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-panel)] border border-[var(--accent-primary)]/50 bg-[var(--accent-tint)] px-4 py-2.5">
              <div className="flex flex-wrap items-center gap-2.5 min-w-0">
                <Sparkles className="h-4 w-4 shrink-0 text-[var(--accent-primary)]" strokeWidth={1.6} />
                <span className="text-sm font-semibold text-[var(--ink-primary)]">
                  เวอร์ชันใหม่ v{updateInfo.release.version}
                </span>
                <span className="rounded-[var(--radius-tag)] border border-[var(--accent-primary)]/30 bg-[var(--surface-sunken)]/60 px-2 py-0.5 font-mono text-xs text-[var(--accent-primary)]">
                  v{updateInfo.currentVersion} → v{updateInfo.release.version}
                </span>
              </div>
              <Button size="sm" variant="primary" onClick={onOpenUpdateDialog}>
                ดูรายละเอียด
                <ArrowRight className="h-4 w-4" strokeWidth={1.6} />
              </Button>
            </div>
          )}

          {/* Compact 1-line Returning User Quick Bar */}
          {isInstalled && status && (
            <div className="mb-3.5 flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-panel)] border border-[var(--status-ok)]/30 bg-[var(--surface-panel)] px-4 py-2.5">
              <div className="flex flex-wrap items-center gap-2.5 min-w-0">
                <span aria-hidden="true" className="h-2 w-2 shrink-0 rounded-full bg-[var(--status-ok)]" />
                <span className="text-sm font-medium text-[var(--ink-primary)]">ติดตั้งแล้ว</span>
                <span className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
                  v{status.version || "?"}
                  {status.percent > 0 ? ` · แปลแล้ว ${status.percent.toFixed(1)}%` : ""}
                </span>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <Button size="sm" variant="primary" disabled={busy} onClick={onQuickUpdate}>
                  <RefreshCw className="h-4 w-4" strokeWidth={1.5} />
                  อัปเดตคำแปล
                </Button>
                <Button size="sm" variant="secondary" disabled={busy} onClick={onQuickExportZip}>
                  <Archive className="h-4 w-4" strokeWidth={1.5} />
                  .zip
                </Button>
              </div>
            </div>
          )}

          <h1 className="m-0 mb-5 text-lg font-semibold text-[var(--ink-primary)]">
            เลือกวิธีตั้งค่าภาษาไทย
          </h1>

          {/* 2 Equal Visual-First Mode Cards */}
          <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
            <ImageChoiceCard
              art={easyArt}
              badge="แนะนำ"
              title="ตั้งค่าแบบง่าย"
              subtitle="ถามทีละขั้น · ติดตั้งหรือสร้าง .zip"
              minHeightClass="min-h-[clamp(21rem,46dvh,34rem)]"
              disabled={busy}
              onClick={onStartEasy}
              trailing={
                <span className="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-[var(--accent-primary)] leading-none text-[var(--accent-ink)] transition-transform duration-[var(--motion-fast)] group-hover:translate-x-1">
                  <ArrowRight className="block h-4 w-4" strokeWidth={1.8} aria-hidden="true" />
                </span>
              }
            />

            <ImageChoiceCard
              art={advanceArt}
              title="โหมดขั้นสูง"
              subtitle="ปรับเองทั้งหมด · ไม่ต้องตอบคำถาม"
              minHeightClass="min-h-[clamp(21rem,46dvh,34rem)]"
              disabled={busy}
              onClick={onEnterAdvance}
              trailing={
                <span className="grid h-10 w-10 shrink-0 place-items-center rounded-full border border-[var(--border-strong)] bg-[var(--surface-sunken)]/70 leading-none text-[var(--ink-primary)] transition-all duration-[var(--motion-fast)] group-hover:translate-x-1 group-hover:border-[var(--accent-primary)] group-hover:text-[var(--accent-primary)]">
                  <ArrowRight className="block h-4 w-4" strokeWidth={1.8} aria-hidden="true" />
                </span>
              }
            />
          </div>
        </div>
      </main>
      </div>

      {busy && (
        <OperationFooterBar
          progress={progress}
          statusMessage={statusMessage}
          onCancel={onCancel}
        />
      )}
    </div>
  );
}
