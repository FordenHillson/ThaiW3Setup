# RFC: ย้าย ThaiW3Setup จาก Python/Tkinter สู่ Rust + Tauri v2 (`experiment/rust-tauri-v2`)

- **สถานะ:** Experimental (`1.0.0-alpha.1` บนกิ่ง `experiment/rust-tauri-v2`)
- **สาขาสายหลัก (ไม่ถูกแก้ไข):** `main` (`0.6.4`)
- **ผู้ร่วมพิจารณา:** `@FordenHillson`, `@aeyxd`

---

## 1. เหตุผลและขอบเขตปัจจุบันของโค้ดเบส

ปัจจุบัน `ThaiW3Setup` ไม่ใช่สคริปต์ติดตั้งขนาดเล็กแล้ว แต่มีขนาดโค้ดเบสรวมดังนี้:
- `core/`: **32 ไฟล์ (7,499 บรรทัด)** — อ่าน/เขียน binary format ของเกม (`POTATO70` bundle v3/v5, `.w3strings`, `CR2W` + `DXT5`, `SWF DefineFont3`, `DoABC`), ตัดคำไทย Trie+DP, แกะสีตัวอักษร XLSX, อ่าน Wine/CrossOver/Whisky/Heroic bottles บน macOS, แพตช์สคริปต์ `.ws` และสร้าง compat patch (`Ink and Iron`)
- `gui/`: **11 ไฟล์ (3,227 บรรทัด)** — Tkinter (`sv_ttk`) + Pillow สำหรับหน้าปรับตำแหน่ง HUD และพรีวิวฟอนต์จริง
- `devtools/`: **58 ไฟล์ (4,758 บรรทัด)** — ชุดเทสต์ (`test_*.py` 26 ไฟล์), สคริปต์ maintainer (`export_names.py`, `export_untranslated.py`), และสคริปต์ probe
- `assets/`: **~11.5 MB** (`translations.json.gz` ~9 MB + `thai_words.txt.gz` + ฟอนต์ 6 ชุด + โลโก้ + รูปพื้นหลัง HUD)

ปัญหาที่พบใน stack ปัจจุบัน (Python + Tkinter + PyInstaller):
1. **UI จำกัดความลื่นไหลและลูกเล่น:** Tkinter ไม่มี hardware-accelerated canvas/animation, การวาดพรีวิว HUD ผ่าน Pillow ทีละเฟรมหน่วงเวลาลาก/ซูม และทำหน้าค้นหาคำแปลหลักแสนแถวยาก
2. **PyInstaller + Antivirus False Positives:** แม้จะคอมไพล์ bootloader เองใน CI ก็ยังต้องคอยระวัง heuristic ของ Antivirus และมีขนาด runtime overhead (~20 MB บนไฟล์ .zip รวม ~32.6 MB) และเวลา cold start
3. **ขาดลูกเล่นฝั่งผู้ใช้ยุคใหม่:** เช่น auto-update ในแอป (Windows), ยกเลิกการติดตั้งกลางคันอย่างปลอดภัย, ค้นหา/พรีวิวคำแปลและชื่อเฉพาะ, และโปรไฟล์การตั้งค่า

---

## 2. เปรียบเทียบข้อดี–ข้อเสียอย่างตรงไปตรงมา

| หัวข้อ | Python + Tkinter + PyInstaller (ปัจจุบัน) | Rust + Tauri v2 + React/TS (กิ่งทดลอง) |
|---|---|---|
| **ความลื่นและลูกเล่น UI** | Tkinter + `sv_ttk`, พรีวิว HUD ผ่าน Pillow | WebView2 / WKWebView 60fps Canvas2D, CSS transitions, virtualized table |
| **การแสดงผลภาษาไทย** | ขึ้นกับ Tk/OS | HTML/CSS native text shaping + DefineFont3 glyph path จริงบน Canvas2D |
| **ความเร็วประมวลผล** | Single-process Python | Native Rust + `rayon` parallel word-wrap/bundle/packing + `CancellationToken` |
| **เวลาแก้/แงะ format ใหม่** | แก้-รันได้ในหลักวินาที | ต้องรอ compile (`cargo`), งานทดลองแงะ format ช้ากว่า Python |
| **การดูแลข้ามภาษา** | Python อย่างเดียว | ต้องดูแล 2 ภาษา (Rust + TypeScript) และ 2 WebView (WebView2 + WKWebView) |
| **ขนาดแพ็กเกจ** | ~32.6 MB Portable ZIP (~11.5 MB เป็น `assets/`) | คาดว่า ~15–20 MB (ลด overhead runtime, แต่ `assets/` ยัง ~11.5 MB เท่าเดิม) |
| **กำแพงผู้ร่วมพัฒนา (Contributor)** | คุ้นเคยง่าย | ต้องมี Rust + Node toolchain |

