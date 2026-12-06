import type { ButtonHTMLAttributes, ReactNode } from "react";

type Variant = "primary" | "secondary" | "danger" | "ghost";
type Size = "sm" | "md" | "lg";

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
  children: ReactNode;
}

const VARIANT_CLASSES: Record<Variant, string> = {
  primary:
    "bg-[var(--accent-primary)] hover:bg-[var(--accent-hover)] text-[var(--accent-ink)] font-semibold border border-transparent [box-shadow:var(--highlight-top)]",
  secondary:
    "bg-[var(--surface-elevated)] hover:bg-[var(--surface-hover)] text-[var(--ink-primary)] border border-[var(--border-subtle)] hover:border-[var(--border-strong)] [box-shadow:var(--highlight-top)]",
  danger:
    "bg-[var(--status-bad)]/12 hover:bg-[var(--status-bad)]/20 text-[var(--status-bad)] border border-[var(--status-bad)]/30 font-medium",
  ghost:
    "bg-transparent hover:bg-[var(--surface-elevated)] text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] border border-transparent",
};

const SIZE_CLASSES: Record<Size, string> = {
  sm: "min-h-9 px-3 py-1.5 text-helper gap-1.5",
  md: "min-h-10 px-3.5 py-1.5 text-sm gap-2",
  lg: "min-h-11 px-5 py-2 text-sm gap-2",
};

export function Button({
  variant = "secondary",
  size = "md",
  className = "",
  disabled,
  type = "button",
  children,
  ...rest
}: Props) {
  return (
    <button
      type={type}
      disabled={disabled}
      className={`inline-flex items-center justify-center whitespace-nowrap rounded-[var(--radius-control)] transition-[background-color,border-color,color,transform] duration-[var(--motion-fast)] ease-[var(--ease-out)] active:scale-[0.98] cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed disabled:active:scale-100 ${VARIANT_CLASSES[variant]} ${SIZE_CLASSES[size]} ${className}`}
      {...rest}
    >
      {children}
    </button>
  );
}
