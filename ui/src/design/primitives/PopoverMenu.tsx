import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { Check } from "lucide-react";

export interface PopoverMenuItem {
  id: string;
  label: string;
  description?: string;
  icon?: ReactNode;
  active?: boolean;
  disabled?: boolean;
  danger?: boolean;
  separator?: boolean;
  onSelect: () => void;
}

interface PopoverMenuProps {
  trigger: ReactNode | ((open: boolean) => ReactNode);
  triggerAriaLabel?: string;
  triggerTitle?: string;
  triggerClassName?: string;
  triggerDisabled?: boolean;
  align?: "start" | "end";
  placement?: "bottom" | "top";
  widthClass?: string;
  items?: PopoverMenuItem[];
  header?: ReactNode;
  children?: (close: () => void) => ReactNode;
}

function positionMenu(
  trigger: HTMLElement,
  menu: HTMLElement,
  align: "start" | "end",
  placement: "bottom" | "top",
) {
  const tr = trigger.getBoundingClientRect();
  const mr = menu.getBoundingClientRect();
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const gap = 6;
  const preferTop = placement === "top";
  const fitsTop = tr.top - gap - mr.height >= 8;
  const fitsBottom = tr.bottom + gap + mr.height <= vh - 8;
  const useTop = preferTop ? fitsTop || !fitsBottom : !fitsBottom && fitsTop;
  const top = Math.max(8, Math.min(vh - mr.height - 8, useTop ? tr.top - mr.height - gap : tr.bottom + gap));
  const rawLeft = align === "end" ? tr.right - mr.width : tr.left;
  const left = Math.max(8, Math.min(vw - mr.width - 8, rawLeft));
  menu.style.top = `${Math.round(top)}px`;
  menu.style.left = `${Math.round(left)}px`;
  menu.dataset.placement = useTop ? "top" : "bottom";
  menu.dataset.align = align;
}

