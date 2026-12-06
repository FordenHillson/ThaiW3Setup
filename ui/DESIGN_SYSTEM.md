# ThaiW3Setup UI Design System — "Obsidian & Medallion"

> **Purpose:** กำหนดมาตรฐานการออกแบบและโครงสร้าง Frontend ของ `ThaiW3Setup` v1.x (Tauri v2 + React + TypeScript + Tailwind CSS v4) เพื่อ:
> 1. **Dark-First Craft ("Obsidian & Medallion"):** ธีมมืดโทนออบซิเดียนอุ่นตัดด้วยทองเหรียญตรา 1 จุดเด่น เพื่อความสบายตาและเทียบสีซับกับฉากเกมได้แม่นยำ
> 2. **First-Run Simplicity & Contextual UI (Layout A):** ผู้ใช้ครั้งแรกกดติดตั้งได้จบในหน้าหลักทันที ลดการแสดงปุ่มและฟอร์มที่ไม่จำเป็นตามสถานการณ์ และมองเห็นช่องทางปรับแต่งเพิ่มเติมได้ชัดเจน
> 3. **3-Layer Redesign-Ready Architecture:** แยกตรรกะ Rust/IPC/Hooks ออกจาก View อย่างเด็ดขาด

---

## 1. WebView Support Policy (สำหรับ `modern-web-guidance`)

`ThaiW3Setup` รันบน **Tauri v2 WebView**:
- **Windows:** Microsoft Edge WebView2 (Evergreen Chromium runtime)
- **macOS:** Apple WKWebView (macOS 14+ / Safari 17+)

**Policy:**
- **Browser Support:** รองรับ **Baseline Widely Available** และ **Baseline Newly Available** ที่ใช้งานได้ทั้งใน Edge WebView2 และ Safari 17+ (WKWebView)
- **Fallbacks:** ใช้ progressive enhancement หรือ custom CSS/JS fallback ขนาดเล็ก (≤ 20 บรรทัด, ไม่มี external dependency) สำหรับ Popover API, `<details>` disclosure, และ `scrollbar-color`
- **ขั้นตอนบังคับก่อนสร้าง/แก้ UI:** เรียกใช้ `npx modern-web-guidance search "<2-5 word query>"` และ `retrieve "<id>"` ก่อนเขียน pattern HTML/CSS/DOM ใหม่ทุกครั้ง

---

## 2. Creative Direction: Obsidian & Medallion (`unslop`)

อ้างอิงสกิล `.agents/skills/unslop/SKILL.md`:

- **Character:** สุขุม, เฉียบคม, มีน้ำหนักแบบงานคราฟต์สำหรับผู้เล่น The Witcher 3 (grounded, exact, crafted)
- **World:** หินออบซิเดียน เหล็กสีเข้ม และเหรียญตราทองหม่น (`#121214` → `#18181b` → `#222125` + ทอง `#d4a238`)
- **Hero Moment:** พรีวิวซับ/ฉาก HUD จริงในเกมด้วย Canvas2D (จุดเดียวบนหน้าที่มีภาพและสีสัน)
- **Signature Detail:** เส้น highlight ด้านบนแผ่ว ๆ บนปุ่ม/การ์ดที่เลือก (`--highlight-top`) + จุดสถานะขนาด `6px` + แถบ accent แนวตั้ง `2px`
- **ข้อห้ามเด็ดขาด:**
  - ห้ามใช้ gradient สีม่วง/น้ำเงินเรืองแสง, glow ฟุ้ง, glassmorphism, หรืออิโมจิตกแต่ง
  - ห้ามใช้ `letter-spacing` เป็นค่าลบหรือทำตัวอักษรเล็กกว่า `12px` (สระและวรรณยุกต์ภาษาไทยต้องอ่านชัดทุกระดับ)
  - ห้ามเปลี่ยนกลับเป็น Light Mode อัตโนมัติ (ล็อก `color-scheme: dark` เพื่อให้สีซับตรงกับเกม)
  - คำศัพท์ไทยต้องตรงตาม `CONTEXT.md` (`ซับระหว่างเล่น`, `ซับฉากสนทนา`, `กล่องตัวเลือกบทสนทนา`, `ค่าเยื้องตำแหน่ง`, `แพตช์ใช้ร่วม`, `คำแปลในโค้ดของ mod`)

---

## 3. Tokens & Standards

### Color Tokens (`design/tokens.css`)
- **5 Surface Steps:** `--surface-sunken` (`#0c0c0d`), `--surface-canvas` (`#121214`), `--surface-panel` (`#18181b`), `--surface-elevated` (`#222125`), `--surface-hover` (`#2a292e`)
- **3 Text Roles (WCAG AA ≥ 4.5:1):** `--ink-primary` (`#f2efe9`), `--ink-secondary` (`#b5b0a6`), `--ink-muted` (`#8c877e`)
- **Hairlines:** `--border-subtle` (7% ink), `--border-strong` (14% ink), `--highlight-top`
- **Focal Accent:** `--accent-primary` (`#d4a238`), `--accent-hover` (`#e0b24c`), `--accent-ink` (`#14110a`), `--accent-tint`
- **Semantic Status:** `--status-ok` (`#4cc38a`), `--status-warn` (`#e6a23c`), `--status-bad` (`#e5534b`)

