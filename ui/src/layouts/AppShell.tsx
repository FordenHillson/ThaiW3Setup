import type { ReactNode } from "react";
import {
  AlertTriangle,
  ArrowLeft,
  Bug,
  ClipboardList,
  FileSpreadsheet,
  Home,
  Info,
  Move,
  RefreshCw,
  SlidersHorizontal,
  Type,
} from "lucide-react";
import { OperationFooterBar } from "../components/OperationFooterBar";
import {
  GameTargetPill,
  MedallionGlyph,
  UpdateBadgeButton,
} from "../components/TopUtilityBar";
import { UiScaleControl } from "../components/UiScaleControl";
import { Button } from "../design/primitives";
import type { UiScaleState } from "../hooks/useUiScale";
import type {
  AppInfo,
  GameInfo,
  NavTab,
  PatchStatusDto,
  UpdateCheckInfo,
} from "../lib/types";

interface NavItem {
  id: NavTab;
  label: string;
  icon: typeof Home;
}

const MAIN_NAV_ITEMS: NavItem[] = [
  { id: "install", label: "ติดตั้ง & .zip", icon: Home },
  { id: "subtitle", label: "ซับ ฟอนต์ และจำลองในเกม", icon: Type },
  { id: "hud", label: "ตำแหน่ง HUD", icon: Move },
  { id: "translation", label: "คำแปลและแพตช์ใช้ร่วม", icon: FileSpreadsheet },
  { id: "tools", label: "ค้นหาและโปรไฟล์", icon: SlidersHorizontal },
];

const PAGE_TITLES: Record<NavTab, string> = {
  install: "ติดตั้ง & ส่งออก .zip",
  subtitle: "ซับ ฟอนต์ และจำลองในเกม",
  hud: "ตำแหน่ง HUD",
  translation: "คำแปลและแพตช์ใช้ร่วม",
  tools: "ค้นหาและโปรไฟล์",
};

interface Props {
  activeTab: NavTab;
  isFullHeightContent?: boolean;
  onSelectTab: (tab: NavTab) => void;
  onBackToLanding: () => void;
  appInfo: AppInfo | null;
  games: GameInfo[];
  gamePath: string;
  currentGame: GameInfo | null;
  installed: boolean;
  hudCustomized: boolean;
  pendingChanges: string[];
  hasSessionEdits: boolean;
  compatStatuses: PatchStatusDto[];
  updateInfo: UpdateCheckInfo | null;
  busy: boolean;
  progress: number;
  statusMessage: string;
  onSelectGamePath: (path: string) => void;
  onBrowseGame: () => void;
  onOpenModsFolder: () => void;
  onOpenUpdateDialog: () => void;
  onInstall: () => void;
  canDiscardChanges?: boolean;
  onDiscardChanges?: () => void;
  onCancel: () => void;
  onOpenReport: () => void;
  onOpenAbout: () => void;
  showSurveyDot: boolean;
  onOpenSurvey: () => void;
  uiScale?: UiScaleState;
  children: ReactNode;
}

