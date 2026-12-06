import type { InputHTMLAttributes, ReactNode, SelectHTMLAttributes } from "react";
import { ChevronDown } from "lucide-react";

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  description?: string;
  disabled?: boolean;
}

export function Switch({ checked, onChange, label, description, disabled }: SwitchProps) {
  return (
    <label
      className={`flex items-start justify-between gap-3 py-1.5 ${
        disabled ? "opacity-50 cursor-not-allowed" : "cursor-pointer"
      }`}
    >
      <div className="min-w-0">
        <span className="block text-sm font-medium text-[var(--ink-primary)]">{label}</span>
        {description && (
          <span className="mt-0.5 block text-xs leading-relaxed text-[var(--ink-secondary)]">
            {description}
          </span>
        )}
      </div>
      <span className="relative mt-0.5 inline-flex h-5 w-9 shrink-0 items-center select-none">
        <input
          type="checkbox"
          className="peer sr-only"
          checked={checked}
          disabled={disabled}
          onChange={(e) => onChange(e.target.checked)}
        />
        <span className="h-5 w-9 rounded-full border border-[var(--border-strong)] bg-[var(--surface-elevated)] transition-colors duration-[var(--motion-fast)] ease-[var(--ease-out)] peer-checked:border-transparent peer-checked:bg-[var(--accent-primary)] peer-focus-visible:outline-2 peer-focus-visible:outline-[var(--accent-primary)] peer-focus-visible:outline-offset-2" />
        <span className="pointer-events-none absolute left-0.5 h-3.5 w-3.5 rounded-full bg-[var(--ink-secondary)] transition-transform duration-[var(--motion-fast)] ease-[var(--ease-out)] peer-checked:translate-x-4 peer-checked:bg-[var(--accent-ink)]" />
      </span>
    </label>
  );
}

interface SliderProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  disabled?: boolean;
  onChange: (val: number) => void;
}

export function Slider({
  label,
  value,
  min,
  max,
  step = 1,
  unit = "",
  disabled,
  onChange,
}: SliderProps) {
  return (
    <div className={disabled ? "opacity-50" : ""}>
      <div className="mb-1.5 flex items-center justify-between text-helper">
        <span className="text-[var(--ink-secondary)]">{label}</span>
        <span className="font-mono text-xs text-[var(--ink-primary)] tabular-nums">
          {Number.isInteger(step) ? value : value.toFixed(1)}
          {unit}
        </span>
      </div>
      <input
        type="range"
        className="tw-range w-full"
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(Number(e.target.value))}
      />
    </div>
  );
}

interface SelectProps extends SelectHTMLAttributes<HTMLSelectElement> {
  label?: string;
  children: ReactNode;
}

export function Select({ label, className = "", children, ...rest }: SelectProps) {
  return (
    <label className="block">
      {label && (
        <span className="mb-1.5 block text-helper font-medium text-[var(--ink-secondary)]">
          {label}
        </span>
      )}
      <span className="relative block">
        <select
          className={`tw-select min-h-10 w-full appearance-none rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] py-1.5 pl-3 pr-8 text-sm text-[var(--ink-primary)] transition-colors duration-[var(--motion-fast)] hover:border-[var(--border-strong)] disabled:opacity-50 disabled:cursor-not-allowed [&>option]:bg-[var(--surface-panel)] [&>option]:text-[var(--ink-primary)] ${className}`}
          {...rest}
        >
          {children}
        </select>
        <ChevronDown
          aria-hidden="true"
          className="pointer-events-none absolute right-2.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--ink-muted)]"
          strokeWidth={1.5}
        />
      </span>
    </label>
  );
}

interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  label?: string;
}

export function Input({ label, className = "", ...rest }: InputProps) {
  return (
    <label className="block">
      {label && (
        <span className="mb-1.5 block text-helper font-medium text-[var(--ink-secondary)]">
          {label}
        </span>
      )}
      <input
        className={`min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-3 py-1.5 text-sm text-[var(--ink-primary)] placeholder:text-[var(--ink-muted)] transition-colors duration-[var(--motion-fast)] hover:border-[var(--border-strong)] ${className}`}
        {...rest}
      />
    </label>
  );
}

interface ColorPickerProps {
  label: string;
  value: string;
  disabled?: boolean;
  onChange: (hex: string) => void;
}

export function ColorPicker({ label, value, disabled, onChange }: ColorPickerProps) {
  const safeHex = /^#[0-9a-fA-F]{6}$/.test(value) ? value : "#ffffff";
  return (
    <label
      className={`flex min-h-10 items-center justify-between gap-2 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-3 py-1.5 transition-colors duration-[var(--motion-fast)] hover:border-[var(--border-strong)] ${
        disabled ? "opacity-50 cursor-not-allowed" : "cursor-pointer"
      }`}
    >
      <span className="whitespace-nowrap text-helper text-[var(--ink-secondary)]">{label}</span>
      <span className="flex items-center gap-2">
        <span className="font-mono text-xs uppercase text-[var(--ink-muted)]">{value}</span>
        <span className="relative inline-flex h-5 w-7 shrink-0 overflow-hidden rounded-[4px] border border-[var(--border-strong)] focus-within:outline-2 focus-within:outline-[var(--accent-primary)] focus-within:outline-offset-1">
          <span aria-hidden="true" className="h-full w-full" style={{ backgroundColor: safeHex }} />
          <input
            type="color"
            value={safeHex}
            disabled={disabled}
            onChange={(e) => onChange(e.target.value.toUpperCase())}
            className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
          />
        </span>
      </span>
    </label>
  );
}
