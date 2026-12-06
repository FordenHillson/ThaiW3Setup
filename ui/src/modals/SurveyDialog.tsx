import { useEffect, useId, useState, type FormEvent } from "react";
import dlcSopBannerImg from "../assets/dlc_sop_banner.jpg";
import { Badge, Banner, Button, Dialog } from "../design/primitives";
import type { SurveyChoice, SurveyState } from "../lib/types";

interface Props {
  open: boolean;
  onClose: () => void;
  state: SurveyState | null;
  loading: boolean;
  submitting: boolean;
  error: string | null;
  onSubmit: (choice: SurveyChoice) => Promise<boolean>;
  onRefresh: () => Promise<unknown>;
  onClearError: () => void;
}

const OPTIONS: Array<{
  id: SurveyChoice;
  title: string;
  description: string;
}> = [
  {
    id: "community_manual",
    title: "คอมมูนิตี้ช่วยกันแปลเหมือนเดิม / รอแปลมือ",
    description: "เน้นสำนวนและอรรถรสครบถ้วนแบบภาษาไทย แม้จะต้องใช้เวลารอนานกว่า",
  },
  {
    id: "ai_day1",
    title: "เลือกการแปล AI เพื่อให้ได้เล่นใน Day 1",
    description: "เน้นความรวดเร็ว พร้อมเล่นตั้งแต่วันแรกที่ DLC ออก",
  },
];

