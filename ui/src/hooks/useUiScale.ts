import { useCallback, useEffect, useState } from "react";
import {
  applyUiScaleToDocument,
  clampUiScale,
  formatUiScalePercent,
  loadSavedUiScale,
  saveUiScale,
  stepUiScale,
  UI_SCALE_DEFAULT,
  UI_SCALE_STEP,
} from "../lib/uiScale";

export interface UiScaleState {
  scale: number;
  modKey: "⌘" | "Ctrl";
  setScale: (next: number, notify?: boolean) => void;
  zoomIn: () => void;
  zoomOut: () => void;
  resetScale: () => void;
}

function detectMacPlatform(): boolean {
  if (typeof navigator === "undefined") return false;
  return /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent);
}

export function useUiScale(
  onNotify?: (message: string) => void,
  isMacos?: boolean,
): UiScaleState {
  const [scale, setScaleState] = useState<number>(() => loadSavedUiScale());
  const modKey: "⌘" | "Ctrl" = (isMacos ?? detectMacPlatform()) ? "⌘" : "Ctrl";

  useEffect(() => {
    applyUiScaleToDocument(scale);
  }, [scale]);

  const setScale = useCallback(
    (next: number, notify = false) => {
      const clamped = clampUiScale(next);
      setScaleState(clamped);
      saveUiScale(clamped);
      applyUiScaleToDocument(clamped);
      if (notify && onNotify) {
        if (clamped === UI_SCALE_DEFAULT) {
          onNotify("ขนาดหน้าจอ: อัตโนมัติ (100%)");
        } else {
          onNotify(
            `ขนาดหน้าจอ: ${formatUiScalePercent(clamped)} (กด ${modKey}+0 เพื่อคืนค่าอัตโนมัติ)`,
          );
        }
      }
    },
    [onNotify, modKey],
  );

  const zoomIn = useCallback(() => {
    setScaleState((prev) => {
      const next = stepUiScale(prev, UI_SCALE_STEP);
      if (next !== prev) {
        saveUiScale(next);
        applyUiScaleToDocument(next);
        onNotify?.(
          `ขนาดหน้าจอ: ${formatUiScalePercent(next)} (กด ${modKey}+0 เพื่อคืนค่าอัตโนมัติ)`,
        );
      }
      return next;
    });
  }, [onNotify, modKey]);

  const zoomOut = useCallback(() => {
    setScaleState((prev) => {
      const next = stepUiScale(prev, -UI_SCALE_STEP);
      if (next !== prev) {
        saveUiScale(next);
        applyUiScaleToDocument(next);
        onNotify?.(
          `ขนาดหน้าจอ: ${formatUiScalePercent(next)} (กด ${modKey}+0 เพื่อคืนค่าอัตโนมัติ)`,
        );
      }
      return next;
    });
  }, [onNotify, modKey]);

  const resetScale = useCallback(() => {
    setScale(UI_SCALE_DEFAULT, true);
  }, [setScale]);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable)
      ) {
        return;
      }
      if (e.key === "+" || e.key === "=" || e.code === "NumpadAdd") {
        e.preventDefault();
        zoomIn();
      } else if (e.key === "-" || e.key === "_" || e.code === "NumpadSubtract") {
        e.preventDefault();
        zoomOut();
      } else if (e.key === "0" || e.code === "Numpad0") {
        e.preventDefault();
        resetScale();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [zoomIn, zoomOut, resetScale]);

  return { scale, modKey, setScale, zoomIn, zoomOut, resetScale };
}
