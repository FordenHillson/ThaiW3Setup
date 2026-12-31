import { AlertTriangle, ChevronRight, Puzzle } from "lucide-react";
import { Button, Dialog } from "../design/primitives";
import type { InstallPrecheck } from "../lib/types";

export type PrecheckMode = "install" | "export-folder" | "export-zip";

interface Props {
  open: boolean;
  mode: PrecheckMode;
  precheck: InstallPrecheck;
  onConfirmWithPatch: () => void;
  onSkipPatch: () => void;
  onClose: () => void;
}

export function InstallPrecheckDialog({
  open,
  mode,
  precheck,
  onConfirmWithPatch,
  onSkipPatch,
  onClose,
}: Props) {
  const autoMods = precheck.autoPatchMods;
  const hasAutoPatch = autoMods.length > 0;
  const compatConflictKeys = Object.keys(precheck.compatConflicts);

  const conflictLines: string[] = [];
  if (precheck.legacyMods.length > 0) {
    conflictLines.push(`ลบม็อดไทยเก่า (${precheck.legacyMods.join(", ")})`);
  }
  if (precheck.renamedMods.length > 0) {
    conflictLines.push(`ลบโฟลเดอร์ที่ถูกเปลี่ยนชื่อ (${precheck.renamedMods.join(", ")})`);
  }
  if (precheck.foreignMods.length > 0) {
    conflictLines.push(`ย้ายม็อดไทยเดิม (${precheck.foreignMods.join(", ")}) ออกอัตโนมัติ`);
  }
  if (compatConflictKeys.length > 0) {
    conflictLines.push(`เขียนทับแพตช์เดิม (${compatConflictKeys.join(", ")})`);
  }

  const hasConflicts = conflictLines.length > 0;
  const isExport = mode !== "install";
  const exportKind = mode === "export-zip" ? ".zip" : "โฟลเดอร์";

  const firstModName = autoMods.length === 1 ? autoMods[0].label.replace(" - UI HUD", "") : "ม็อด UI เสริม";

  let title = "พบม็อดที่ต้องจัดการก่อนติดตั้ง";
  let body = "โปรแกรมจะจัดการรายการด้านล่างให้อัตโนมัติ";
  let primaryLabel = "จัดการและติดตั้งต่อ";

  if (hasAutoPatch && isExport) {
    title = `รวมแพตช์ ${firstModName} ด้วยไหม?`;
    body = `ตรวจพบ ${firstModName} ในเครื่อง สามารถรวมแพตช์ลงในไฟล์ ${exportKind} ให้พร้อมใช้ได้เลย`;
    primaryLabel = `สร้าง ${exportKind} พร้อมแพตช์`;
  } else if (hasAutoPatch && !hasConflicts) {
    title = `พบม็อด ${firstModName}`;
    body = "โปรแกรมจะสร้างแพตช์ภาษาไทยให้พร้อมกัน เพื่อไม่ให้ฟอนต์ทับกัน";
    primaryLabel = "ติดตั้งพร้อมแพตช์";
  } else if (hasAutoPatch && hasConflicts) {
    title = "พบม็อดที่ต้องจัดการก่อนติดตั้ง";
    body = "โปรแกรมจะสร้างแพตช์และจัดการรายการด้านล่างให้อัตโนมัติ";
    primaryLabel = "จัดการและติดตั้งพร้อมแพตช์";
  }

  const totalPatchable = autoMods.reduce((sum, m) => sum + m.parts.length, 0);
  const totalIgnored = autoMods.reduce((sum, m) => sum + m.ignoredParts.length, 0);
  const detailSummary =
    totalIgnored > 0
      ? `ดูรายละเอียด (แพตช์ ${totalPatchable} ส่วน · ข้าม ${totalIgnored} ส่วน)`
      : `ดูรายละเอียด (แพตช์ ${totalPatchable} ส่วน)`;

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title={title}
      maxWidth="min(480px, calc(100vw - 32px))"
      footer={
        <div className="flex w-full flex-col-reverse gap-2 sm:flex-row sm:items-center sm:justify-end">
          {hasAutoPatch ? (
            <Button
              size="md"
              variant="secondary"
              onClick={() => {
                onClose();
                onSkipPatch();
              }}
            >
              {isExport ? "เฉพาะภาษาไทย" : "ข้ามแพตช์"}
            </Button>
          ) : (
            <Button size="md" variant="secondary" onClick={onClose}>
              ยกเลิก
            </Button>
          )}
          <Button
            size="md"
            variant="primary"
            autoFocus
            onClick={() => {
              onClose();
              onConfirmWithPatch();
            }}
          >
            {primaryLabel}
          </Button>
        </div>
      }
    >
      <div className="space-y-4">
        <div className="flex items-start gap-3">
          {hasAutoPatch && (
            <div
              aria-hidden="true"
              className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[var(--radius-control)] border border-[var(--accent-primary)]/30 bg-[var(--accent-tint)] text-[var(--accent-primary)]"
            >
              <Puzzle className="h-4 w-4" strokeWidth={1.75} />
            </div>
          )}
          <p className="m-0 text-sm leading-relaxed text-[var(--ink-secondary)]">{body}</p>
        </div>

        {hasConflicts && (
          <div className="space-y-1.5 rounded-[var(--radius-control)] border border-[var(--status-warn)]/30 bg-[var(--status-warn)]/10 px-3.5 py-2.5">
            {conflictLines.map((line, i) => (
              <div
                key={i}
                className="flex items-start gap-2 text-xs text-[var(--ink-primary)]"
              >
                <AlertTriangle
                  aria-hidden="true"
                  className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[var(--status-warn)]"
                  strokeWidth={1.75}
                />
                <span>{line}</span>
              </div>
            ))}
          </div>
        )}

        {hasAutoPatch && (
          <details className="tw-details rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)]">
            <summary className="flex items-center gap-1.5 px-3.5 py-2 text-xs text-[var(--ink-muted)] hover:text-[var(--ink-secondary)]">
              <ChevronRight
                aria-hidden="true"
                className="tw-details-chevron h-3.5 w-3.5 shrink-0"
                strokeWidth={1.75}
              />
              <span>{detailSummary}</span>
            </summary>
            <div className="space-y-2 border-t border-[var(--border-subtle)] px-3.5 py-2.5 text-xs">
              {autoMods.map((m) => (
                <div key={m.key} className="space-y-1.5">
                  <div className="flex flex-wrap gap-1.5">
                    {m.parts.map((part) => (
                      <span
                        key={part}
                        className="rounded-[var(--radius-tag)] border border-[var(--accent-primary)]/30 bg-[var(--accent-tint)] px-2 py-0.5 font-mono text-xs text-[var(--accent-primary)]"
                      >
                        {part}
                      </span>
                    ))}
                  </div>
                  {m.ignoredParts.length > 0 && (
                    <div className="flex flex-wrap items-center gap-1.5 text-[var(--ink-muted)]">
                      <span>ไม่ต้องแพตช์:</span>
                      {m.ignoredParts.map((part) => (
                        <span
                          key={part}
                          className="rounded-[var(--radius-tag)] border border-[var(--border-subtle)] px-2 py-0.5 font-mono text-xs text-[var(--ink-muted)]"
                        >
                          {part}
                        </span>
                      ))}
                    </div>
                  )}
                  {m.hasExternalPatch && (
                    <div className="text-[var(--status-warn)]">
                      พบแพตช์เดิม ({m.patch}) — จะสร้างทับให้ตรงรุ่นล่าสุด
                    </div>
                  )}
                </div>
              ))}
            </div>
          </details>
        )}
      </div>
    </Dialog>
  );
}