### Typography, Spacing, Icons & Motion
- **Typography Scale (≥ 15px floor, `rem`-based on `1rem = 16px`):**
  - Page Title (`text-lg`): `22px` (`1.375rem`), weight `600`, line-height `1.35`
  - Dialog Title (`text-base`): `19px` (`1.1875rem`), weight `600`, line-height `1.4`
  - Panel Title (`text-panel`): `18px` (`1.125rem`), weight `500`, line-height `1.4`
  - Body / Controls / Nav (`text-sm`): `17px` (`1.0625rem`), weight `400–500`, line-height `1.6`
  - Helper / Description (`text-helper`): `16px` (`1rem`), weight `400`, line-height `1.6`
  - Meta / Badge / Mono (`text-xs`): `15px` (`0.9375rem`), `tabular-nums` สำหรับ `%` และพิกัด HUD
- **Spacing & Nested Radii:** กริด `4px`, Panel `12px` (`--radius-panel`), Control/Button/Input `8px` (`--radius-control`), Tag/Badge `6px` (`--radius-tag`)
- **Icons (`lucide-react`):** ขนาด `16px` (`h-4 w-4`) และ `strokeWidth={1.5}` สม่ำเสมอทั้งแอป ใช้สี `--ink-muted` หรือ `--ink-secondary` ยกเว้นปุ่มหลักและสถานะ
- **Motion:** Easing `--ease-out: cubic-bezier(0.22, 1, 0.36, 1)`, feedback `140ms`, เคารพ `prefers-reduced-motion: reduce`, เปลี่ยนเฉพาะ `background-color`, `border-color`, `color`, `opacity`, `transform` (ใช้ `scaleX` ใน ProgressBar)

---

## 4. Layout A & Contextual UI Rules

1. **โครง Sidebar 3 ลำดับชั้น + Top Page Header + Game Target Pill:**
   - Sidebar (`256px`, `--surface-sunken`) แบ่ง `หน้าหลัก` / `ปรับแต่ง` (4 หน้า) / `เครื่องมือ` (2 หน้า) และปุ่มช่วยเหลืองานด้านล่าง (`แบบสอบถาม`, `แจ้งปัญหา`, `อัปเดต`, `เกี่ยวกับ`)
   - Top Bar (`56px`) แสดงชื่อหน้าปัจจุบันด้านซ้าย และ **Game Target Pill** (PopoverMenu) ด้านขวาสำหรับดูโฟลเดอร์เกม สลับเกมที่ตรวจเจอ หรือเปิดโฟลเดอร์ `mods`
2. **Contextual Bottom Bar (`<footer>`):**
   - **ซ่อน Footer ถาวรทั้งหมด** ในสภาวะปกติเพื่อไม่ให้รกและกินพื้นที่หน้าจอ
   - แสดงเฉพาะเมื่อ `busy` (แถบความคืบหน้า + ยกเลิก) หรือเมื่ออยู่ในหน้าปรับแต่งแล้วมีการแก้ไขค่าที่ยังไม่ได้ติดตั้ง (`ติดตั้งการตั้งค่านี้เลย`)
3. **Contextual Controls:**
   - ปุ่ม `ถอนการติดตั้งภาษาไทย`, `เปิดโฟลเดอร์ mods`, `เช็ค % คำแปลล่าสุด` และ `สร้างไฟล์/zip` ย้ายเข้าเมนู `⋯` บนหน้าหลัก และแสดง `ถอนการติดตั้ง` เฉพาะเมื่อติดตั้งไว้แล้ว
   - ช่องภาษา (`tr` / `en` Xbox) ย้ายไป `โปรไฟล์และตั้งค่าขั้นสูง` (พร้อม auto-select `en` เมื่อตรวจพบร้านค้า Xbox)
   - ตัวเลือกที่ถูกปิดใช้งานในหน้าปรับแต่ง (เช่น สีบรรทัดที่ 2 เมื่อเลือกไทยล้วน, สีตัวละครเมื่อปิดแยกสี) จะ **ซ่อน** แทนการทิ้งกล่องเทา ๆ ให้รกสายตา

---

## 5. Redesign-Ready 3-Layer Frontend Architecture

```text
ui/src/
├── lib/ & hooks/          # ชั้นที่ 1: Headless Logic (ห้ามมี CSS/JSX layout)
├── design/                # ชั้นที่ 2: Design Tokens & Base Primitives (Button, Panel, PopoverMenu, Controls, Feedback, Dialog)
├── layouts/ & screens/    # ชั้นที่ 3: Swappable Views (AppShell + 7 Screens)
└── mocks/                 # ข้อมูลจำลองสำหรับ `npm run dev:mock`
```

1. **ห้าม hardcode ค่าสี (`#...`, `rgb(...)`) ใน `screens/` หรือ `layouts/`** (ยกเว้นสีตัวอย่างซับที่มาจาก `InstallOptions`)
2. **ห้ามเรียก `invoke()` โดยตรงใน Component** — เรียกผ่าน `lib/ipc.ts` และ `hooks/` เสมอ
