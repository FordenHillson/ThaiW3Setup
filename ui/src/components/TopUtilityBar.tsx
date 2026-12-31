import type { ReactNode } from "react";
import { ChevronDown, FolderOpen, FolderSearch } from "lucide-react";
import { Button, PopoverMenu, type PopoverMenuItem } from "../design/primitives";
import type { UiScaleState } from "../hooks/useUiScale";
import type { AppInfo, GameInfo, UpdateCheckInfo } from "../lib/types";
import { UiScaleControl } from "./UiScaleControl";

export function MedallionGlyph() {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
      className="h-[18px] w-[18px] shrink-0 text-[var(--accent-primary)]"
    >
      <path
        d="M12 2.5L20 7.2V16.8L12 21.5L4 16.8V7.2L12 2.5Z"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinejoin="round"
      />
      <path
        d="M8.2 9.2L12 13.5L15.8 9.2M9.5 15.6L12 17.6L14.5 15.6"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

interface UpdatePillProps {
  updateInfo: UpdateCheckInfo | null;
  onOpenUpdateDialog: () => void;
}

export function UpdateBadgeButton({ updateInfo, onOpenUpdateDialog }: UpdatePillProps) {
  if (!updateInfo?.updateAvailable || !updateInfo.release) return null;
  return (
    <button
      type="button"
      onClick={onOpenUpdateDialog}
      className="inline-flex min-h-9 items-center gap-1.5 rounded-[var(--radius-control)] border border-[var(--accent-primary)]/60 bg-[var(--accent-tint)] px-3 py-1 text-xs font-semibold text-[var(--accent-primary)] transition-colors duration-[var(--motion-fast)] hover:bg-[var(--accent-primary)] hover:text-[var(--accent-ink)] cursor-pointer"
    >
      <span aria-hidden="true" className="h-1.5 w-1.5 shrink-0 rounded-full bg-current" />
      <span>อัปเดต v{updateInfo.release.version}</span>
    </button>
  );
}

interface GameTargetPillProps {
  games: GameInfo[];
  gamePath: string;
  currentGame: GameInfo | null;
  onSelectGamePath: (path: string) => void;
  onBrowseGame: () => void;
  onOpenModsFolder: () => void;
}

export function GameTargetPill({
  games,
  gamePath,
  currentGame,
  onSelectGamePath,
  onBrowseGame,
  onOpenModsFolder,
}: GameTargetPillProps) {
  const gamePillDot = currentGame
    ? currentGame.supported
      ? "bg-[var(--status-ok)]"
      : "bg-[var(--status-bad)]"
    : "bg-[var(--ink-muted)]";

  const gamePillText = currentGame
    ? currentGame.supported
      ? `Remastered ${currentGame.version || ""}${currentGame.store ? ` · ${currentGame.store}` : ""}`.trim()
      : currentGame.edition || "ไม่รองรับโฟลเดอร์นี้"
    : "เลือกโฟลเดอร์เกม";

  const gameMenuItems: PopoverMenuItem[] = [
    ...games.map((g) => ({
      id: `game:${g.path}`,
      label: g.store ? `${g.store} — ${g.label}` : g.label,
      description:
        g.path === gamePath
          ? `ใช้งานอยู่${g.version ? ` · v${g.version}` : ""}`
          : g.path,
      active: g.path === gamePath,
      onSelect: () => onSelectGamePath(g.path),
    })),
    {
      id: "browse-game",
      label: "เลือกโฟลเดอร์เกมอื่น...",
      icon: <FolderSearch className="h-4 w-4" strokeWidth={1.5} />,
      separator: games.length > 0,
      onSelect: onBrowseGame,
    },
    ...(currentGame?.supported
      ? [
          {
            id: "open-mods",
            label: "เปิดโฟลเดอร์ mods",
            icon: <FolderOpen className="h-4 w-4" strokeWidth={1.5} />,
            onSelect: onOpenModsFolder,
          },
        ]
      : []),
  ];

  return (
    <PopoverMenu
      align="end"
      placement="bottom"
      widthClass="w-96"
      triggerAriaLabel="เลือกโฟลเดอร์เกมและเปิดโฟลเดอร์ mods"
      triggerClassName="inline-flex min-h-9 max-w-[24rem] items-center gap-2 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-panel)] px-3 py-1 text-xs text-[var(--ink-primary)] transition-colors duration-[var(--motion-fast)] hover:border-[var(--border-strong)] hover:bg-[var(--surface-elevated)] cursor-pointer"
      trigger={(open) => (
        <>
          <span aria-hidden="true" className={`h-1.5 w-1.5 shrink-0 rounded-full ${gamePillDot}`} />
          <span className="truncate">{gamePillText}</span>
          <ChevronDown
            className={`h-4 w-4 shrink-0 text-[var(--ink-muted)] transition-transform duration-[var(--motion-fast)] ease-[var(--ease-out)] ${
              open ? "rotate-180" : ""
            }`}
            strokeWidth={1.5}
          />
        </>
      )}
      header={
        <div>
          <div className="text-xs font-medium text-[var(--ink-muted)]">โฟลเดอร์เกมปัจจุบัน</div>
          <div className="mt-0.5 font-mono text-xs break-words [overflow-wrap:anywhere] text-[var(--ink-secondary)]">
            {gamePath || "ยังไม่ได้เลือกโฟลเดอร์เกม"}
          </div>
        </div>
      }
      items={gameMenuItems}
    />
  );
}

interface TopUtilityBarProps {
  appInfo: AppInfo | null;
  games: GameInfo[];
  gamePath: string;
  currentGame: GameInfo | null;
  updateInfo: UpdateCheckInfo | null;
  showSurveyDot: boolean;
  uiScale?: UiScaleState;
  extraRight?: ReactNode;
  onLogoClick: () => void;
  onSelectGamePath: (path: string) => void;
  onBrowseGame: () => void;
  onOpenModsFolder: () => void;
  onOpenUpdateDialog: () => void;
  onOpenSurvey: () => void;
  onOpenReport: () => void;
  onOpenAbout: () => void;
}

export function TopUtilityBar({
  appInfo,
  games,
  gamePath,
  currentGame,
  updateInfo,
  showSurveyDot,
  uiScale,
  extraRight,
  onLogoClick,
  onSelectGamePath,
  onBrowseGame,
  onOpenModsFolder,
  onOpenUpdateDialog,
  onOpenSurvey,
  onOpenReport,
  onOpenAbout,
}: TopUtilityBarProps) {
  return (
    <header className="flex min-h-14 shrink-0 flex-wrap items-center justify-between gap-3 border-b border-[var(--border-subtle)] bg-[var(--surface-sunken)] px-[clamp(1.25rem,2.2dvw,2.5rem)] py-2">
      <button
        type="button"
        onClick={onLogoClick}
        className="group inline-flex items-center gap-2.5 text-left cursor-pointer"
      >
        <MedallionGlyph />
        <span className="text-sm font-semibold text-[var(--ink-primary)] transition-colors group-hover:text-[var(--accent-primary)]">
          {appInfo?.name ?? "ThaiW3Setup"}
        </span>
        <span className="font-mono text-xs text-[var(--ink-muted)]">
          v{appInfo?.version ?? "0.8.0"}
        </span>
      </button>

      <div className="flex flex-wrap items-center gap-1.5">
        {extraRight}
        <UpdateBadgeButton updateInfo={updateInfo} onOpenUpdateDialog={onOpenUpdateDialog} />
        <GameTargetPill
          games={games}
          gamePath={gamePath}
          currentGame={currentGame}
          onSelectGamePath={onSelectGamePath}
          onBrowseGame={onBrowseGame}
          onOpenModsFolder={onOpenModsFolder}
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

        <div className="ml-1 hidden items-center gap-0.5 border-l border-[var(--border-subtle)] pl-1.5 md:flex">
          <Button variant="ghost" size="sm" onClick={onOpenSurvey} className="relative px-2.5">
            <span>แบบสอบถาม</span>
            {showSurveyDot && (
              <span
                aria-label="ยังไม่ได้ตอบแบบสอบถาม"
                className="h-1.5 w-1.5 rounded-full bg-[var(--accent-primary)]"
              />
            )}
          </Button>
          <Button variant="ghost" size="sm" onClick={onOpenReport} className="px-2.5">
            แจ้งปัญหา
          </Button>
          {!updateInfo?.updateAvailable && (
            <Button variant="ghost" size="sm" onClick={onOpenUpdateDialog} className="px-2.5">
              อัปเดต
            </Button>
          )}
          <Button variant="ghost" size="sm" onClick={onOpenAbout} className="px-2.5">
            เกี่ยวกับ
          </Button>
        </div>
      </div>
    </header>
  );
}
