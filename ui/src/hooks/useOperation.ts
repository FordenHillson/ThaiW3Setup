import { useCallback, useState } from "react";
import { cancelOperation } from "../lib/ipc";
import type { ProgressEvent } from "../lib/types";

export interface OperationState {
  busy: boolean;
  progress: number;
  message: string;
  lastError: string;
  run: <T>(
    initialMsg: string,
    task: (onProgress: (ev: ProgressEvent) => void) => Promise<T>,
  ) => Promise<T | null>;
  cancel: () => Promise<void>;
  clearError: () => void;
}

export function useOperation(): OperationState {
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState(0);
  const [message, setMessage] = useState("พร้อมใช้งาน");
  const [lastError, setLastError] = useState("");

  const run = useCallback(
    async <T,>(
      initialMsg: string,
      task: (onProgress: (ev: ProgressEvent) => void) => Promise<T>,
    ): Promise<T | null> => {
      setBusy(true);
      setProgress(0);
      setMessage(initialMsg);
      setLastError("");
      try {
        const res = await task((ev) => {
          setProgress(Math.max(0, Math.min(1, ev.fraction)));
          if (ev.message) setMessage(ev.message);
        });
        setProgress(1);
        return res;
      } catch (err) {
        const text = err instanceof Error ? err.message : String(err);
        setLastError(text);
        setMessage(text);
        return null;
      } finally {
        setBusy(false);
      }
    },
    [],
  );

  const cancel = useCallback(async () => {
    setMessage("กำลังยกเลิก...");
    await cancelOperation().catch(() => false);
  }, []);

  const clearError = useCallback(() => setLastError(""), []);

  return { busy, progress, message, lastError, run, cancel, clearError };
}
