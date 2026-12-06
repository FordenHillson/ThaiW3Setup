import { useCallback, useEffect, useState } from "react";
import { checkUpdateInfo } from "../lib/ipc";
import type { UpdateCheckInfo } from "../lib/types";

export function useUpdateCheck() {
  const [info, setInfo] = useState<UpdateCheckInfo | null>(null);
  const [checking, setChecking] = useState(false);

  const check = useCallback(async () => {
    setChecking(true);
    try {
      const res = await checkUpdateInfo();
      setInfo(res);
      return res;
    } catch {
      return null;
    } finally {
      setChecking(false);
    }
  }, []);

  useEffect(() => {
    const t = window.setTimeout(() => {
      void check();
    }, 900);
    return () => window.clearTimeout(t);
  }, [check]);

  return { info, checking, check };
}