export function SurveyDialog({
  open,
  onClose,
  state,
  loading,
  submitting,
  error,
  onSubmit,
  onRefresh,
  onClearError,
}: Props) {
  const formId = useId();
  const [selected, setSelected] = useState<SurveyChoice | null>(state?.myChoice ?? null);
  const [validationError, setValidationError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  useEffect(() => {
    if (open) {
      setSelected(state?.myChoice ?? null);
      setValidationError(null);
      setSavedNotice(null);
    }
  }, [open, state?.myChoice]);

  const configured = state?.configured ?? true;
  const isOpen = state?.isOpen ?? true;
  const myChoice = state?.myChoice ?? null;
  const counts = state?.counts ?? null;
  const canVote = Boolean(state && configured && isOpen && !submitting);
  const isDirty = Boolean(selected && selected !== myChoice);

  const handleSelect = (choice: SurveyChoice) => {
    if (!canVote) return;
    setSelected(choice);
    setValidationError(null);
    setSavedNotice(null);
    if (error) onClearError();
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!canVote) return;
    if (!selected) {
      setValidationError("กรุณาเลือกคำตอบ 1 ข้อก่อนส่ง");
      return;
    }
    const hadPreviousChoice = myChoice !== null;
    const ok = await onSubmit(selected);
    if (ok) {
      setValidationError(null);
      setSavedNotice(
        hadPreviousChoice
          ? "บันทึกคำตอบใหม่เรียบร้อยแล้ว"
          : "ส่งคำตอบเรียบร้อยแล้ว ขอบคุณที่ร่วมแสดงความคิดเห็น",
      );
    }
  };

  const footer = (() => {
    if (!state || !state.configured || !state.isOpen) {
      return (
        <Button type="button" variant="primary" onClick={onClose}>
          ปิดหน้าต่าง
        </Button>
      );
    }
    if (!myChoice) {
      return (
        <>
          <Button type="button" variant="ghost" onClick={onClose} disabled={submitting}>
            ข้ามไปก่อน
          </Button>
          <Button type="submit" form={formId} variant="primary" disabled={submitting}>
            {submitting ? "กำลังส่ง..." : "ส่งคำตอบ"}
          </Button>
        </>
      );
    }
    if (isDirty) {
      return (
        <>
          <Button type="button" variant="ghost" onClick={onClose} disabled={submitting}>
            ปิดหน้าต่าง
          </Button>
          <Button type="submit" form={formId} variant="primary" disabled={submitting}>
            {submitting ? "กำลังบันทึก..." : "บันทึกคำตอบใหม่"}
          </Button>
        </>
      );
    }
    return (
      <Button type="button" variant="primary" onClick={onClose}>
        ปิดหน้าต่าง
      </Button>
    );
  })();

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="แบบสอบถามแนวทางการแปล DLC Songs of the Past"
      subtitle="1 คำถามสั้น ๆ เพื่อช่วยทีมวางแผนการแปล (สามารถข้ามหรือเปลี่ยนคำตอบทีหลังได้)"
      maxWidth="min(680px, calc(100vw - 32px))"
      footer={footer}
    >
      <div className="space-y-4">
        <figure className="m-0 overflow-hidden rounded-[var(--radius-panel)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)]">
          <img
            src={dlcSopBannerImg}
            alt="The Witcher 3: Wild Hunt — Expansion Pack: Songs of the Past"
            className="block aspect-[2.15/1] w-full object-cover object-[50%_22%]"
          />
        </figure>

        <div className="space-y-2.5 text-helper leading-relaxed text-[var(--ink-secondary)]">
          <p className="m-0">
            สำหรับการมาถึงของ <strong className="font-medium text-[var(--ink-primary)]">DLC Songs of the Past</strong>{" "}
            ปัจจุบันเราสามารถใช้ AI แปลเนื้อหาในเกมให้พร้อมเล่นได้ภายใน 1 วัน แต่อาจขาดสำนวนและลูกเล่นภาษาไทยที่เป็นเอกลักษณ์
          </p>
          <p className="m-0">
            ในทางกลับกัน หากคอมมูนิตี้ช่วยกันแปลด้วยมือเหมือนเวอร์ชันก่อนหน้า จะต้องใช้เวลาในการ แปล → ขัดเกลา → ตรวจทาน
            เพื่อให้ได้อรรถรสครบถ้วนที่สุดก่อนปล่อยใช้งาน (โดยเราจะใส่ชื่อผู้ร่วมแปลไว้ในเครดิตเพื่อเป็นการขอบคุณเช่นเคย)
          </p>
          <p className="m-0 font-medium text-[var(--ink-primary)]">
            คุณมีความคิดเห็นอย่างไร ระหว่างเลือกแปลด้วย AI เพื่อเล่นได้ใน Day 1
            หรือรอคอมมูนิตี้ช่วยกันแปลมือเพื่ออรรถรสครบถ้วน แม้จะใช้เวลามากกว่า?
          </p>
        </div>

        {loading && !state && (
          <div className="rounded-[var(--radius-panel)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-4 text-helper text-[var(--ink-muted)]">
            กำลังโหลดข้อมูลแบบสอบถาม...
          </div>
        )}

        {state && !state.configured && (
          <Banner tone="warn" title="ยังไม่ได้เชื่อมต่อระบบแบบสอบถาม">
            ยังไม่ได้ตั้งค่า Supabase URL / Publishable Key สำหรับเก็บผลโหวต
          </Banner>
        )}

        {state && state.configured && !state.isOpen && (
          <Banner tone="neutral" title="ปิดรับความคิดเห็นแล้ว">
            ขอบคุณทุกท่านที่ร่วมแสดงความคิดเห็น สามารถดูผลสรุปคะแนนจริงได้ด้านล่าง
          </Banner>
        )}

        {error && (
          <Banner
            tone="bad"
            title="ไม่สามารถดำเนินการได้"
            action={
              <Button size="sm" variant="secondary" type="button" onClick={() => void onRefresh()}>
                ลองใหม่
              </Button>
            }
          >
            {error}
          </Banner>
        )}

        {state && state.configured && (
          <form id={formId} onSubmit={(e) => void handleSubmit(e)} className="space-y-3">
            <fieldset className="m-0 border-0 p-0 space-y-2.5" disabled={!canVote}>
              <legend className="sr-only">เลือกแนวทางการแปล DLC Songs of the Past</legend>
              {OPTIONS.map((opt) => {
                const isSelected = selected === opt.id;
                const isSavedChoice = myChoice === opt.id;
                const voteCount =
                  counts === null
                    ? 0
                    : opt.id === "community_manual"
                    ? counts.communityManual
                    : counts.aiDay1;
                const total = counts?.total ?? 0;
                const ratio = total > 0 ? voteCount / total : 0;
                const pctText = total > 0 ? `${(ratio * 100).toFixed(1)}%` : "0.0%";

                return (
                  <label
                    key={opt.id}
                    className={`block rounded-[var(--radius-panel)] border p-3.5 transition-colors duration-[var(--motion-fast)] ease-[var(--ease-out)] ${
                      canVote ? "cursor-pointer" : "cursor-default"
                    } ${
                      isSelected
                        ? "border-[var(--accent-primary)]/60 bg-[var(--accent-tint)] [box-shadow:var(--highlight-top)]"
                        : "border-[var(--border-subtle)] bg-[var(--surface-sunken)] hover:border-[var(--border-strong)] hover:bg-[var(--surface-elevated)]"
                    }`}
                  >
                    <div className="flex items-start gap-3">
                      <input
                        type="radio"
                        name="dlc_survey_choice"
                        value={opt.id}
                        checked={isSelected}
                        disabled={!canVote}
                        onChange={() => handleSelect(opt.id)}
                        className="mt-1 h-4 w-4 shrink-0 accent-[var(--accent-primary)] cursor-pointer disabled:cursor-default"
                      />
                      <div className="min-w-0 flex-1 space-y-1">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                          <span className="text-sm font-medium text-[var(--ink-primary)]">
                            {opt.title}
                          </span>
                          {isSavedChoice && <Badge tone="accent">คำตอบของคุณ</Badge>}
                        </div>
                        <p className="m-0 text-helper text-[var(--ink-secondary)]">
                          {opt.description}
                        </p>

                        {counts !== null && (
                          <div className="pt-2 space-y-1">
                            <div className="flex items-center justify-between text-xs tabular-nums">
                              <span className="text-[var(--ink-secondary)]">
                                {voteCount.toLocaleString()} เครื่อง
                              </span>
                              <span
                                className={`font-medium ${
                                  isSavedChoice
                                    ? "text-[var(--accent-primary)]"
                                    : "text-[var(--ink-primary)]"
                                }`}
                              >
                                {pctText}
                              </span>
                            </div>
                            <div className="h-1.5 w-full overflow-hidden rounded-full bg-[var(--surface-elevated)]">
                              <div
                                className={`h-full w-full origin-left rounded-full transition-transform duration-[var(--motion-panel)] ease-[var(--ease-out)] ${
                                  isSavedChoice
                                    ? "bg-[var(--accent-primary)]"
                                    : "bg-[var(--ink-muted)]"
                                }`}
                                style={{ transform: `scaleX(${Math.max(0, Math.min(1, ratio))})` }}
                              />
                            </div>
                          </div>
                        )}
                      </div>
                    </div>
                  </label>
                );
              })}
            </fieldset>

            {counts !== null && (
              <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5 text-xs text-[var(--ink-muted)] tabular-nums">
                <span>ผลโหวตจริงล่าสุด · รวมทั้งหมด {counts.total.toLocaleString()} เครื่อง</span>
                {isOpen && <span>1 เครื่องต่อ 1 เสียง · เปลี่ยนคำตอบได้ตลอดเวลา</span>}
              </div>
            )}

            <div role="status" aria-live="polite" className="min-h-[18px] text-xs">
              {validationError && <span className="text-[var(--status-bad)]">{validationError}</span>}
              {!validationError && savedNotice && (
                <span className="text-[var(--status-ok)]">{savedNotice}</span>
              )}
            </div>
          </form>
        )}
      </div>
    </Dialog>
  );
}
