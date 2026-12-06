import { useEffect, useRef } from "react";
import { AlertTriangle, CheckCircle2, Info, X, XCircle } from "lucide-react";
import type { Tone } from "./Feedback";

export interface ToastItem {
  id: string;
  message: string;
  tone?: Tone;
}

interface Props {
  toasts: ToastItem[];
  onDismiss: (id: string) => void;
  onPauseChange?: (id: string, paused: boolean) => void;
  footerVisible?: boolean;
}

const TONE_BORDER: Record<Tone, string> = {
  neutral: "border-[var(--border-strong)]",
  accent: "border-[var(--accent-primary)]/45",
  ok: "border-[var(--status-ok)]/45",
  warn: "border-[var(--status-warn)]/45",
  bad: "border-[var(--status-bad)]/45",
};

function toneIcon(tone: Tone = "neutral") {
  if (tone === "ok") {
    return <CheckCircle2 className="h-4 w-4 shrink-0 text-[var(--status-ok)]" strokeWidth={1.5} />;
  }
  if (tone === "warn") {
    return <AlertTriangle className="h-4 w-4 shrink-0 text-[var(--status-warn)]" strokeWidth={1.5} />;
  }
  if (tone === "bad") {
    return <XCircle className="h-4 w-4 shrink-0 text-[var(--status-bad)]" strokeWidth={1.5} />;
  }
  if (tone === "accent") {
    return <Info className="h-4 w-4 shrink-0 text-[var(--accent-primary)]" strokeWidth={1.5} />;
  }
  return <Info className="h-4 w-4 shrink-0 text-[var(--ink-secondary)]" strokeWidth={1.5} />;
}

export function ToastHost({ toasts, onDismiss, onPauseChange, footerVisible = false }: Props) {
  const hostRef = useRef<HTMLDivElement>(null);
  const announcedRef = useRef<Set<string>>(new Set());
  const supportsManualPopover =
    typeof HTMLElement !== "undefined" && "showPopover" in HTMLElement.prototype;

  useEffect(() => {
    const el = hostRef.current;
    if (!el || !supportsManualPopover) return;
    if (toasts.length > 0 && !el.matches(":popover-open")) {
      try {
        el.showPopover();
      } catch {
        // Ignore if element is detached during unmount
      }
    } else if (toasts.length === 0 && el.matches(":popover-open")) {
      try {
        el.hidePopover();
      } catch {
        // Ignore
      }
    }
  }, [supportsManualPopover, toasts.length]);

  useEffect(() => {
    const latest = toasts[toasts.length - 1];
    if (!latest || announcedRef.current.has(latest.id)) return;
    announcedRef.current.add(latest.id);
    const docAny = document as Document & { ariaNotify?: (msg: string) => void };
    if (typeof docAny.ariaNotify === "function") {
      docAny.ariaNotify(latest.message);
    }
  }, [toasts]);

  const latestMessage = toasts[toasts.length - 1]?.message ?? "";
  const bottomPos = footerVisible ? "bottom-[76px]" : "bottom-5";

  return (
    <>
      <div className="sr-only" aria-live="polite" aria-atomic="true">
        {latestMessage}
      </div>

      <div
        ref={hostRef}
        role="region"
        aria-label="การแจ้งเตือน"
        popover={supportsManualPopover ? "manual" : undefined}
        className={`tw-toast-popover fixed right-5 ${bottomPos} left-auto top-auto z-50 w-auto max-w-sm pointer-events-none transition-[bottom] duration-[var(--motion-panel)] ease-[var(--ease-out)]`}
      >
        {toasts.length > 0 && (
          <div className="flex flex-col items-end gap-2">
            {toasts.map((t) => {
              const tone = t.tone ?? "neutral";
              return (
                <div
                  key={t.id}
                  onMouseEnter={() => onPauseChange?.(t.id, true)}
                  onMouseLeave={() => onPauseChange?.(t.id, false)}
                  onFocus={() => onPauseChange?.(t.id, true)}
                  onBlur={() => onPauseChange?.(t.id, false)}
                  className={`tw-slide-up pointer-events-auto flex items-center gap-2.5 rounded-[var(--radius-panel)] border ${TONE_BORDER[tone]} bg-[var(--surface-panel)] px-3.5 py-2.5 text-[13px] text-[var(--ink-primary)] shadow-2xl [box-shadow:0_12px_32px_rgba(0,0,0,0.55),var(--highlight-top)]`}
                >
                  {toneIcon(tone)}
                  <span className="min-w-0 leading-snug">{t.message}</span>
                  <button
                    type="button"
                    aria-label="ปิดการแจ้งเตือน"
                    onClick={() => onDismiss(t.id)}
                    className="ml-1 shrink-0 rounded-[var(--radius-tag)] p-1 text-[var(--ink-muted)] transition-colors duration-[var(--motion-fast)] hover:bg-[var(--surface-elevated)] hover:text-[var(--ink-primary)] cursor-pointer"
                  >
                    <X className="h-3.5 w-3.5" strokeWidth={1.5} />
                  </button>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </>
  );
}
