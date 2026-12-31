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
  setScale: (next: number, notify?: boolean) => void;
  zoomIn: () => void;
  zoomOut: () => void;
  resetScale: () => void;
}

export function useUiScale(onNotify?: (message: string) => void): UiScaleState {
  const [scale, setScaleState] = useState<number>(() => loadSavedUiScale());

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
          onNotify(`ขนาดหน้าจอ: ${formatUiScalePercent(clamped)} (กด Ctrl+0 เพื่อคืนค่าอัตโนมัติ)`);
        }
      }
    },
    [onNotify],
  );

  const zoomIn = useCallback(() => {
    setScaleState((prev) => {
      const next = stepUiScale(prev, UI_SCALE_STEP);
      if (next !== prev) {
        saveUiScale(next);
        applyUiScaleToDocument(next);
        onNotify?.(`ขนาดหน้าจอ: ${formatUiScalePercent(next)} (กด Ctrl+0 เพื่อคืนค่าอัตโนมัติ)`);
      }
      return next;
    });
  }, [onNotify]);

  const zoomOut = useCallback(() => {
    setScaleState((prev) => {
      const next = stepUiScale(prev, -UI_SCALE_STEP);
      if (next !== prev) {
        saveUiScale(next);
        applyUiScaleToDocument(next);
        onNotify?.(`ขนาดหน้าจอ: ${formatUiScalePercent(next)} (กด Ctrl+0 เพื่อคืนค่าอัตโนมัติ)`);
      }
      return next;
    });
  }, [onNotify]);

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

  return { scale, setScale, zoomIn, zoomOut, resetScale };
}
