import { useState } from "react";
import { Archive, ChevronRight, ExternalLink, FolderArchive } from "lucide-react";
import { Badge, Banner, Button, Panel, Switch, type Tone } from "../design/primitives";
import { openExternalUrl, pickDirectory, pickFile } from "../lib/ipc";
import type { CompatModDto, InstallOptions, PatchStatusDto } from "../lib/types";

interface Props {
  options: InstallOptions;
  compatMods: CompatModDto[];
  compatStatuses: PatchStatusDto[];
  busy: boolean;
  onUpdateOptions: (patch: Partial<InstallOptions>) => void;
  onExportCompatZip: (key: string, outDir: string, source?: string) => void;
}

function toneOf(t: PatchStatusDto["tone"]): Tone {
  if (t === "Ok") return "ok";
  if (t === "Warn") return "warn";
  if (t === "Bad") return "bad";
  return "neutral";
}

export function CompatPatchesScreen({
  options,
  compatMods,
  compatStatuses,
  busy,
  onUpdateOptions,
  onExportCompatZip,
}: Props) {
  const [guideMode, setGuideMode] = useState<Record<string, "direct" | "manager">>({});

  const toggleCompat = (key: string, enabled: boolean) => {
    const next = enabled
      ? Array.from(new Set([...options.compat, key]))
      : options.compat.filter((k) => k !== key);
    onUpdateOptions({ compat: next });
  };

  const chooseSource = async (key: string) => {
    const file = await pickFile("เลือกไฟล์ zip ของ mod (หรือยกเลิกเพื่อเลือกโฟลเดอร์)", ["zip"]);
    if (file) {
      onUpdateOptions({ compat_sources: { ...options.compat_sources, [key]: file } });
      return;
    }
    const dir = await pickDirectory("เลือกโฟลเดอร์ของ mod");
    if (dir) {
      onUpdateOptions({ compat_sources: { ...options.compat_sources, [key]: dir } });
    }
  };

  const handleExportZip = async (key: string) => {
    const outDir = await pickDirectory("เลือกโฟลเดอร์สำหรับบันทึกไฟล์ zip แพตช์");
    if (!outDir) return;
    onExportCompatZip(key, outDir, options.compat_sources[key]);
  };

  return (
    <div className="mx-auto max-w-5xl space-y-5">
      <Banner tone="neutral" title="ใช้ร่วมกับม็อดปรับหน้าตาเกมอื่น (UI Mods)">
        แพตช์ใช้ร่วมช่วยแปลข้อความ ใส่อักษรไทยลงในฟอนต์ และจัดบรรทัดหน้าเมนูของม็อดอื่น เปิดสวิตช์เฉพาะม็อดที่คุณใช้งานแล้วกดติดตั้งหรืออัปเดต
      </Banner>

      {compatMods.map((mod) => {
        const status = compatStatuses.find((s) => s.key === mod.key);
        const enabled = options.compat.includes(mod.key);
        const mode = guideMode[mod.key] ?? "direct";
        const steps = mode === "manager" ? mod.managerSteps : mod.directSteps;
        const activeStep = mode === "manager" ? status?.activeManagerStep : status?.activeDirectStep;
        const sourcePath = options.compat_sources[mod.key] || "";
        const defaultExpanded =
          enabled || status?.tone === "Warn" || status?.tone === "Bad";

        return (
          <Panel
            key={mod.key}
            title={mod.label}
            subtitle={`โฟลเดอร์แพตช์: ${mod.patch} · ไฟล์ซิป: ${mod.zipName}`}
            actions={
              <>
                {status ? (
                  <Badge tone={toneOf(status.tone)} dot>
                    {status.shortText}
                  </Badge>
                ) : (
                  <Badge tone="neutral">ไม่พบในโฟลเดอร์เกม</Badge>
                )}
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={() => void openExternalUrl(mod.url)}
                  title="เปิดหน้า Nexus Mods"
                >
                  <ExternalLink className="h-4 w-4" strokeWidth={1.5} />
                  Nexus Mods
                </Button>
              </>
            }
          >
            <div className="space-y-3">
              <Switch
                checked={enabled}
                onChange={(v) => toggleCompat(mod.key, v)}
                label={`ติดตั้งแพตช์ ${mod.label} ไปพร้อมภาษาไทย`}
                description={status?.message || `ยังไม่ได้เปิดใช้งานแพตช์ ${mod.label}`}
              />

              <details
                open={defaultExpanded}
                className="tw-details rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)]"
              >
                <summary className="flex items-center justify-between gap-2 px-3.5 py-2.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]">
                  <span className="inline-flex items-center gap-2">
                    <ChevronRight className="tw-details-chevron h-4 w-4 text-[var(--ink-muted)]" strokeWidth={1.5} />
                    ไฟล์ต้นทาง · สร้าง zip และขั้นตอนการใช้งาน
                  </span>
                  <span className="text-xs font-normal text-[var(--ink-muted)]">
                    {sourcePath ? "เลือกไฟล์ต้นทางแล้ว" : "ใช้จากใน mods"}
                  </span>
                </summary>

                <div className="space-y-3 border-t border-[var(--border-subtle)] p-3.5">
                  <div className="flex flex-wrap items-center justify-between gap-2 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-3 py-2.5 text-[13px]">
                    <div className="min-w-0 truncate text-[var(--ink-secondary)]">
                      ไฟล์ต้นทาง:{" "}
                      <span className="font-mono text-xs text-[var(--ink-primary)]">
                        {sourcePath || "ใช้จากในโฟลเดอร์ mods โดยตรง"}
                      </span>
                    </div>
                    <div className="flex items-center gap-2 shrink-0">
                      <Button size="sm" variant="secondary" onClick={() => void chooseSource(mod.key)}>
                        <FolderArchive className="h-4 w-4" strokeWidth={1.5} />
                        เลือก zip/โฟลเดอร์...
                      </Button>
                      <Button
                        size="sm"
                        variant="secondary"
                        disabled={busy}
                        onClick={() => void handleExportZip(mod.key)}
                      >
                        <Archive className="h-4 w-4" strokeWidth={1.5} />
                        สร้าง {mod.zipName}
                      </Button>
                    </div>
                  </div>

                  <div>
                    <div className="mb-2 flex items-center justify-between gap-2">
                      <span className="text-[13px] font-medium text-[var(--ink-secondary)]">
                        ขั้นตอนการใช้งาน
                      </span>
                      <div className="inline-flex rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-panel)] p-0.5 text-xs">
                        <button
                          type="button"
                          onClick={() => setGuideMode({ ...guideMode, [mod.key]: "direct" })}
                          className={`rounded-[var(--radius-tag)] px-2.5 py-1 transition-colors duration-[var(--motion-fast)] cursor-pointer ${
                            mode === "direct"
                              ? "bg-[var(--surface-elevated)] text-[var(--ink-primary)] font-medium"
                              : "text-[var(--ink-muted)] hover:text-[var(--ink-primary)]"
                          }`}
                        >
                          ติดตั้งตรง
                        </button>
                        <button
                          type="button"
                          onClick={() => setGuideMode({ ...guideMode, [mod.key]: "manager" })}
                          className={`rounded-[var(--radius-tag)] px-2.5 py-1 transition-colors duration-[var(--motion-fast)] cursor-pointer ${
                            mode === "manager"
                              ? "bg-[var(--surface-elevated)] text-[var(--ink-primary)] font-medium"
                              : "text-[var(--ink-muted)] hover:text-[var(--ink-primary)]"
                          }`}
                        >
                          Mod Manager
                        </button>
                      </div>
                    </div>
                    <ol className="m-0 list-none space-y-1.5 p-0 text-[13px]">
                      {steps.map((s, idx) => {
                        const isActive = activeStep === idx;
                        return (
                          <li
                            key={idx}
                            className={`flex items-start gap-2 rounded-[var(--radius-tag)] px-2.5 py-1.5 transition-colors duration-[var(--motion-fast)] ${
                              isActive
                                ? "bg-[var(--accent-tint)] text-[var(--ink-primary)] font-medium"
                                : "text-[var(--ink-secondary)]"
                            }`}
                          >
                            <span className="font-mono text-xs text-[var(--ink-muted)]">{idx + 1}.</span>
                            <span>{s.text}</span>
                          </li>
                        );
                      })}
                    </ol>
                  </div>
                </div>
              </details>
            </div>
          </Panel>
        );
      })}
    </div>
  );
}