> **หมายเหตุ:** เราไม่เลือก Pure Rust GUI (`egui`, `iced`, `slint`) เนื่องจากงานแสดงผลภาษาไทย (วรรณยุกต์/สระซ้อน/IME), widget ตารางค้นหาหลักแสนแถว, และหน้าตา native บน macOS ยังมีข้อจำกัดมากกว่า WebView

---

## 3. สถาปัตยกรรมบนกิ่ง `experiment/rust-tauri-v2`

```text
crates/thaiw3-core/   -> Pure Rust library (binary codecs, translation pipeline, patchers, game detect, wine, installer, search)
src-tauri/            -> Tauri v2 host + Dual-mode entry (ไม่มี args = เปิด GUI / มี args = AttachConsole + clap CLI)
ui/                   -> React 19 + TypeScript + Tailwind CSS v4 (3-Layer Redesign-Ready Architecture + mock mode)
devtools/             -> ย้าย 26 test_*.py -> cargo test; คงสคริปต์ Google Sheets (gspread) โดยดึงข้อมูลจาก Rust CLI JSON
```

### สัญญาความเข้ากันได้ย้อนหลัง (Backward Compatibility v0.x -> v1.0)
- **โฟลเดอร์ตั้งค่าและแคชคงเดิม 100%:** `%APPDATA%\ThaiW3Setup` (Windows), `~/Library/Application Support/ThaiW3Setup` (macOS), และรองรับ `THAIW3SETUP_DATA`
- **ไฟล์ข้อมูลคง schema เดิม:** `settings.json`, `cache/translations.json.gz` (format v3), `mods/modThai*/thai_manifest.json`, `mod0000_ThaiPatch_*/thai_patch.json` (โปรไฟล์ใหม่แยกเก็บใน `profiles.json`)
- **CLI Subcommands เดิมครบ:** `--version`, `detect`, `custom`, `check-update`, `install`, `uninstall`, `status`, `check`, `export`

---

## 4. นโยบายแพลตฟอร์ม, การแจกจ่าย และ CI/Code Signing

1. **Windows (x64):**
   - **NSIS Installer (ตัวหลัก):** `ThaiW3Setup-<ver>-setup.exe` — เซ็นผ่าน SignPath, มี WebView2 bootstrapper อัตโนมัติสำหรับ Windows 10 เก่า, และรองรับ auto-update ในแอปผ่าน `tauri-plugin-updater`
   - **Portable ZIP (เสริม):** `ThaiW3Setup-<ver>-portable.zip` — เซ็น `ThaiW3Setup.exe` ผ่าน SignPath, แจ้งเตือนอัปเดตพร้อมลิงก์โหลด (ไม่เขียนทับตัวเองอัตโนมัติ)
2. **macOS (Apple Silicon `aarch64-apple-darwin`):**
   - แจกเป็น `ThaiW3Setup-macos-arm64-<ver>.zip` พร้อม `first-run-macos.txt`
   - **ไม่เปิดใช้ self-overwrite auto-update บน macOS:** เนื่องจากยังไม่ได้ notarize กับ Apple (\$99/ปี) การแทนที่ `.app` เองอาจทำให้สิทธิ์เข้าถึงโฟลเดอร์ `Documents`/Bottle (TCC) รีเซ็ตหรือติด Gatekeeper ซ้ำ จึงคงรูปแบบแจ้งเตือน + เปิดหน้าดาวน์โหลด
3. **UI Quality & Redesign-Readiness:**
   - ใช้ `modern-web-guidance` + `heydamir/unslop` คุมมาตรฐาน HTML/CSS ยุคใหม่และกันหน้าตาแบบ "Web AI Slop"
   - แยก Frontend เป็น 3 ชั้น (`lib/` & `hooks/` -> `design/tokens.css` & `primitives/` -> `layouts/` & `screens/`) พร้อมโหมด `npm run dev:mock` เพื่อแก้หรือออกแบบ UI ใหม่ได้ในเบราว์เซอร์ทันที

---

## 5. ตาราง Benchmark เปรียบเทียบ (วัดจริงบน Windows x64 + Witcher 3 Remastered 5.0.17.31492)