export function AppShell({
  activeTab,
  isFullHeightContent = false,
  onSelectTab,
  onBackToLanding,
  appInfo,
  games,
  gamePath,
  currentGame,
  installed,
  hudCustomized,
  pendingChanges,
  hasSessionEdits,
  compatStatuses,
  updateInfo,
  busy,
  progress,
  statusMessage,
  onSelectGamePath,
  onBrowseGame,
  onOpenModsFolder,
  onOpenUpdateDialog,
  onInstall,
  canDiscardChanges = false,
  onDiscardChanges,
  onCancel,
  onOpenReport,
  onOpenAbout,
  showSurveyDot,
  onOpenSurvey,
  uiScale,
  children,
}: Props) {
  const showApplyBar =
    !busy &&
    activeTab !== "install" &&
    Boolean(currentGame?.supported) &&
    (pendingChanges.length > 0 || (!installed && hasSessionEdits));

  const compatIssue = compatStatuses.find((s) => s.tone === "Bad" || s.tone === "Warn") ?? null;
  const compatAllOk =
    compatStatuses.length > 0 && compatStatuses.every((s) => s.tone === "Ok");

  const hasPendingForTab = (id: NavTab): boolean => {
    if (id === "subtitle") return pendingChanges.includes("ซับและฟอนต์");
    if (id === "hud") return hudCustomized || pendingChanges.includes("ตำแหน่ง HUD");
    if (id === "translation") {
      return (
        pendingChanges.includes("คำแปลและชื่อเฉพาะ") ||
        pendingChanges.includes("แพตช์ใช้ร่วม")
      );
    }
    return false;
  };

  const renderNavButton = (item: NavItem) => {
    const Icon = item.icon;
    const active = activeTab === item.id;
    const hasPending = hasPendingForTab(item.id);
    const showCompatIssue = item.id === "translation" && compatIssue !== null;
    const showCompatOk =
      item.id === "translation" && !showCompatIssue && compatAllOk && !hasPending;
    return (
      <button
        key={item.id}
        type="button"
        onClick={() => onSelectTab(item.id)}
        className={`relative flex min-h-10 w-full items-center gap-2.5 rounded-[var(--radius-control)] px-3 py-1.5 text-left text-sm transition-colors duration-[var(--motion-fast)] ease-[var(--ease-out)] cursor-pointer ${
          active
            ? "bg-[var(--surface-elevated)] font-medium text-[var(--ink-primary)] [box-shadow:var(--highlight-top)]"
            : "text-[var(--ink-secondary)] hover:bg-[var(--surface-elevated)]/60 hover:text-[var(--ink-primary)]"
        }`}
      >
        {active && (
          <span
            aria-hidden="true"
            className="tw-pop-in absolute left-0 top-2 bottom-2 w-[2px] rounded-r bg-[var(--accent-primary)]"
          />
        )}
        <Icon
          className={`h-4 w-4 shrink-0 transition-colors duration-[var(--motion-fast)] ${
            active ? "text-[var(--accent-primary)]" : "text-[var(--ink-muted)]"
          }`}
          strokeWidth={1.5}
        />
        <span className="min-w-0 flex-1 truncate">{item.label}</span>
        {showCompatIssue && compatIssue && (
          <span title={compatIssue.shortText} className="inline-flex shrink-0 items-center">
            <AlertTriangle
              aria-label={compatIssue.shortText}
              className={`h-3.5 w-3.5 ${
                compatIssue.tone === "Bad"
                  ? "text-[var(--status-bad)]"
                  : "text-[var(--status-warn)]"
              }`}
              strokeWidth={1.75}
            />
          </span>
        )}
        {showCompatOk && (
          <span
            aria-hidden="true"
            title="แพตช์ใช้ร่วมพร้อมใช้งาน"
            className="h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--status-ok)]"
          />
        )}
        {hasPending && (
          <span
            aria-hidden="true"
            title="มีการปรับแต่งรอติดตั้ง"
            className="tw-pulse-once h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--accent-primary)]"
          />
        )}
      </button>
    );
  };

  return (
    <div className="flex h-full w-full overflow-hidden bg-[var(--surface-canvas)] text-[var(--ink-primary)]">
      {/* Condensed 5-Item Navigation Sidebar */}
      <aside className="flex w-64 shrink-0 flex-col border-r border-[var(--border-subtle)] bg-[var(--surface-sunken)]">
        <div className="border-b border-[var(--border-subtle)] px-4 py-3.5">
          <div className="flex items-center gap-2.5">
            <MedallionGlyph />
            <div className="min-w-0">
              <div className="truncate text-panel font-semibold leading-tight text-[var(--ink-primary)]">
                {appInfo?.name ?? "ThaiW3Setup"}
              </div>
              <div className="mt-0.5 font-mono text-xs text-[var(--ink-muted)]">
                v{appInfo?.version ?? "0.8.0"}
              </div>
            </div>
          </div>
        </div>

        <div className="px-2.5 pt-3">
          <Button
            variant="secondary"
            size="sm"
            className="w-full justify-center border-[var(--accent-primary)]/35 text-[var(--accent-primary)]"
            onClick={onBackToLanding}
          >
            <ArrowLeft className="h-4 w-4" strokeWidth={1.5} />
            โหมดง่าย / หน้าแรก
          </Button>
        </div>

        <nav aria-label="เมนูหลัก" className="flex-1 overflow-y-auto px-2.5 py-3">
          <div className="space-y-1">{MAIN_NAV_ITEMS.map(renderNavButton)}</div>
        </nav>

        {/* Quiet Utility Footer */}
        <div className="space-y-1 border-t border-[var(--border-subtle)] p-2.5">
          <Button
            variant="ghost"
            size="sm"
            className="w-full justify-start"
            onClick={onOpenSurvey}
          >
            <ClipboardList className="h-4 w-4 text-[var(--ink-muted)]" strokeWidth={1.5} />
            <span className="flex-1 text-left">แบบสอบถาม</span>
            {showSurveyDot && (
              <span
                aria-label="ยังไม่ได้ตอบแบบสอบถาม"
                className="h-1.5 w-1.5 rounded-full bg-[var(--accent-primary)]"
              />
            )}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            className="w-full justify-start"
            onClick={onOpenReport}
          >
            <Bug className="h-4 w-4 text-[var(--ink-muted)]" strokeWidth={1.5} />
            แจ้งปัญหา
          </Button>
          <div className="grid grid-cols-2 gap-1">
            <Button
              variant="ghost"
              size="sm"
              className="relative justify-start px-2"
              onClick={onOpenUpdateDialog}
            >
              <RefreshCw className="h-4 w-4 shrink-0 text-[var(--ink-muted)]" strokeWidth={1.5} />
              <span>อัปเดต</span>
              {updateInfo?.updateAvailable && (
                <span
                  aria-label="มีเวอร์ชันใหม่"
                  className="h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--accent-primary)]"
                />
              )}
            </Button>
            <Button
              variant="ghost"
              size="sm"
              className="justify-start px-2"
              onClick={onOpenAbout}
            >
              <Info className="h-4 w-4 shrink-0 text-[var(--ink-muted)]" strokeWidth={1.5} />
              <span>เกี่ยวกับ</span>
            </Button>
          </div>
        </div>
      </aside>

      {/* Main Content Area */}
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        {/* Compact Top Page Header */}
        <header className="flex min-h-14 shrink-0 flex-wrap items-center justify-between gap-3 border-b border-[var(--border-subtle)] bg-[var(--surface-canvas)] px-[clamp(1.25rem,2.2dvw,2.5rem)] py-2">
          <h1 className="m-0 truncate text-lg font-semibold text-[var(--ink-primary)]">
            {PAGE_TITLES[activeTab]}
          </h1>

          <div className="flex flex-wrap items-center gap-2">
            <UpdateBadgeButton
              updateInfo={updateInfo}
              onOpenUpdateDialog={onOpenUpdateDialog}
            />
            {uiScale && (
              <UiScaleControl
                scale={uiScale.scale}
                modKey={uiScale.modKey}
                onSetScale={(next) => uiScale.setScale(next, true)}
                onZoomIn={uiScale.zoomIn}
                onZoomOut={uiScale.zoomOut}
                onReset={uiScale.resetScale}
              />
            )}
            <GameTargetPill
              games={games}
              gamePath={gamePath}
              currentGame={currentGame}
              onSelectGamePath={onSelectGamePath}
              onBrowseGame={onBrowseGame}
              onOpenModsFolder={onOpenModsFolder}
            />
          </div>
        </header>

        {/* Scrollable Screen Canvas */}
        <main
          className={
            isFullHeightContent
              ? "flex min-h-0 flex-1 flex-col overflow-hidden px-[clamp(1.25rem,2.2dvw,2.5rem)] py-5"
              : "min-h-0 flex-1 overflow-y-auto px-[clamp(1.25rem,2.2dvw,2.5rem)] py-5"
          }
        >
          {children}
        </main>

        {/* Contextual Bottom Bar */}
        {busy ? (
          <OperationFooterBar
            progress={progress}
            statusMessage={statusMessage}
            onCancel={onCancel}
          />
        ) : (
          showApplyBar && (
            <footer className="tw-slide-up shrink-0 border-t border-[var(--border-subtle)] bg-[var(--surface-panel)] px-[clamp(1.25rem,2.2dvw,2.5rem)] py-3">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex min-w-0 items-center gap-2.5 text-helper">
                  <span
                    key={pendingChanges.join("|")}
                    aria-hidden="true"
                    className="tw-pulse-once h-2 w-2 shrink-0 rounded-full bg-[var(--accent-primary)]"
                  />
                  <span className="truncate text-[var(--ink-primary)]">
                    {pendingChanges.length > 0
                      ? `มีการปรับแต่งรอติดตั้ง: ${pendingChanges.join(", ")}`
                      : "พร้อมติดตั้งตามค่าที่ปรับแต่งไว้"}
                  </span>
                </div>
                <div className="flex shrink-0 items-center gap-2">
                  {canDiscardChanges && onDiscardChanges && (
                    <Button size="sm" variant="ghost" onClick={onDiscardChanges}>
                      ยกเลิกการแก้ไข
                    </Button>
                  )}
                  <Button size="md" variant="primary" onClick={onInstall}>
                    ติดตั้งการตั้งค่านี้เลย
                  </Button>
                </div>
              </div>
            </footer>
          )
        )}
      </div>
    </div>
  );
}
