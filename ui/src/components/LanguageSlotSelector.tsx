import type { InstallOptions } from "../lib/types";

interface LanguageSlotSelectorProps {
  slot: InstallOptions["slot"];
  disabled?: boolean;
  onChange: (slot: InstallOptions["slot"]) => void;
}

/**
 * Compact 1-row language slot selector shared between Easy Setup Summary
 * and Advance Mode Install screen.
 */
export function LanguageSlotSelector({
  slot,
  disabled = false,
  onChange,
}: LanguageSlotSelectorProps) {
  const isEn = slot === "en";

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-panel)] border border-[var(--border-subtle)] bg-[var(--surface-panel)] px-4 py-3 [box-shadow:var(--highlight-top)]">
      <div className="flex flex-wrap items-baseline gap-2 min-w-0">
        <span className="text-sm font-medium text-[var(--ink-primary)]">ช่องภาษาในเกม</span>
        <span className="text-xs text-[var(--ink-muted)]">
          · ในเกมเลือก{" "}
          <strong className="font-medium text-[var(--ink-primary)]">
            {isEn ? "English" : '"ไทย"'}
          </strong>
        </span>
      </div>

      <div
        role="radiogroup"
        aria-label="ช่องภาษาที่จะแทนที่ในเกม"
        className="inline-flex rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-1 text-xs"
      >
        <button
          type="button"
          role="radio"
          aria-checked={!isEn}
          disabled={disabled}
          onClick={() => onChange("tr")}
          className={`inline-flex items-center gap-1.5 rounded-[var(--radius-tag)] px-3 py-1.5 transition-colors duration-[var(--motion-fast)] cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed ${
            !isEn
              ? "bg-[var(--accent-primary)] font-semibold text-[var(--accent-ink)]"
              : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
          }`}
        >
          <span>แทน Turkish ("ไทย")</span>
          {isEn && <span className="text-[11px] opacity-70">แนะนำ</span>}
        </button>

        <button
          type="button"
          role="radio"
          aria-checked={isEn}
          disabled={disabled}
          onClick={() => onChange("en")}
          className={`inline-flex items-center gap-1.5 rounded-[var(--radius-tag)] px-3 py-1.5 transition-colors duration-[var(--motion-fast)] cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed ${
            isEn
              ? "bg-[var(--accent-primary)] font-semibold text-[var(--accent-ink)]"
              : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
          }`}
        >
          <span>แทน English</span>
        </button>
      </div>
    </div>
  );
}