| ตัวชี้วัด | `main` (`0.6.4` Python) | `experiment/rust-tauri-v2` (`1.0.0-alpha.1` Rust+Tauri Release) | ส่วนต่าง |
|---|---|---|---|
| CLI `detect` Cold Startup | `0.173 s` | `0.032 s` | เร็วขึ้น **~5.4×** |
| Full Export (`--custom 0 --thai-logo`, เทียบตรงรอบ parity บน cache/network เดียวกัน) | `60.95 s` | `42.73 s` *(Debug; Release รวมโหลด live Google Sheets ~20.9 MB ใหม่ ใช้ `160.18 s`–`191.82 s` ตามความเร็วเครือข่าย)* | เร็วขึ้น **~1.43×** ในรอบเทียบตรง *(ฝั่งประมวลผลไม่ติดเครือข่าย)* |
| Windows Portable ZIP Size (`ThaiW3Setup.exe` + `assets/`) | `~32.6 MB` | `24.11 MB` (`ThaiW3Setup.exe` `41.25 MB` uncompressed) | เล็กลง **~8.5 MB (-26%)** |
| Python Core `thai_wrap` (20k strings baseline) | `0.775 s` (`25,803 str/s`) | รวมใน pipeline แบบขนาน (`rayon`) แล้ว | ลดเวลาทั้ง pipeline |
| macOS Package Size (arm64 ZIP) | — | รอ build บน `macos-15` runner / Apple Silicon | — |
| Cold GUI Startup / HUD Editor RAM Usage | — | รอวัดจริงบน WebView2 / WKWebView | — |

> **หมายเหตุผล Parity:** การเปรียบเทียบแบบ Differential Parity ระหว่าง `core/` (Python 0.6.4) และ `thaiw3-core` (Rust) บนไฟล์เกมจริงยืนยันผลลัพธ์ตรงกัน **100%**: `en.w3strings` (100%), `tr.w3strings` (97,098 ข้อความและ 17,230 keys ตรงกันทุกตัวอักษร), ไฟล์สคริปต์ `.ws` ทั้งหมด (`modThaiDoubleSub` 4 ไฟล์, `modThaiStoryBook` 1 ไฟล์) ตรงกันระดับ byte-for-byte, และรายการใน `blob0.bundle` / `metadata.store` ครบถ้วน

---

## 6. Co-Developer Review Checklist (ก่อนตัดสินใจ Merge เข้า `main`)

- [x] **Feature Parity 100%:** พอร์ตครบทุกโมดูลใน `crates/thaiw3-core/`, Dual-mode CLI, Tauri IPC + streaming `Channel` + cooperative `CancelToken`, UI 7 หน้าจอ + 60fps Canvas2D Preview & 16:9 Drag HUD Editor + Virtualized Search + Profiles + Guided Report Dialog (`cargo test --workspace`: 59/59 passed)
- [x] **Differential Test Parity:** ยืนยันผลลัพธ์ `.w3strings` (97,098 ข้อความ), `.ws` scripts (byte-identical), `blob0.bundle`, และ `thai_wrap` ตรงกับ `core/` Python เดิม 100%
- [ ] **Real Hardware Verification (Windows + macOS):** ทดสอบบน Windows 10/11 (ทั้ง NSIS & Portable UI) และ macOS Apple Silicon (`macos-15` CI / CrossOver / Whisky / Heroic bottle + Light/Dark mode)
- [x] **SignPath & CI Config Ready:** อัปเดต `.github/workflows/release.yml` และ `packaging/signpath/artifact-configuration.xml` ให้เซ็นทั้ง `ThaiW3Setup.exe` และ `ThaiW3Setup-setup.exe` *(เหลือตั้ง `TAURI_SIGNING_PRIVATE_KEY` ใน GitHub Secrets หากต้องการเปิด auto-update ลายเซ็น NSIS)*
- [x] **UI/UX Sign-off (Mock Visual Check):** ตรวจสอบ `npm --prefix ui run typecheck`, `test` (4/4), `build`, และเปิดตรวจทุกหน้าจอ + Report modal ในเบราว์เซอร์จริง (`http://localhost:5173/`, zero console/page errors)
- [x] **Devtools Handoff:** ย้าย `devtools/export_names.py`, `devtools/export_untranslated.py`, `devtools/game_index.py`, และ `devtools/import_en_csv.py` ไปใช้ `ThaiW3Setup.exe internal-*` JSON ผ่าน `devtools/rust_bridge.py` และลบโค้ดแอป Python เดิมออกแล้ว (`export_untranslated.py --no-upload` ทำงานผ่าน)
