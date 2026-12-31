import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { X } from "lucide-react";

interface DialogProps {
  open: boolean;
  onClose: () => void;
  title: string;
  subtitle?: string;
  wide?: boolean;
  maxWidth?: string;
  dismissOnBackdrop?: boolean;
  children: ReactNode;
  footer?: ReactNode;
}

export function Dialog({
  open,
  onClose,
  title,
  subtitle,
  wide,
  maxWidth,
  dismissOnBackdrop = true,
  children,
  footer,
}: DialogProps) {
  const ref = useRef<HTMLDialogElement>(null);
  const headingId = useId();
  const [rendered, setRendered] = useState(open);

  useEffect(() => {
    if (open) {
      setRendered(true);
      return;
    }
    const timer = window.setTimeout(() => setRendered(false), 220);
    return () => window.clearTimeout(timer);
  }, [open]);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (open && !el.open) {
      el.showModal();
    } else if (!open && el.open) {
      el.close();
    }
  }, [open]);

  const resolvedMaxWidth =
    maxWidth ?? (wide ? "min(56rem, calc(100dvw - 2rem))" : undefined);

  return (
    <dialog
      ref={ref}
      aria-labelledby={headingId}
      style={resolvedMaxWidth ? { maxWidth: resolvedMaxWidth } : undefined}
      onClose={(e) => {
        e.currentTarget.returnValue = "";
        onClose();
      }}
      onClick={(e) => {
        if (!dismissOnBackdrop) return;
        const el = e.currentTarget;
        const r = el.getBoundingClientRect();
        const outside =
          e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
        if (outside) onClose();
      }}
    >
      {rendered && (
        <div className="flex max-h-[calc(100dvh-2.25rem)] flex-col">
          <header className="flex items-start justify-between gap-4 border-b border-[var(--border-subtle)] p-5">
            <div className="min-w-0">
              <h1 id={headingId} className="m-0 text-base font-semibold text-[var(--ink-primary)]">
                {title}
              </h1>
              {subtitle && (
                <p className="mt-1 mb-0 text-helper text-[var(--ink-secondary)]">{subtitle}</p>
              )}
            </div>
            <button
              type="button"
              onClick={onClose}
              aria-label="ปิดหน้าต่าง"
              className="rounded-[var(--radius-control)] p-1.5 text-[var(--ink-muted)] transition-colors duration-[var(--motion-fast)] hover:bg-[var(--surface-elevated)] hover:text-[var(--ink-primary)] cursor-pointer"
            >
              <X className="h-4 w-4" strokeWidth={1.5} />
            </button>
          </header>
          <div className="flex-1 overflow-y-auto p-5">{children}</div>
          {footer && (
            <footer className="flex items-center justify-end gap-2 border-t border-[var(--border-subtle)] px-5 py-3.5">
              {footer}
            </footer>
          )}
        </div>
      )}
    </dialog>
  );
}