export function PopoverMenu({
  trigger,
  triggerAriaLabel,
  triggerTitle,
  triggerClassName = "",
  triggerDisabled = false,
  align = "end",
  placement = "bottom",
  widthClass = "w-64",
  items,
  header,
  children,
}: PopoverMenuProps) {
  const [open, setOpen] = useState(false);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const menuId = useId();
  const supportsNativePopover =
    typeof HTMLElement !== "undefined" && "showPopover" in HTMLElement.prototype;

  const closeMenu = useCallback(() => {
    if (supportsNativePopover && menuRef.current?.matches(":popover-open")) {
      menuRef.current.hidePopover();
    } else {
      setOpen(false);
    }
  }, [supportsNativePopover]);

  const toggleMenu = useCallback(() => {
    if (triggerDisabled) return;
    if (supportsNativePopover && menuRef.current) {
      if (menuRef.current.matches(":popover-open")) {
        menuRef.current.hidePopover();
      } else {
        menuRef.current.showPopover();
      }
    } else {
      setOpen((prev) => !prev);
    }
  }, [supportsNativePopover, triggerDisabled]);

  useEffect(() => {
    const el = menuRef.current;
    if (!el || !supportsNativePopover) return;
    const onToggle = (ev: Event) => {
      const next = (ev as ToggleEvent).newState === "open";
      setOpen(next);
    };
    el.addEventListener("toggle", onToggle);
    return () => el.removeEventListener("toggle", onToggle);
  }, [supportsNativePopover]);

  useLayoutEffect(() => {
    if (!open || !triggerRef.current || !menuRef.current) return;
    positionMenu(triggerRef.current, menuRef.current, align, placement);
    const onReposition = () => {
      if (triggerRef.current && menuRef.current) {
        positionMenu(triggerRef.current, menuRef.current, align, placement);
      }
    };
    window.addEventListener("resize", onReposition);
    return () => window.removeEventListener("resize", onReposition);
  }, [open, align, placement]);

  useEffect(() => {
    if (!open || supportsNativePopover) return;
    const onPointerDown = (e: PointerEvent) => {
      const target = e.target as Node;
      if (
        menuRef.current &&
        !menuRef.current.contains(target) &&
        triggerRef.current &&
        !triggerRef.current.contains(target)
      ) {
        setOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setOpen(false);
        triggerRef.current?.focus();
      }
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [open, supportsNativePopover]);

  const handleTriggerKeyDown = (e: React.KeyboardEvent<HTMLButtonElement>) => {
    if (e.key === "ArrowDown" && !open) {
      e.preventDefault();
      toggleMenu();
      requestAnimationFrame(() => {
        const first = menuRef.current?.querySelector<HTMLButtonElement>(
          'button[role="menuitem"]:not(:disabled)',
        );
        first?.focus();
      });
    }
  };

  const handleMenuKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    const buttons = Array.from(
      e.currentTarget.querySelectorAll<HTMLButtonElement>(
        'button[role="menuitem"]:not(:disabled)',
      ),
    );
    if (buttons.length === 0) return;
    const idx = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "ArrowDown") {
      e.preventDefault();
      buttons[(idx + 1 + buttons.length) % buttons.length].focus();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      buttons[(idx - 1 + buttons.length) % buttons.length].focus();
    } else if (e.key === "Home") {
      e.preventDefault();
      buttons[0].focus();
    } else if (e.key === "End") {
      e.preventDefault();
      buttons[buttons.length - 1].focus();
    } else if (e.key === "Escape") {
      e.preventDefault();
      closeMenu();
      triggerRef.current?.focus();
    } else if (e.key === "Tab") {
      closeMenu();
    }
  };

  const menuClasses = `tw-popover fixed m-0 z-50 ${widthClass} rounded-[var(--radius-panel)] border border-[var(--border-strong)] bg-[var(--surface-panel)] p-1.5 text-[13px] text-[var(--ink-primary)] shadow-2xl [box-shadow:0_16px_40px_rgba(0,0,0,0.55),var(--highlight-top)]`;

  return (
    <div className="relative inline-flex">
      <button
        ref={triggerRef}
        type="button"
        disabled={triggerDisabled}
        popoverTarget={supportsNativePopover ? menuId : undefined}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={menuId}
        aria-label={triggerAriaLabel}
        title={triggerTitle}
        onClick={supportsNativePopover ? undefined : toggleMenu}
        onKeyDown={handleTriggerKeyDown}
        className={triggerClassName}
      >
        {typeof trigger === "function" ? trigger(open) : trigger}
      </button>

      <div
        ref={menuRef}
        id={menuId}
        role="menu"
        data-placement={placement}
        data-align={align}
        popover={supportsNativePopover ? "auto" : undefined}
        hidden={!supportsNativePopover && !open}
        onKeyDown={handleMenuKeyDown}
        className={menuClasses}
        style={supportsNativePopover ? undefined : open ? { display: "block" } : { display: "none" }}
      >
        {header && (
          <div className="border-b border-[var(--border-subtle)] px-2.5 py-2 mb-1">
            {header}
          </div>
        )}

        {items?.map((item) => (
          <div key={item.id}>
            {item.separator && <hr className="my-1 border-t border-[var(--border-subtle)]" />}
            <button
              type="button"
              role="menuitem"
              disabled={item.disabled}
              onClick={() => {
                closeMenu();
                item.onSelect();
              }}
              className={`flex w-full items-start gap-2.5 rounded-[var(--radius-control)] px-2.5 py-2 text-left transition-colors duration-[var(--motion-fast)] cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed ${
                item.danger
                  ? "text-[var(--status-bad)] hover:bg-[var(--status-bad)]/12"
                  : item.active
                  ? "bg-[var(--surface-elevated)] text-[var(--ink-primary)] font-medium"
                  : "text-[var(--ink-primary)] hover:bg-[var(--surface-elevated)]"
              }`}
            >
              <span className="mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center text-[var(--ink-muted)]">
                {item.icon ?? (item.active ? <Check className="h-4 w-4 text-[var(--accent-primary)]" strokeWidth={1.5} /> : null)}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate">{item.label}</span>
                {item.description && (
                  <span className="mt-0.5 block text-xs text-[var(--ink-muted)]">
                    {item.description}
                  </span>
                )}
              </span>
            </button>
          </div>
        ))}

        {children?.(closeMenu)}
      </div>
    </div>
  );
}
