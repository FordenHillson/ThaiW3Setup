import { useRef } from "react";

export interface SegmentedTabItem<T extends string> {
  id: T;
  label: string;
  dot?: boolean;
}

interface SegmentedTabsProps<T extends string> {
  ariaLabel: string;
  items: readonly SegmentedTabItem<T>[];
  value: T;
  onChange: (next: T) => void;
}

/**
 * Accessible single-row tabbed strip following Modern Web Guidance:
 * role="tablist" / role="tab", aria-selected, arrow-key focus management,
 * and a non-color underline indicator preserved in forced-colors mode.
 */
export function SegmentedTabs<T extends string>({
  ariaLabel,
  items,
  value,
  onChange,
}: SegmentedTabsProps<T>) {
  const btnRefs = useRef<(HTMLButtonElement | null)[]>([]);

  const handleKeyDown = (idx: number, e: React.KeyboardEvent<HTMLButtonElement>) => {
    let nextIdx: number | null = null;
    if (e.key === "ArrowRight") nextIdx = (idx + 1) % items.length;
    else if (e.key === "ArrowLeft") nextIdx = (idx - 1 + items.length) % items.length;
    else if (e.key === "Home") nextIdx = 0;
    else if (e.key === "End") nextIdx = items.length - 1;

    if (nextIdx !== null) {
      e.preventDefault();
      const target = items[nextIdx];
      onChange(target.id);
      btnRefs.current[nextIdx]?.focus();
    }
  };

  return (
    <div
      role="tablist"
      aria-label={ariaLabel}
      className="inline-flex max-w-full items-center gap-1 overflow-x-auto whitespace-nowrap rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-1"
    >
      {items.map((item, idx) => {
        const active = item.id === value;
        return (
          <button
            key={item.id}
            ref={(el) => {
              btnRefs.current[idx] = el;
            }}
            type="button"
            role="tab"
            aria-selected={active}
            tabIndex={active ? 0 : -1}
            onClick={() => onChange(item.id)}
            onKeyDown={(e) => handleKeyDown(idx, e)}
            className={`tw-tab-btn inline-flex shrink-0 items-center gap-2 rounded-[var(--radius-tag)] px-3.5 py-1.5 text-helper transition-colors duration-[var(--motion-fast)] cursor-pointer ${
              active
                ? "bg-[var(--surface-elevated)] font-medium text-[var(--ink-primary)] [box-shadow:var(--highlight-top)]"
                : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
            }`}
          >
            <span>{item.label}</span>
            {item.dot && (
              <span
                aria-hidden="true"
                className="h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--accent-primary)]"
              />
            )}
          </button>
        );
      })}
    </div>
  );
}
