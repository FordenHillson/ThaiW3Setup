import { useEffect, useMemo, useRef, useState } from "react";
import {
  Archive,
  ArrowLeft,
  ArrowRight,
  Download,
  FastForward,
  FolderOpen,
  FolderSearch,
  Loader2,
  MoreHorizontal,
  RefreshCw,
  Trash2,
} from "lucide-react";
import { LanguageSlotSelector } from "../components/LanguageSlotSelector";
import { OperationFooterBar } from "../components/OperationFooterBar";
import { TopUtilityBar } from "../components/TopUtilityBar";
import {
  Badge,
  Banner,
  Button,
  ImageChoiceCard,
  Panel,
  PopoverMenu,
  Slider,
  Switch,
  type PopoverMenuItem,
} from "../design/primitives";
import type { UiScaleState } from "../hooks/useUiScale";
import {
  renderFontSlotPreview,
  renderSubtitlePreview,
  type FontPreviewSlot,
} from "../lib/fontCanvas";
import {
  effectiveFontForSlot,
  FONT_MIX_PRESETS,
  matchesFontMixPreset,
} from "../lib/fontMix";
import { DEFAULT_SUBTITLE_STYLE_OPTIONS } from "../lib/optionsDiff";
import { resolveWizardArt } from "../lib/wizardArt";
import {
  applyFontPreset,
  applyProperNamePreset,
  applySingleFont,
  buildWizardSummaryItems,
  CORE_WIZARD_STEPS,
  detectProperNamePreset,
  getInitialWizardStep,
  getWizardSteps,
  needsGameSelectionStep,
} from "../lib/wizardFlow";
import type {
  AppInfo,
  CompatModDto,
  FontAtlas,
  FontFamilyAtlas,
  FontsMeta,
  GameInfo,
  InstallOptions,
  InstallStatus,
  PatchStatusDto,
  PreviewAssetsMeta,
  ProperNamePreset,
  UpdateCheckInfo,
  WizardStepId,
} from "../lib/types";
import { HudLayoutScreen } from "./HudLayoutScreen";

interface EasySetupWizardProps {
  appInfo: AppInfo | null;
  options: InstallOptions;
  games: GameInfo[];
  currentGame: GameInfo | null;
  status: InstallStatus | null;
  fontsMeta: FontsMeta | null;
  fontAtlas: FontAtlas | null;
  fontFamilies: Record<string, FontFamilyAtlas>;
  previewAssets: PreviewAssetsMeta | null;
  compatMods: CompatModDto[];
  compatStatuses: PatchStatusDto[];
  updateInfo: UpdateCheckInfo | null;
  showSurveyDot: boolean;
  uiScale?: UiScaleState;
  busy: boolean;
  progress: number;
  statusMessage: string;
  lastError: string | null;
  ensureFontFamily: (fontKey: string) => Promise<FontFamilyAtlas | null>;
  onUpdateOptions: (patch: Partial<InstallOptions>) => void;
  onSelectGamePath: (path: string) => void;
  onBrowseGame: () => void;
  onOpenModsFolder: () => void;
  onInstall: () => void;
  onExportFolder: () => void;
  onExportZip: () => void;
  onUninstall: () => void;
  onCheckCoverage: () => void;
  onGoLanding: () => void;
  onEnterAdvance: () => void;
  onOpenUpdateDialog: () => void;
  onOpenSurvey: () => void;
  onOpenReport: () => void;
  onOpenAbout: () => void;
  onCancel: () => void;
  onClearError: () => void;
}

