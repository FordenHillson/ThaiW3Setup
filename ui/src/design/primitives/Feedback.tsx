import type { ReactNode } from "react";
import { AlertTriangle, CheckCircle2, Info, XCircle } from "lucide-react";

export type Tone = "neutral" | "accent" | "ok" | "warn" | "bad";

const BADGE_CLASSES: Record<Tone, string> = {
  neutral: "bg-[var(--surface-elevated)] text-[var(--ink-secondary)] border-[var(--border-subtle)]",
  accent: "bg-[var(--accent-tint)] text-[var(--accent-primary)] border-[var(--accent-primary)]/30",
  ok: "bg-[var(--status-ok)]/12 text-[var(--status-ok)] border-[var(--status-ok)]/30",
  warn: "bg-[var(--status-warn)]/12 text-[var(--status-warn)] border-[var(--status-warn)]/30",
  bad: "bg-[var(--status-bad)]/12 text-[var(--status-bad)] border-[var(--status-bad)]/30",
};

const DOT_CLASSES: Record<Tone, string> = {
  neutral: "bg-[var(--ink-muted)]",
  accent: "bg-[var(--accent-primary)]",
  ok: "bg-[var(--status-ok)]",
  warn: "bg-[var(--status-warn)]",
  bad: "bg-[var(--status-bad)]",
};

export function Badge({
  tone = "neutral",
  dot = false,
  children,
}: {
  tone?: Tone;
  dot?: boolean;
  children: ReactNode;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-[var(--radius-tag)] border px-2 py-0.5 text-xs font-medium ${BADGE_CLASSES[tone]}`}
    >
      {dot && <span aria-hidden="true" className={`h-1.5 w-1.5 rounded-full ${DOT_CLASSES[tone]}`} />}
      {children}
    </span>
  );
}

const BANNER_CLASSES: Record<Tone, string> = {
  neutral: "border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--ink-primary)]",
  accent: "border-[var(--accent-primary)]/35 bg-[var(--accent-tint)] text-[var(--ink-primary)]",
  ok: "border-[var(--status-ok)]/35 bg-[var(--status-ok)]/10 text-[var(--ink-primary)]",
  warn: "border-[var(--status-warn)]/35 bg-[var(--status-warn)]/10 text-[var(--ink-primary)]",
  bad: "border-[var(--status-bad)]/40 bg-[var(--status-bad)]/10 text-[var(--ink-primary)]",
};

export function Banner({
  tone = "neutral",
  title,
  children,
  action,
}: {
  tone?: Tone;
  title?: string;
  children: ReactNode;
  action?: ReactNode;
}) {
  const Icon =
    tone === "ok"
      ? CheckCircle2
      : tone === "warn"
      ? AlertTriangle
      : tone === "bad"
      ? XCircle
      : Info;
  const iconColor =
    tone === "ok"
      ? "text-[var(--status-ok)]"
      : tone === "warn"
      ? "text-[var(--status-warn)]"
      : tone === "bad"
      ? "text-[var(--status-bad)]"
      : tone === "accent"
      ? "text-[var(--accent-primary)]"
      : "text-[var(--ink-secondary)]";

  return (
    <div
      className={`flex items-start justify-between gap-3 rounded-[var(--radius-panel)] border p-3.5 text-[13px] ${BANNER_CLASSES[tone]}`}
    >
      <div className="flex items-start gap-2.5 min-w-0">
        <Icon className={`mt-0.5 h-4 w-4 shrink-0 ${iconColor}`} strokeWidth={1.5} />
        <div className="min-w-0">
          {title && <div className="font-medium text-[var(--ink-primary)]">{title}</div>}
          <div className="text-[var(--ink-secondary)]">{children}</div>
        </div>
      </div>
      {action && <div className="shrink-0 flex items-center gap-2">{action}</div>}
    </div>
  );
}

export function ProgressBar({
  value,
  active = false,
  indeterminate = false,
}: {
  value: number;
  active?: boolean;
  indeterminate?: boolean;
}) {
  const pct = Math.max(0, Math.min(100, Math.round(value * 100)));
  const isIndeterminate = indeterminate || (active && pct === 0);
  return (
    <div
      className="relative h-1.5 w-full overflow-hidden rounded-full border border-[var(--border-subtle)] bg-[var(--surface-elevated)]"
      role="progressbar"
      aria-valuenow={isIndeterminate ? undefined : pct}
      aria-valuemin={0}
      aria-valuemax={100}
    >
      {isIndeterminate ? (
        <div className="tw-progress-indeterminate" />
      ) : (
        <div
          className="relative h-full w-full origin-left overflow-hidden bg-[var(--accent-primary)] transition-transform duration-150 ease-[var(--ease-out)]"
          style={{ transform: `scaleX(${pct / 100})` }}
        >
          {active && pct < 100 && <span aria-hidden="true" className="tw-progress-shimmer" />}
        </div>
      )}
    </div>
  );
}

export function Collapsible({
  open,
  className = "",
  children,
}: {
  open: boolean;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className={`tw-collapse ${className}`} data-open={open ? "true" : "false"} aria-hidden={!open}>
      <div className="min-h-0 overflow-hidden" inert={!open}>
        {children}
      </div>
    </div>
  );
}
