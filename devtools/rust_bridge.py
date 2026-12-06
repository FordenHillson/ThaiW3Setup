"""Thin bridge from Python devtools scripts to the compiled ThaiW3Setup Rust CLI."""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

APP_NAME = "ThaiW3Setup"
ROOT = Path(__file__).resolve().parent.parent

COMMUNITY_ID = "1kIj-WNi24iy3--NLHNzcIj5szOBXoxHJGdwRQNj0etk"
UNTRANSLATED_TAB = "Untranslated"
TAB_CHARACTERS = "ชื่อตัวละคร"
TAB_PLACES = "ชื่อเมือง"
TAB_QUESTS = "ชื่อเควส"
TAB_SKILLS = "ชื่อสกิล"
TAB_MONSTERS = "ชื่อมอนสเตอร์"
TAB_ITEMS = "ชื่อไอเทม"
TAB_GWENT = "ชื่อการ์ดเกวนต์"
TAB_OTHER = "ชื่ออื่นๆ"
NAME_TABS = (
    TAB_CHARACTERS,
    TAB_PLACES,
    TAB_QUESTS,
    TAB_SKILLS,
    TAB_MONSTERS,
    TAB_ITEMS,
    TAB_GWENT,
    TAB_OTHER,
)

SHEET_URL_RE = re.compile(r"/spreadsheets/d/([A-Za-z0-9_-]{10,})")
SHEET_ID_RE = re.compile(r"^[A-Za-z0-9_-]{10,}$")


@dataclass
class MergedStrings:
    version: int
    strings: dict[int, str]
    keys: dict[int, int]


def cli_binary() -> Path:
    override = os.environ.get("THAIW3_CLI")
    if override:
        p = Path(override)
        if p.is_file():
            return p
    exe_name = "ThaiW3Setup.exe" if sys.platform == "win32" else "ThaiW3Setup"
    for profile in ("release", "debug"):
        cand = ROOT / "target" / profile / exe_name
        if cand.is_file():
            return cand
    raise FileNotFoundError(
        f"Compiled {exe_name} not found under target/release or target/debug. Run `cargo build --release` first."
    )


def _run_json(args: list[str]) -> dict:
    exe = cli_binary()
    res = subprocess.run(
        [str(exe), *args],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if res.returncode != 0:
        raise RuntimeError(f"{exe.name} {' '.join(args)} failed:\n{res.stderr.strip()}")
    return json.loads(res.stdout)


def app_data_dir() -> Path:
    override = os.environ.get("THAIW3SETUP_DATA")
    if override:
        p = Path(override)
    elif sys.platform == "win32":
        p = Path(os.environ.get("APPDATA") or Path.home()) / APP_NAME
    elif sys.platform == "darwin":
        p = Path.home() / "Library" / "Application Support" / APP_NAME
    else:
        p = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config") / APP_NAME
    p.mkdir(parents=True, exist_ok=True)
    return p


def cache_dir() -> Path:
    p = app_data_dir() / "cache"
    p.mkdir(parents=True, exist_ok=True)
    return p


def hash_key(key: str) -> int:
    """Exact CDPR key hash matching core/w3strings."""
    h = 0
    for ch in key.lower():
        h = ((h * 31) + ord(ch)) & 0xFFFFFFFF
    return h


def parse_sheet_id(text: str) -> str | None:
    s = (text or "").strip()
    m = SHEET_URL_RE.search(s)
    if m:
        return m.group(1)
    return s if SHEET_ID_RE.match(s) else None


def dump_merged(game_path: str | None = None, lang: str = "en") -> tuple[MergedStrings, Path]:
    args = ["internal-dump-merged", "--lang", lang]
    if game_path:
        args += ["--game", str(game_path)]
    data = _run_json(args)
    return MergedStrings(
        version=164,
        strings={int(k): v for k, v in data["strings"].items()},
        keys={int(k): int(v) for k, v in data["keys"].items()},
    ), Path(data["game_path"])


def detect_game_path(explicit: str | None = None) -> Path:
    if explicit:
        return Path(explicit)
    _, path = dump_merged(None, "en")
    return path


def dump_untranslated(game_path: str | None = None, skip_sheets: list[str] | None = None) -> dict:
    args = ["internal-dump-untranslated"]
    if game_path:
        args += ["--game", str(game_path)]
    if skip_sheets:
        args += ["--skip-sheet", ",".join(skip_sheets)]
    return _run_json(args)


def export_main_sheet() -> tuple[dict[int, str], dict[str, str]]:
    data = _run_json(["internal-export-sheet"])
    thai = {int(k): v for k, v in data["thai"].items()}
    return thai, data["by_text"]


def export_custom_sheet(sheet_id: str) -> dict[int, str]:
    data = _run_json(["internal-export-sheet", "--custom-sheet", sheet_id])
    return {int(k): v for k, v in data["strings"].items()}


def scan_game_index(game_path: str | None = None) -> dict:
    args = ["internal-scan-game-index"]
    if game_path:
        args += ["--game", str(game_path)]
    return _run_json(args)