export function EasySetupWizard({
  appInfo,
  options,
  games,
  currentGame,
  status,
  fontsMeta,
  fontAtlas,
  fontFamilies,
  previewAssets,
  compatMods,
  compatStatuses,
  updateInfo,
  showSurveyDot,
  uiScale,
  busy,
  progress,
  statusMessage,
  lastError,
  ensureFontFamily,
  onUpdateOptions,
  onSelectGamePath,
  onBrowseGame,
  onOpenModsFolder,
  onInstall,
  onExportFolder,
  onExportZip,
  onUninstall,
  onCheckCoverage,
  onGoLanding,
  onEnterAdvance,
  onOpenUpdateDialog,
  onOpenSurvey,
  onOpenReport,
  onOpenAbout,
  onCancel,
  onClearError,
}: EasySetupWizardProps) {
  const needsGameStep = needsGameSelectionStep(currentGame, games);
  const [step, setStep] = useState<WizardStepId>(() =>
    getInitialWizardStep(currentGame, games),
  );
  const [subMode, setSubMode] = useState<{ font: boolean; style: boolean; hud: boolean }>({
    font: false,
    style: false,
    hud: false,
  });
  const [fontPreviewSlot, setFontPreviewSlot] = useState<FontPreviewSlot>("dialog");

  const fontCanvasRef = useRef<HTMLCanvasElement>(null);
  const styleCanvasRef = useRef<HTMLCanvasElement>(null);
  const fontBgRef = useRef<HTMLImageElement | null>(null);
  const styleBgRef = useRef<HTMLImageElement | null>(null);

  const steps = useMemo(() => getWizardSteps(needsGameStep), [needsGameStep]);
  const currentStepIdx = Math.max(0, steps.indexOf(step));

  // Auto-advance from Step 0 once a supported game is chosen
  useEffect(() => {
    if (step === "game" && currentGame?.supported) {
      setStep("subtitle_mode");
    }
  }, [step, currentGame?.supported]);

  // Ensure real font glyph family is loaded for active slot in Step 3
  const activePreviewFontKey = useMemo(
    () => effectiveFontForSlot(options, fontPreviewSlot),
    [options, fontPreviewSlot],
  );

  useEffect(() => {
    if (step !== "font" || !subMode.font || !activePreviewFontKey) return;
    void ensureFontFamily(activePreviewFontKey);
  }, [step, subMode.font, activePreviewFontKey, ensureFontFamily]);

  const activePreviewAtlas = useMemo<FontAtlas | null>(() => {
    const fam = fontFamilies[activePreviewFontKey];
    if (fam?.regular) return fam.regular;
    if (activePreviewFontKey === effectiveFontForSlot(options, "dialog")) return fontAtlas;
    return fontAtlas;
  }, [fontFamilies, activePreviewFontKey, options, fontAtlas]);

  const fontBgUrl = useMemo(() => {
    if (fontPreviewSlot === "title") {
      return previewAssets?.scenes?.bestiary?.cleanDataUrl ?? fontsMeta?.backgroundDataUrls?.photo1 ?? null;
    }
    if (fontPreviewSlot === "book") {
      return previewAssets?.scenes?.book?.cleanDataUrl ?? fontsMeta?.backgroundDataUrls?.photo2 ?? null;
    }
    return previewAssets?.scenes?.dialog?.cleanDataUrl ?? fontsMeta?.backgroundDataUrls?.photo1 ?? null;
  }, [fontPreviewSlot, previewAssets, fontsMeta]);

  useEffect(() => {
    if (step !== "font" || !subMode.font) return;
    if (!fontBgUrl) {
      fontBgRef.current = null;
      return;
    }
    const img = new Image();
    img.onload = () => {
      fontBgRef.current = img;
      if (fontCanvasRef.current) {
        renderFontSlotPreview(fontCanvasRef.current, fontPreviewSlot, options, activePreviewAtlas, img);
      }
    };
    img.src = fontBgUrl;
  }, [step, subMode.font, fontBgUrl]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (step !== "font" || !subMode.font) return;
    const canvas = fontCanvasRef.current;
    if (!canvas) return;
    let raf = requestAnimationFrame(() => {
      renderFontSlotPreview(canvas, fontPreviewSlot, options, activePreviewAtlas, fontBgRef.current);
    });
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() =>
        renderFontSlotPreview(canvas, fontPreviewSlot, options, activePreviewAtlas, fontBgRef.current),
      );
    });
    observer.observe(canvas);
    return () => {
      cancelAnimationFrame(raf);
      observer.disconnect();
    };
  }, [step, subMode.font, fontPreviewSlot, options, activePreviewAtlas]);

  const styleBgUrl = useMemo(
    () => previewAssets?.scenes?.dialog?.cleanDataUrl ?? fontsMeta?.backgroundDataUrls?.photo1 ?? null,
    [previewAssets, fontsMeta],
  );

  useEffect(() => {
    if (step !== "subtitle_style" || !subMode.style) return;
    if (!styleBgUrl) {
      styleBgRef.current = null;
      return;
    }
    const img = new Image();
    img.onload = () => {
      styleBgRef.current = img;
      if (styleCanvasRef.current) {
        renderSubtitlePreview(styleCanvasRef.current, options, fontAtlas, img);
      }
    };
    img.src = styleBgUrl;
  }, [step, subMode.style, styleBgUrl]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (step !== "subtitle_style" || !subMode.style) return;
    const canvas = styleCanvasRef.current;
    if (!canvas) return;
    let raf = requestAnimationFrame(() => {
      renderSubtitlePreview(canvas, options, fontAtlas, styleBgRef.current);
    });
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() =>
        renderSubtitlePreview(canvas, options, fontAtlas, styleBgRef.current),
      );
    });
    observer.observe(canvas);
    return () => {
      cancelAnimationFrame(raf);
      observer.disconnect();
    };
  }, [step, subMode.style, options, fontAtlas]);

  const goToStep = (next: WizardStepId, openSub = false) => {
    setStep(next);
    if (next === "font") setSubMode((prev) => ({ ...prev, font: openSub }));
    if (next === "subtitle_style") setSubMode((prev) => ({ ...prev, style: openSub }));
    if (next === "hud_extras") setSubMode((prev) => ({ ...prev, hud: openSub }));
  };

  const goBack = () => {
    if (step === "font" && subMode.font) {
      setSubMode((prev) => ({ ...prev, font: false }));
      return;
    }
    if (step === "subtitle_style" && subMode.style) {
      setSubMode((prev) => ({ ...prev, style: false }));
      return;
    }
    if (step === "hud_extras" && subMode.hud) {
      setSubMode((prev) => ({ ...prev, hud: false }));
      return;
    }
    if (currentStepIdx > 0) {
      goToStep(steps[currentStepIdx - 1]);
    } else {
      onGoLanding();
    }
  };

  const goNext = () => {
    if (currentStepIdx < steps.length - 1) {
      goToStep(steps[currentStepIdx + 1]);
    }
  };

  const fonts = fontsMeta?.fonts ?? [{ key: options.font, label: options.font }];
  const activeFontLabel =
    fonts.find((f) => f.key === activePreviewFontKey)?.label ?? activePreviewFontKey;
  const currentNamePreset = detectProperNamePreset(options);
  const summaryItems = useMemo(
    () => buildWizardSummaryItems(options, fontsMeta, compatStatuses),
    [options, fontsMeta, compatStatuses],
  );
  const detectedCompat = useMemo(
    () => compatStatuses.filter((s) => s.state !== "not_installed" && s.state !== "no_patch_needed"),
    [compatStatuses],
  );

  const toggleCompat = (key: string, enabled: boolean) => {
    const next = enabled
      ? Array.from(new Set([...options.compat, key]))
      : options.compat.filter((k) => k !== key);
    onUpdateOptions({ compat: next });
  };

  const overflowItems: PopoverMenuItem[] = [
    {
      id: "export-folder",
      label: "สร้างโฟลเดอร์ copy เอง",
      icon: <FolderOpen className="h-4 w-4" strokeWidth={1.5} />,
      disabled: busy || !currentGame?.supported,
      onSelect: onExportFolder,
    },
    {
      id: "check-coverage",
      label: "เช็ค % คำแปลล่าสุด",
      icon: <RefreshCw className="h-4 w-4" strokeWidth={1.5} />,
      disabled: busy || !currentGame?.supported,
      onSelect: onCheckCoverage,
    },
    {
      id: "open-mods",
      label: "เปิดโฟลเดอร์ mods",
      icon: <FolderSearch className="h-4 w-4" strokeWidth={1.5} />,
      disabled: !currentGame?.supported,
      onSelect: onOpenModsFolder,
    },
    ...(status?.installed
      ? [
          {
            id: "uninstall",
            label: "ถอนการติดตั้งภาษาไทย",
            icon: <Trash2 className="h-4 w-4 text-[var(--status-bad)]" strokeWidth={1.5} />,
            danger: true,
            separator: true,
            disabled: busy,
            onSelect: onUninstall,
          },
        ]
      : []),
  ];

  const primaryInstallLabel = !status?.installed ? "ติดตั้งทีเดียวจบ" : "อัปเดตการติดตั้ง";

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-[var(--surface-canvas)] text-[var(--ink-primary)]">
      <TopUtilityBar
        appInfo={appInfo}
        games={games}
        gamePath={options.game_path}
        currentGame={currentGame}
        updateInfo={updateInfo}
        showSurveyDot={showSurveyDot}
        uiScale={uiScale}
        extraRight={
          <Button variant="ghost" size="sm" onClick={onGoLanding} className="px-2.5">
            <ArrowLeft className="h-4 w-4" strokeWidth={1.5} />
            หน้าแรก
          </Button>
        }
        onLogoClick={onGoLanding}
        onSelectGamePath={onSelectGamePath}
        onBrowseGame={onBrowseGame}
        onOpenModsFolder={onOpenModsFolder}
        onOpenUpdateDialog={onOpenUpdateDialog}
        onOpenSurvey={onOpenSurvey}
        onOpenReport={onOpenReport}
        onOpenAbout={onOpenAbout}
      />

      {/* Compact Stepper Bar */}
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-[var(--border-subtle)] bg-[var(--surface-panel)] px-[clamp(1.25rem,2.2dvw,2.5rem)] py-2.5">
        <nav aria-label="ขั้นตอนการตั้งค่า" className="flex items-center gap-1.5 overflow-x-auto whitespace-nowrap">
          {needsGameStep && (
            <>
              <button
                type="button"
                onClick={() => goToStep("game")}
                className={`rounded-[var(--radius-tag)] px-2.5 py-1 text-xs transition-colors cursor-pointer ${
                  step === "game"
                    ? "bg-[var(--accent-tint)] font-semibold text-[var(--accent-primary)]"
                    : "text-[var(--ink-muted)] hover:text-[var(--ink-primary)]"
                }`}
              >
                0. เกม
              </button>
              <span aria-hidden="true" className="text-xs text-[var(--border-strong)]">
                ›
              </span>
            </>
          )}

          {CORE_WIZARD_STEPS.map((s, idx) => {
            const stepPos = steps.indexOf(s.id);
            const isCurrent = step === s.id;
            const isDone = stepPos < currentStepIdx;
            const disabledStep = needsGameStep && !currentGame?.supported;
            return (
              <div key={s.id} className="inline-flex items-center gap-1.5">
                <button
                  type="button"
                  disabled={disabledStep}
                  onClick={() => goToStep(s.id)}
                  className={`inline-flex items-center gap-1.5 rounded-[var(--radius-tag)] px-2.5 py-1 text-xs transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed ${
                    isCurrent
                      ? "bg-[var(--accent-tint)] font-semibold text-[var(--accent-primary)]"
                      : isDone
                      ? "text-[var(--ink-primary)] hover:bg-[var(--surface-elevated)]"
                      : "text-[var(--ink-muted)] hover:text-[var(--ink-secondary)]"
                  }`}
                >
                  <span
                    className={`inline-flex h-4 w-4 items-center justify-center rounded-full font-mono text-[11px] ${
                      isCurrent
                        ? "bg-[var(--accent-primary)] font-bold text-[var(--accent-ink)]"
                        : isDone
                        ? "bg-[var(--status-ok)]/20 text-[var(--status-ok)]"
                        : "bg-[var(--surface-elevated)] text-[var(--ink-muted)]"
                    }`}
                  >
                    {isDone ? "✓" : s.number}
                  </span>
                  <span>{s.shortLabel}</span>
                </button>
                {idx < CORE_WIZARD_STEPS.length - 1 && (
                  <span aria-hidden="true" className="text-xs text-[var(--border-strong)]">
                    ›
                  </span>
                )}
              </div>
            );
          })}
        </nav>

        {step !== "summary" && currentGame?.supported && (
          <Button
            size="sm"
            variant="secondary"
            disabled={busy}
            onClick={() => goToStep("summary")}
            className="shrink-0 border-[var(--accent-primary)]/40 text-[var(--accent-primary)]"
          >
            <FastForward className="h-3.5 w-3.5" strokeWidth={1.6} />
            ข้ามไปติดตั้งเลย
          </Button>
        )}
      </div>

      {/* Main Wizard Canvas */}
      <main className="min-h-0 flex-1 overflow-y-auto px-[clamp(1.25rem,2.5dvw,2.75rem)] py-[clamp(1.25rem,2dvh,2rem)]">
        {lastError && (
          <div className="tw-container mb-4">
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

        {/* STEP 0: Conditional Game Folder Selection */}
        {step === "game" && (
          <div className="tw-screen-enter tw-container-narrow space-y-4">
            <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
              เลือกโฟลเดอร์เกม The Witcher 3
            </h1>

            {currentGame && !currentGame.supported && currentGame.edition === "xbox_unsupported" && (
              <Banner tone="bad" title="ไม่รองรับตัวเกมจากแอป Xbox / Microsoft Store">
                ตัวเกมเวอร์ชัน Xbox App ไม่โหลดม็อดจากโฟลเดอร์ mods ภายนอก กรุณาใช้ตัวเกมจาก Steam, GOG หรือ Epic Games
              </Banner>
            )}

            {currentGame && !currentGame.supported && currentGame.edition !== "xbox_unsupported" && (
              <Banner tone="bad" title="โฟลเดอร์เกมนี้ยังไม่รองรับ">
                {currentGame.label} — กรุณาเลือกโฟลเดอร์เกม The Witcher 3 Remastered (5.x)
              </Banner>
            )}

            {games.length > 0 && (
              <Panel title="โฟลเดอร์ที่ตรวจพบในเครื่อง">
                <div className="space-y-2">
                  {games.map((g) => (
                    <button
                      key={g.path}
                      type="button"
                      onClick={() => onSelectGamePath(g.path)}
                      className="flex w-full items-center justify-between gap-3 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-3.5 py-2.5 text-left transition-colors hover:border-[var(--border-strong)] hover:bg-[var(--surface-hover)] cursor-pointer"
                    >
                      <div className="min-w-0">
                        <div className="text-sm font-medium text-[var(--ink-primary)]">
                          {g.store ? `${g.store} — ${g.label}` : g.label}
                        </div>
                        <div className="truncate font-mono text-xs text-[var(--ink-muted)]">
                          {g.path}
                        </div>
                      </div>
                      <Badge tone={g.supported ? "ok" : "bad"}>
                        {g.supported ? `v${g.version || "5.x"}` : g.edition}
                      </Badge>
                    </button>
                  ))}
                </div>
              </Panel>
            )}

            <div className="relative overflow-hidden rounded-[var(--radius-panel)] border border-[var(--border-strong)] bg-[var(--surface-panel)] p-6">
              {(() => {
                const art = resolveWizardArt("step0_game", fontsMeta, previewAssets);
                return art.src ? (
                  <img
                    src={art.src}
                    alt=""
                    aria-hidden="true"
                    className="tw-choice-card-bg"
                    style={{ objectPosition: art.objectPosition }}
                  />
                ) : null;
              })()}
              <div className="tw-hero-scrim-side" aria-hidden="true" />
              <div className="relative z-10 flex flex-wrap items-center justify-between gap-4">
                <div>
                  <div className="text-panel font-semibold text-[var(--ink-primary)]">
                    Steam · GOG · Epic Games
                  </div>
                  <div className="mt-1 text-xs text-[var(--ink-secondary)]">
                    จำเป็นต้องระบุโฟลเดอร์เกมทั้งกรณีติดตั้งตรงและสร้างไฟล์ .zip
                  </div>
                </div>
                <Button variant="primary" size="md" onClick={onBrowseGame}>
                  <FolderSearch className="h-4 w-4" strokeWidth={1.5} />
                  เลือกโฟลเดอร์เกม...
                </Button>
              </div>
            </div>
          </div>
        )}

        {/* STEP 1: Subtitle Mode (Most Important) */}
        {step === "subtitle_mode" && (
          <div className="tw-screen-enter tw-container space-y-5">
            <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
              เลือกรูปแบบซับไตเติล
            </h1>

            <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
              <ImageChoiceCard
                art={resolveWizardArt("step1_thai", fontsMeta, previewAssets)}
                badge="แนะนำ"
                selected={options.mode === "thai"}
                title="ไทยอย่างเดียว"
                subtitle="จอโล่ง อ่านสบาย"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                previewSlot={
                  <div className="tw-sub-stroke text-sm font-medium text-[var(--ink-primary)]">
                    <span style={{ color: options.speaker_color_geralt }} className="font-semibold">
                      เกรอลท์:
                    </span>{" "}
                    ข้ามาตามหาคนคนหนึ่ง...
                  </div>
                }
                onClick={() => {
                  onUpdateOptions({ mode: "thai" });
                  goToStep("proper_names");
                }}
              />

              <ImageChoiceCard
                art={resolveWizardArt("step1_double_th", fontsMeta, previewAssets)}
                selected={options.mode === "double" && options.thai_first}
                title="2 ภาษา (ไทยบน)"
                subtitle="มีอังกฤษล่างไว้เทียบ"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                previewSlot={
                  <div className="space-y-0.5">
                    <div className="tw-sub-stroke text-sm font-medium text-[var(--ink-primary)]">
                      <span style={{ color: options.speaker_color_other }} className="font-semibold">
                        กอนเตอร์:
                      </span>{" "}
                      โชคชะตาพาเรามาพบกัน
                    </div>
                    <div className="tw-sub-stroke text-xs text-[var(--ink-secondary)]">
                      Destiny brings us together.
                    </div>
                  </div>
                }
                onClick={() => {
                  onUpdateOptions({ mode: "double", thai_first: true });
                  goToStep("proper_names");
                }}
              />

              <ImageChoiceCard
                art={resolveWizardArt("step1_double_en", fontsMeta, previewAssets)}
                selected={options.mode === "double" && !options.thai_first}
                title="2 ภาษา (อังกฤษบน)"
                subtitle="เน้นฝึกภาษาอังกฤษ"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                previewSlot={
                  <div className="space-y-0.5">
                    <div className="tw-sub-stroke text-sm font-medium text-[var(--ink-primary)]">
                      <span style={{ color: options.speaker_color_geralt }} className="font-semibold">
                        Geralt:
                      </span>{" "}
                      Wind&apos;s howling.
                    </div>
                    <div className="tw-sub-stroke text-xs text-[var(--ink-secondary)]">
                      ลมแรงชะมัด
                    </div>
                  </div>
                }
                onClick={() => {
                  onUpdateOptions({ mode: "double", thai_first: false });
                  goToStep("proper_names");
                }}
              />
            </div>
          </div>
        )}

        {/* STEP 2: Proper Names */}
        {step === "proper_names" && (
          <div className="tw-screen-enter tw-container space-y-5">
            <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
              ชื่อตัวละคร เมือง และมอนสเตอร์
            </h1>

            <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
              {(
                [
                  {
                    preset: "double" as ProperNamePreset,
                    slot: "step2_names_double" as const,
                    badge: "แนะนำ",
                    sample: "Griffin (กริฟฟิน)",
                    title: "2 ภาษา",
                    subtitle: "อังกฤษ (ไทย) + แปลชื่อในประโยค",
                  },
                  {
                    preset: "thai" as ProperNamePreset,
                    slot: "step2_names_thai" as const,
                    badge: undefined,
                    sample: "กริฟฟิน · ไวท์ออร์ชาร์ด",
                    title: "ไทยล้วน",
                    subtitle: "แปลทุกชื่อเป็นภาษาไทย",
                  },
                  {
                    preset: "english" as ProperNamePreset,
                    slot: "step2_names_en" as const,
                    badge: undefined,
                    sample: "Griffin · White Orchard",
                    title: "อังกฤษเดิม",
                    subtitle: "คงชื่อต้นฉบับทั้งหมด",
                  },
                ] as const
              ).map((card) => (
                <ImageChoiceCard
                  key={card.preset}
                  art={resolveWizardArt(card.slot, fontsMeta, previewAssets)}
                  badge={card.badge}
                  selected={currentNamePreset === card.preset}
                  title={card.title}
                  subtitle={card.subtitle}
                  minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                  previewSlot={
                    <span className="inline-block rounded-[var(--radius-control)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]/80 px-3 py-1.5 text-sm font-medium text-[var(--accent-primary)]">
                      {card.sample}
                    </span>
                  }
                  onClick={() => {
                    onUpdateOptions(applyProperNamePreset(options, card.preset));
                    goToStep("font");
                  }}
                />
              ))}
            </div>
          </div>
        )}

        {/* STEP 3: Font (Optional 2-Card Gate -> Live Real-Font Preview Sub-view) */}
        {step === "font" && !subMode.font && (
          <div className="tw-screen-enter tw-container-narrow space-y-5">
            <div className="flex items-center gap-2.5">
              <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
                ต้องการเปลี่ยนฟอนต์ไหม?
              </h1>
              <Badge tone="neutral">ข้ามได้</Badge>
            </div>

            <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
              <ImageChoiceCard
                art={resolveWizardArt("step3_font_default", fontsMeta, previewAssets)}
                badge="ข้าม · แนะนำ"
                title="ใช้ CS PraKas"
                subtitle="อ่านชัดทั้งซับและเมนู"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                trailing={
                  <ArrowRight className="h-5 w-5 text-[var(--accent-primary)] transition-transform group-hover:translate-x-1" strokeWidth={1.7} />
                }
                onClick={() => {
                  onUpdateOptions(applySingleFont("CSPraKas"));
                  goToStep("subtitle_style");
                }}
              />

              <ImageChoiceCard
                art={resolveWizardArt("step3_font_custom", fontsMeta, previewAssets)}
                title="เลือกฟอนต์เอง"
                subtitle="3 ชุดผสม · 6 ฟอนต์เดี่ยว"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                trailing={
                  <ArrowRight className="h-5 w-5 text-[var(--ink-primary)] transition-all group-hover:translate-x-1 group-hover:text-[var(--accent-primary)]" strokeWidth={1.7} />
                }
                onClick={() => setSubMode((prev) => ({ ...prev, font: true }))}
              />
            </div>
          </div>
        )}

        {step === "font" && subMode.font && (
          <div className="tw-screen-enter tw-container-narrow space-y-4">
            <div className="flex items-center justify-between gap-2">
              <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
                เลือกฟอนต์ภาษาไทย
              </h1>
              <Button
                size="sm"
                variant="ghost"
                onClick={() => setSubMode((prev) => ({ ...prev, font: false }))}
              >
                <ArrowLeft className="h-4 w-4" strokeWidth={1.5} />
                กลับ
              </Button>
            </div>

            {/* Live Real-Font Preview Canvas (assets/fonts/*.bundle glyph contours) */}
            <div className="overflow-hidden rounded-[var(--radius-panel)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]">
              <div className="relative">
                <canvas ref={fontCanvasRef} className="block h-[clamp(8.5rem,15dvh,13rem)] w-full" />
                <div className="absolute right-2.5 top-2.5 inline-flex rounded-[var(--radius-control)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]/80 p-0.5 text-xs">
                  {(
                    [
                      ["dialog", "ซับสนทนา"],
                      ["title", "หัวข้อ/เควส"],
                      ["book", "หนังสือ"],
                    ] as const
                  ).map(([slotKey, label]) => (
                    <button
                      key={slotKey}
                      type="button"
                      onClick={() => setFontPreviewSlot(slotKey)}
                      className={`rounded-[var(--radius-tag)] px-2.5 py-1 transition-colors cursor-pointer ${
                        fontPreviewSlot === slotKey
                          ? "bg-[var(--accent-primary)] font-semibold text-[var(--accent-ink)]"
                          : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                      }`}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
              <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border-subtle)] bg-[var(--surface-panel)] px-4 py-2 text-xs">
                <span className="text-[var(--ink-secondary)]">
                  กำลังแสดงฟอนต์:{" "}
                  <strong className="font-semibold text-[var(--accent-primary)]">
                    {activeFontLabel}
                  </strong>
                </span>
                <span className="text-[var(--ink-muted)]">
                  {activePreviewAtlas && Object.keys(activePreviewAtlas.glyphs).length > 0
                    ? `เส้นฟอนต์จริงจากเกม (${activePreviewAtlas.name})`
                    : "ตัวอย่างฟอนต์"}
                </span>
              </div>
            </div>

            {/* 3 Font Mix Presets */}
            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-3">
              {FONT_MIX_PRESETS.map((preset) => {
                const active = matchesFontMixPreset(options, preset);
                return (
                  <button
                    key={preset.id}
                    type="button"
                    disabled={busy}
                    onClick={() => {
                      const patch = applyFontPreset(preset.id);
                      if (patch) onUpdateOptions(patch);
                    }}
                    className={`rounded-[var(--radius-panel)] border p-3.5 text-left transition-colors cursor-pointer ${
                      active
                        ? "border-[var(--accent-primary)] bg-[var(--accent-tint)] [box-shadow:var(--highlight-top)]"
                        : "border-[var(--border-subtle)] bg-[var(--surface-panel)] hover:border-[var(--border-strong)]"
                    }`}
                  >
                    <div className="text-sm font-semibold text-[var(--ink-primary)]">
                      {preset.label}
                    </div>
                    <div className="mt-0.5 text-xs text-[var(--ink-muted)]">
                      {preset.description}
                    </div>
                  </button>
                );
              })}
            </div>

            {/* 6 Single Fonts */}
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 md:grid-cols-6">
              {fonts.map((f) => {
                const active = !options.mix_fonts && options.font === f.key;
                return (
                  <button
                    key={f.key}
                    type="button"
                    disabled={busy}
                    onClick={() => onUpdateOptions(applySingleFont(f.key))}
                    className={`rounded-[var(--radius-control)] border px-3 py-2.5 text-center text-xs font-medium transition-colors cursor-pointer ${
                      active
                        ? "border-[var(--accent-primary)] bg-[var(--accent-tint)] text-[var(--accent-primary)]"
                        : "border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-primary)] hover:border-[var(--border-strong)]"
                    }`}
                  >
                    {f.label}
                  </button>
                );
              })}
            </div>

            <div className="flex justify-end pt-1">
              <Button variant="primary" size="md" onClick={() => goToStep("subtitle_style")}>
                ถัดไป
                <ArrowRight className="h-4 w-4" strokeWidth={1.6} />
              </Button>
            </div>
          </div>
        )}

        {/* STEP 4: Subtitle Style (Optional 2-Card Gate -> Compact Sub-view) */}
        {step === "subtitle_style" && !subMode.style && (
          <div className="tw-screen-enter tw-container-narrow space-y-5">
            <div className="flex items-center gap-2.5">
              <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
                ต้องการปรับขนาดและสีซับไหม?
              </h1>
              <Badge tone="neutral">ข้ามได้</Badge>
            </div>

            <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
              <ImageChoiceCard
                art={resolveWizardArt("step4_style_default", fontsMeta, previewAssets)}
                badge="ข้าม · แนะนำ"
                title="ใช้ค่าแนะนำ"
                subtitle="ขนาด 28px · แยกสีผู้พูด"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                previewSlot={
                  <div className="tw-sub-stroke text-sm font-medium text-[var(--ink-primary)]">
                    <span style={{ color: DEFAULT_SUBTITLE_STYLE_OPTIONS.speaker_color_geralt }} className="font-semibold">
                      เกรอลท์:
                    </span>{" "}
                    เราต้องออกเดินทางก่อนค่ำ
                  </div>
                }
                trailing={
                  <ArrowRight className="h-5 w-5 text-[var(--accent-primary)] transition-transform group-hover:translate-x-1" strokeWidth={1.7} />
                }
                onClick={() => {
                  onUpdateOptions({
                    subtitle_style: true,
                    size1: DEFAULT_SUBTITLE_STYLE_OPTIONS.size1,
                    size2: DEFAULT_SUBTITLE_STYLE_OPTIONS.size2,
                    speaker_colors: true,
                  });
                  goToStep("hud_extras");
                }}
              />

              <ImageChoiceCard
                art={resolveWizardArt("step4_style_custom", fontsMeta, previewAssets)}
                title="ปรับเอง / ปิดสไตล์ซับ"
                subtitle="ขนาดซับ · สีผู้พูด · เลี่ยงชนม็อด HUD"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                trailing={
                  <ArrowRight className="h-5 w-5 text-[var(--ink-primary)] transition-all group-hover:translate-x-1 group-hover:text-[var(--accent-primary)]" strokeWidth={1.7} />
                }
                onClick={() => setSubMode((prev) => ({ ...prev, style: true }))}
              />
            </div>
          </div>
        )}

        {step === "subtitle_style" && subMode.style && (
          <div className="tw-screen-enter tw-container-narrow space-y-4">
            <div className="flex items-center justify-between gap-2">
              <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
                ปรับขนาดและสีซับ
              </h1>
              <Button
                size="sm"
                variant="ghost"
                onClick={() => setSubMode((prev) => ({ ...prev, style: false }))}
              >
                <ArrowLeft className="h-4 w-4" strokeWidth={1.5} />
                กลับ
              </Button>
            </div>

            <div className="overflow-hidden rounded-[var(--radius-panel)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]">
              <canvas ref={styleCanvasRef} className="block h-[clamp(7.5rem,13dvh,11rem)] w-full" />
            </div>

            <Panel>
              <div className="space-y-4">
                <Switch
                  checked={options.subtitle_style}
                  disabled={busy}
                  onChange={(v) => onUpdateOptions({ subtitle_style: v })}
                  label="เปิดปรับสี ขนาด และตำแหน่งซับ"
                  description="ปิดหากใช้ร่วมกับม็อดอื่นที่แก้ไฟล์ HUD script เดียวกัน"
                />

                {options.subtitle_style && (
                  <div className="space-y-4 border-t border-[var(--border-subtle)] pt-3.5">
                    <Slider
                      label={options.mode === "double" ? "ขนาดบรรทัดที่ 1" : "ขนาดข้อความซับ"}
                      min={16}
                      max={48}
                      unit=" px"
                      value={options.size1}
                      disabled={busy}
                      onChange={(v) => onUpdateOptions({ size1: v })}
                    />

                    {options.mode === "double" && (
                      <Slider
                        label="ขนาดบรรทัดที่ 2"
                        min={16}
                        max={48}
                        unit=" px"
                        value={options.size2}
                        disabled={busy}
                        onChange={(v) => onUpdateOptions({ size2: v })}
                      />
                    )}

                    <div className="border-t border-[var(--border-subtle)] pt-3">
                      <Switch
                        checked={options.speaker_colors}
                        disabled={busy}
                        onChange={(v) => onUpdateOptions({ speaker_colors: v })}
                        label="แยกสีชื่อผู้พูดตามตัวละคร (เกรอลท์ / ซิริ / อื่นๆ)"
                      />
                    </div>
                  </div>
                )}
              </div>
            </Panel>

            <div className="flex justify-end">
              <Button variant="primary" size="md" onClick={() => goToStep("hud_extras")}>
                ถัดไป
                <ArrowRight className="h-4 w-4" strokeWidth={1.6} />
              </Button>
            </div>
          </div>
        )}

        {/* STEP 5: HUD & Extras (Optional 2-Card Gate -> Sub-view) */}
        {step === "hud_extras" && !subMode.hud && (
          <div className="tw-screen-enter tw-container-narrow space-y-5">
            <div className="flex items-center gap-2.5">
              <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
                ต้องการขยับตำแหน่ง HUD หรือปรับส่วนเสริมไหม?
              </h1>
              <Badge tone="neutral">ข้ามได้</Badge>
            </div>

            <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
              <ImageChoiceCard
                art={resolveWizardArt("step5_hud_default", fontsMeta, previewAssets)}
                badge="ข้าม · แนะนำ"
                title="ใช้ค่ามาตรฐาน"
                subtitle={`HUD เดิม · Storybook${detectedCompat.length > 0 ? " · แพตช์ใช้ร่วม" : ""}`}
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                trailing={
                  <ArrowRight className="h-5 w-5 text-[var(--accent-primary)] transition-transform group-hover:translate-x-1" strokeWidth={1.7} />
                }
                onClick={() => {
                  onUpdateOptions({
                    sub_x: 0,
                    sub_y: 0,
                    sub_width: 100,
                    dialog_x: 0,
                    dialog_y: 0,
                    choice_x: 0,
                    choice_y: 0,
                    choice_scale: 100,
                    storybook: true,
                  });
                  goToStep("summary");
                }}
              />

              <ImageChoiceCard
                art={resolveWizardArt("step5_hud_custom", fontsMeta, previewAssets)}
                title="ปรับตำแหน่ง HUD เอง"
                subtitle="ลากตำแหน่งซับ · Storybook · แพตช์ใช้ร่วม"
                minHeightClass="min-h-[clamp(18.5rem,38dvh,28rem)]"
                trailing={
                  <ArrowRight className="h-5 w-5 text-[var(--ink-primary)] transition-all group-hover:translate-x-1 group-hover:text-[var(--accent-primary)]" strokeWidth={1.7} />
                }
                onClick={() => setSubMode((prev) => ({ ...prev, hud: true }))}
              />
            </div>
          </div>
        )}

        {step === "hud_extras" && subMode.hud && (
          <div className="tw-screen-enter tw-container-studio space-y-4">
            <div className="flex items-center justify-between gap-2">
              <h1 className="m-0 text-lg font-semibold text-[var(--ink-primary)]">
                ตำแหน่ง HUD และส่วนเสริม
              </h1>
              <div className="flex items-center gap-2">
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={() => setSubMode((prev) => ({ ...prev, hud: false }))}
                >
                  <ArrowLeft className="h-4 w-4" strokeWidth={1.5} />
                  กลับ
                </Button>
                <Button size="sm" variant="primary" onClick={() => goToStep("summary")}>
                  ไปหน้าสรุป
                  <ArrowRight className="h-4 w-4" strokeWidth={1.6} />
                </Button>
              </div>
            </div>

            <Panel>
              <div className="space-y-3">
                <Switch
                  checked={options.storybook}
                  disabled={busy}
                  onChange={(v) => onUpdateOptions({ storybook: v })}
                  label="ซับคัตซีน Storybook ภาษาไทย"
                />
                {detectedCompat.map((cs) => {
                  const mod = compatMods.find((m) => m.key === cs.key);
                  const enabled = options.compat.includes(cs.key);
                  return (
                    <div
                      key={cs.key}
                      className="border-t border-[var(--border-subtle)] pt-3"
                    >
                      <Switch
                        checked={enabled}
                        disabled={busy}
                        onChange={(v) => toggleCompat(cs.key, v)}
                        label={`แพตช์ใช้ร่วม ${mod?.label ?? cs.label}`}
                        description={cs.shortText}
                      />
                    </div>
                  );
                })}
              </div>
            </Panel>

            <HudLayoutScreen
              options={options}
              fontsMeta={fontsMeta}
              fontAtlas={fontAtlas}
              embedded
              onUpdateOptions={onUpdateOptions}
            />
          </div>
        )}

        {/* STEP 6: SUMMARY + LANGUAGE SLOT + HERO INSTALL & ZIP PAIR */}
        {step === "summary" && (
          <div className="tw-screen-enter tw-container space-y-4">
            {/* Compact 1-Row Language Slot Selector (Turkish vs English) */}
            <LanguageSlotSelector
              slot={options.slot}
              disabled={busy}
              onChange={(slot) => onUpdateOptions({ slot })}
            />

            {/* Hero Action Banner */}
            <div className="relative overflow-hidden rounded-[var(--radius-panel)] border border-[var(--border-strong)] bg-[var(--surface-panel)] p-6 sm:p-7">
              {(() => {
                const art = resolveWizardArt("summary_hero", fontsMeta, previewAssets);
                return art.src ? (
                  <img
                    src={art.src}
                    alt=""
                    aria-hidden="true"
                    className="tw-choice-card-bg"
                    style={{ objectPosition: art.objectPosition }}
                  />
                ) : null;
              })()}
              <div className="tw-hero-scrim-side" aria-hidden="true" />

              <div className="relative z-10 flex flex-wrap items-center justify-between gap-5">
                <div>
                  <h1 className="m-0 text-lg sm:text-2xl font-semibold text-[var(--ink-primary)]">
                    พร้อมติดตั้งแล้ว
                  </h1>
                  <div className="mt-1 text-xs text-[var(--ink-secondary)]">
                    {currentGame?.supported
                      ? `${currentGame.store ? `${currentGame.store} · ` : ""}Remastered v${currentGame.version || "5.x"}`
                      : "กรุณาเลือกโฟลเดอร์เกมก่อน"}
                  </div>
                </div>

                <div className="flex flex-wrap items-center gap-2.5">
                  <Button
                    size="lg"
                    variant="primary"
                    disabled={busy || !currentGame?.supported}
                    onClick={onInstall}
                  >
                    {busy ? (
                      <>
                        <Loader2 className="h-4 w-4 animate-spin" strokeWidth={1.6} />
                        กำลังดำเนินการ...
                      </>
                    ) : (
                      <>
                        <Download className="h-4 w-4" strokeWidth={1.7} />
                        {primaryInstallLabel}
                      </>
                    )}
                  </Button>

                  <Button
                    size="lg"
                    variant="secondary"
                    disabled={busy || !currentGame?.supported}
                    onClick={onExportZip}
                    className="border-[var(--accent-primary)]/45"
                  >
                    <Archive className="h-4 w-4" strokeWidth={1.6} />
                    สร้างไฟล์ .zip
                  </Button>

                  <PopoverMenu
                    align="end"
                    placement="top"
                    widthClass="w-60"
                    triggerAriaLabel="ตัวเลือกเพิ่มเติม"
                    triggerTitle="ตัวเลือกเพิ่มเติม"
                    triggerClassName="inline-flex h-11 w-11 items-center justify-center rounded-[var(--radius-control)] border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[var(--ink-secondary)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--ink-primary)] cursor-pointer"
                    trigger={<MoreHorizontal className="h-4 w-4" strokeWidth={1.6} />}
                    items={overflowItems}
                  />
                </div>
              </div>
            </div>

            {/* Compact Clickable Summary Chips */}
            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
              {summaryItems.map((item) => (
                <button
                  key={item.stepId}
                  type="button"
                  onClick={() => goToStep(item.stepId, item.stepId === "font" || item.stepId === "subtitle_style" || item.stepId === "hud_extras")}
                  className="group flex items-center justify-between gap-2 rounded-[var(--radius-panel)] border border-[var(--border-subtle)] bg-[var(--surface-panel)] px-4 py-3 text-left transition-colors hover:border-[var(--border-strong)] hover:bg-[var(--surface-elevated)] cursor-pointer"
                >
                  <div className="min-w-0">
                    <div className="text-xs text-[var(--ink-muted)]">{item.label}</div>
                    <div className="mt-0.5 truncate text-sm font-medium text-[var(--ink-primary)]">
                      {item.value}
                    </div>
                  </div>
                  <span className="shrink-0 text-xs text-[var(--ink-muted)] group-hover:text-[var(--accent-primary)]">
                    แก้
                  </span>
                </button>
              ))}

              <button
                type="button"
                onClick={onEnterAdvance}
                className="flex items-center justify-between gap-2 rounded-[var(--radius-panel)] border border-dashed border-[var(--border-strong)] bg-[var(--surface-sunken)] px-4 py-3 text-left transition-colors hover:border-[var(--accent-primary)]/60 cursor-pointer"
              >
                <span className="text-xs font-medium text-[var(--ink-secondary)]">
                  ปรับละเอียดเพิ่มในโหมดขั้นสูง
                </span>
                <ArrowRight className="h-4 w-4 shrink-0 text-[var(--accent-primary)]" strokeWidth={1.6} />
              </button>
            </div>
          </div>
        )}
      </main>

      {/* Footer: Operation progress if busy, otherwise minimal Back / Next */}
      {busy ? (
        <OperationFooterBar
          progress={progress}
          statusMessage={statusMessage}
          onCancel={onCancel}
        />
      ) : (
        <footer className="flex shrink-0 items-center justify-between border-t border-[var(--border-subtle)] bg-[var(--surface-sunken)] px-[clamp(1.25rem,2.2dvw,2.5rem)] py-2.5">
          <Button variant="ghost" size="sm" onClick={goBack}>
            <ArrowLeft className="h-4 w-4" strokeWidth={1.5} />
            {currentStepIdx === 0 && !subMode.font && !subMode.style && !subMode.hud
              ? "หน้าแรก"
              : "ย้อนกลับ"}
          </Button>
          {step !== "summary" && step !== "game" ? (
            <Button variant="ghost" size="sm" onClick={goNext}>
              ถัดไป
              <ArrowRight className="h-4 w-4" strokeWidth={1.5} />
            </Button>
          ) : (
            <span />
          )}
        </footer>
      )}
    </div>
  );
}
