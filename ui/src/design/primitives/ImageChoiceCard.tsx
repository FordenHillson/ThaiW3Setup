import type { ReactNode } from "react";
import { Check } from "lucide-react";
import type { ResolvedWizardArt } from "../../lib/wizardArt";

interface ImageChoiceCardProps {
  art: ResolvedWizardArt;
  title: string;
  subtitle?: string;
  badge?: string;
  badgeTone?: "accent" | "subtle";
  selected?: boolean;
  disabled?: boolean;
  minHeightClass?: string;
  previewSlot?: ReactNode;
  trailing?: ReactNode;
  onClick: () => void;
}

export function ImageChoiceCard({
  art,
  title,
  subtitle,
  badge,
  badgeTone = "accent",
  selected = false,
  disabled = false,
  minHeightClass = "min-h-[300px]",
  previewSlot,
  trailing,
  onClick,
}: ImageChoiceCardProps) {
  return (
    <button
      type="button"
      disabled={disabled}
      data-selected={selected ? "true" : undefined}
      onClick={onClick}
      className={`tw-choice-card group flex flex-col justify-between p-5 sm:p-6 disabled:opacity-50 disabled:cursor-not-allowed ${minHeightClass}`}
    >
      {art.src && (
        <img
          src={art.src}
          alt=""
          aria-hidden="true"
          className="tw-choice-card-bg"
          style={{ objectPosition: art.objectPosition }}
        />
      )}
      <div className="tw-choice-scrim" aria-hidden="true" />

      <div className="relative z-10 flex items-center justify-between gap-2">
        {badge ? (
          <span
            className={
              badgeTone === "accent"
                ? "inline-flex items-center rounded-[var(--radius-tag)] bg-[var(--accent-primary)] px-2.5 py-0.5 text-xs font-semibold text-[var(--accent-ink)]"
                : "inline-flex items-center rounded-[var(--radius-tag)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]/75 px-2.5 py-0.5 text-xs font-medium text-[var(--ink-primary)]"
            }
          >
            {badge}
          </span>
        ) : (
          <span />
        )}

        <div className="flex items-center gap-2">
          {selected && (
            <span
              aria-label="เลือกอยู่"
              className="inline-flex h-6 w-6 items-center justify-center rounded-full bg-[var(--accent-primary)] text-[var(--accent-ink)]"
            >
              <Check className="h-3.5 w-3.5" strokeWidth={2.2} />
            </span>
          )}
        </div>
      </div>

      {previewSlot && (
        <div className="relative z-10 my-auto py-4 text-center">{previewSlot}</div>
      )}

      <div className="relative z-10 mt-auto flex items-end justify-between gap-3 pt-4">
        <div className="min-w-0">
          <div className="text-lg font-semibold leading-snug text-[var(--ink-primary)]">
            {title}
          </div>
          {subtitle && (
            <div className="mt-1 text-xs leading-relaxed text-[var(--ink-secondary)]">
              {subtitle}
            </div>
          )}
        </div>
        {trailing && <div className="shrink-0">{trailing}</div>}
      </div>
    </button>
  );
}
