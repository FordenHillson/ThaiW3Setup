"""Where the game uses each string: key names, journal sections and entity templates."""
from __future__ import annotations

import gzip
import json
import os
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, os.path.dirname(__file__))

from rust_bridge import MergedStrings, cache_dir, dump_merged, scan_game_index

INDEX_VERSION = 1
MAX_BUNDLE = 3_000_000_000


@dataclass
class GameIndex:
    key_names: dict[int, tuple[str, list[str]]] = field(default_factory=dict)
    journal: dict[int, list[str]] = field(default_factory=dict)
    entities: dict[int, list[str]] = field(default_factory=dict)


def _bundles(game_path: Path) -> list[Path]:
    root = game_path / "content"
    return sorted(p for p in root.rglob("*.bundle") if p.stat().st_size <= MAX_BUNDLE)


def _scripts(game_path: Path) -> list[Path]:
    return sorted((game_path / "content").rglob("*.ws"))


def _stamp(game_path: Path, english: MergedStrings) -> list:
    files = [
        (str(p.relative_to(game_path)), p.stat().st_size, p.stat().st_mtime_ns)
        for p in _bundles(game_path)
    ]
    scripts = _scripts(game_path)
    newest = max((p.stat().st_mtime_ns for p in scripts), default=0)
    return [INDEX_VERSION, english.version, len(english.strings), len(scripts), newest, files]


def scan(game_path: Path, _english: MergedStrings, log=print) -> GameIndex:
    log(f"scanning game bundles via ThaiW3Setup CLI: {game_path}")
    raw = scan_game_index(str(game_path))
    return GameIndex(
        {int(k): (v[0], v[1]) for k, v in raw["keys"].items()},
        {int(k): v for k, v in raw["journal"].items()},
        {int(k): v for k, v in raw["entities"].items()},
    )


def _cache_path() -> Path:
    return cache_dir() / "names_index.json.gz"


def build_index(game_path, english: MergedStrings, log=print) -> GameIndex:
    game_path = Path(game_path)
    stamp = _stamp(game_path, english)
    path = _cache_path()
    if path.exists():
        try:
            with gzip.open(path, "rt", encoding="utf-8") as fh:
                payload = json.load(fh)
            if payload.get("stamp") == json.loads(json.dumps(stamp)):
                return GameIndex(
                    {int(k): (v[0], v[1]) for k, v in payload["keys"].items()},
                    {int(k): v for k, v in payload["journal"].items()},
                    {int(k): v for k, v in payload["entities"].items()},
                )
        except (OSError, ValueError, KeyError) as exc:
            log(f"names index cache unreadable: {exc}")
    index = scan(game_path, english, log)
    with gzip.open(path, "wt", encoding="utf-8") as fh:
        json.dump(
            {
                "stamp": stamp,
                "keys": {str(k): [n, s] for k, (n, s) in index.key_names.items()},
                "journal": {str(k): v for k, v in index.journal.items()},
                "entities": {str(k): v for k, v in index.entities.items()},
            },
            fh,
            ensure_ascii=False,
        )
    return index


if __name__ == "__main__":
    import time

    t0 = time.time()
    english, gpath = dump_merged(None, "en")
    idx = build_index(gpath, english)
    print(
        f"{len(idx.key_names):,} key names, {len(idx.journal):,} journal ids, "
        f"{len(idx.entities):,} entity ids in {time.time() - t0:.1f}s"
    )
