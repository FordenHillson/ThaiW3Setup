import { useCallback, useEffect, useRef, useState } from "react";
import {
  detectGames,
  getCompatStatus,
  getFontGlyphs,
  getFontsInfo,
  getInstallStatus,
  identifyGame,
  listCompatMods,
  loadOptions,
  resetOptions,
  saveOptions,
} from "../lib/ipc";
import type {
  CompatModDto,
  FontAtlas,
  FontsMeta,
  GameInfo,
  InstallOptions,
  InstallStatus,
  PatchStatusDto,
} from "../lib/types";

export interface WorkspaceState {
  ready: boolean;
  options: InstallOptions | null;
  games: GameInfo[];
  currentGame: GameInfo | null;
  status: InstallStatus | null;
  fontsMeta: FontsMeta | null;
  fontAtlas: FontAtlas | null;
  compatMods: CompatModDto[];
  compatStatuses: PatchStatusDto[];
  updateOptions: (patch: Partial<InstallOptions>) => void;
  setOptionsFull: (next: InstallOptions) => void;
  selectGamePath: (path: string) => Promise<void>;
  refreshGames: () => Promise<void>;
  refreshStatus: (gamePathOverride?: string) => Promise<void>;
  resetAllOptions: () => Promise<void>;
}

export function useWorkspace(): WorkspaceState {
  const [ready, setReady] = useState(false);
  const [options, setOptions] = useState<InstallOptions | null>(null);
  const [games, setGames] = useState<GameInfo[]>([]);
  const [currentGame, setCurrentGame] = useState<GameInfo | null>(null);
  const [status, setStatus] = useState<InstallStatus | null>(null);
  const [fontsMeta, setFontsMeta] = useState<FontsMeta | null>(null);
  const [fontAtlas, setFontAtlas] = useState<FontAtlas | null>(null);
  const [compatMods, setCompatMods] = useState<CompatModDto[]>([]);
  const [compatStatuses, setCompatStatuses] = useState<PatchStatusDto[]>([]);
  const saveTimer = useRef<number | null>(null);

  const refreshStatusFor = useCallback(async (gamePath: string, font?: string) => {
    if (!gamePath) {
      setCurrentGame(null);
      setStatus(null);
      setCompatStatuses([]);
      return;
    }
    try {
      const [info, st, cs] = await Promise.all([
        identifyGame(gamePath),
        getInstallStatus(gamePath),
        getCompatStatus(gamePath, font),
      ]);
      setCurrentGame(info);
      setStatus(st);
      setCompatStatuses(cs);
    } catch {
      setStatus(null);
    }
  }, []);

  useEffect(() => {
    let alive = true;
    (async () => {
      const [opts, detected, meta, cMods] = await Promise.all([
        loadOptions(),
        detectGames(),
        getFontsInfo(),
        listCompatMods(),
      ]);
      if (!alive) return;
      let resolvedOpts = opts;
      if (!resolvedOpts.game_path) {
        const firstSupported = detected.find((g) => g.supported) ?? detected[0];
        if (firstSupported) {
          resolvedOpts = { ...resolvedOpts, game_path: firstSupported.path };
          saveOptions(resolvedOpts).catch(() => {});
        }
      }
      setOptions(resolvedOpts);
      setGames(detected);
      setFontsMeta(meta);
      setCompatMods(cMods);
      setReady(true);
      if (resolvedOpts.game_path) {
        refreshStatusFor(resolvedOpts.game_path, resolvedOpts.font);
      }
    })();
    return () => {
      alive = false;
    };
  }, [refreshStatusFor]);

  useEffect(() => {
    const fontKey = options?.font;
    if (!fontKey) return;
    let alive = true;
    getFontGlyphs(fontKey)
      .then((atlas) => {
        if (alive) setFontAtlas(atlas);
      })
      .catch(() => {
        if (alive) setFontAtlas(null);
      });
    return () => {
      alive = false;
    };
  }, [options?.font]);

  const scheduleSave = useCallback((next: InstallOptions) => {
    if (saveTimer.current !== null) {
      window.clearTimeout(saveTimer.current);
    }
    saveTimer.current = window.setTimeout(() => {
      saveOptions(next).catch(() => {});
    }, 240);
  }, []);

  const updateOptions = useCallback(
    (patch: Partial<InstallOptions>) => {
      setOptions((prev) => {
        if (!prev) return prev;
        const next = { ...prev, ...patch };
        scheduleSave(next);
        return next;
      });
    },
    [scheduleSave],
  );

  const setOptionsFull = useCallback((next: InstallOptions) => {
    setOptions(next);
    saveOptions(next).catch(() => {});
  }, []);

  const selectGamePath = useCallback(
    async (path: string) => {
      const info = await identifyGame(path);
      const canonical = info.path || path;
      setCurrentGame(info);
      setOptions((prev) => {
        if (!prev) return prev;
        const next = { ...prev, game_path: canonical };
        saveOptions(next).catch(() => {});
        return next;
      });
      await refreshStatusFor(canonical, options?.font);
    },
    [options?.font, refreshStatusFor],
  );

  const refreshGames = useCallback(async () => {
    const detected = await detectGames();
    setGames(detected);
  }, []);

  const refreshStatus = useCallback(
    async (gamePathOverride?: string) => {
      const p = gamePathOverride ?? options?.game_path ?? "";
      await refreshStatusFor(p, options?.font);
    },
    [options?.font, options?.game_path, refreshStatusFor],
  );

  const resetAllOptions = useCallback(async () => {
    const fresh = await resetOptions();
    setOptions(fresh);
    if (fresh.game_path) {
      await refreshStatusFor(fresh.game_path, fresh.font);
    }
  }, [refreshStatusFor]);

  return {
    ready,
    options,
    games,
    currentGame,
    status,
    fontsMeta,
    fontAtlas,
    compatMods,
    compatStatuses,
    updateOptions,
    setOptionsFull,
    selectGamePath,
    refreshGames,
    refreshStatus,
    resetAllOptions,
  };
}
