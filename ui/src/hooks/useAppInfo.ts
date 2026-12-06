import { useEffect, useState } from "react";
import { getAppInfo } from "../lib/ipc";
import type { AppInfo } from "../lib/types";

export function useAppInfo(): AppInfo | null {
  const [info, setInfo] = useState<AppInfo | null>(null);

  useEffect(() => {
    let alive = true;
    getAppInfo()
      .then((res) => {
        if (alive) setInfo(res);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, []);

  return info;
}
