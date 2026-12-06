/*
 * รายชื่อผู้มีส่วนร่วมและเครดิตสำหรับหน้าต่าง "เกี่ยวกับ ThaiW3Setup"
 *
 * วิธีเพิ่มเครดิตในอนาคต:
 * - เพิ่มผู้มีส่วนร่วม: เติมรายการ `{ name: "...", role?: "..." }` ในหมวดที่ต้องการภายใน `CREDIT_SECTIONS`
 * - เพิ่มหมวดใหม่ (เช่น ผู้ทดสอบ, ชุมชน): เพิ่ม object ใหม่ใน `CREDIT_SECTIONS` โดยปรับ `title` / `subtitle` ได้ทันที
 * - เพิ่มฟอนต์: เติมรายการ `{ name: "...", credit: "..." }` ใน `FONT_CREDITS`
 * - เพิ่มทรัพยากร/ขอบคุณพิเศษ: เติมรายการใน `RESOURCE_CREDITS` (ใส่ลิงก์ได้ด้วย `{ label, url }`)
 */

export interface CreditMember {
  name: string;
  role?: string;
}

export interface CreditSection {
  id: string;
  title: string;
  subtitle: string;
  members: CreditMember[];
}

export interface FontCredit {
  name: string;
  credit: string;
}

export type CreditTextPart = string | { label: string; url: string };

export interface ResourceCredit {
  id: string;
  label: string;
  parts: CreditTextPart[];
}

export const CREDIT_SECTIONS: CreditSection[] = [
  {
    id: "setup",
    title: "ผู้พัฒนาโปรแกรมติดตั้ง",
    subtitle: "SETUP & ENGINEERING",
    members: [
      { name: "ภาคภูมิ ใจเสนอ", role: "Source code" },
      { name: "F0rD (พีรศักดิ์ แซ่ตัน)" },
      { name: "AeyXD" },
    ],
  },
  {
    id: "translation",
    title: "ทีมแปลภาษาไทย",
    subtitle: "THAI LOCALIZATION",
    members: [
      { name: "ผู้มีส่วนร่วมการแปลจากกลุ่ม The Witcher Thailand" },
      { name: "ทีม w3tu / Kuntoon" },
      { name: "Thanawat Waewsri" },
      { name: "F0rD (พีรศักดิ์ แซ่ตัน)" },
    ],
  },
  {
    id: "proofreading",
    title: "ผู้ตรวจสอบและปรับปรุงคำแปล",
    subtitle: "EDITING & QA",
    members: [{ name: "Thanawat Waewsri" }],
  },
];

export const FONT_CREDITS: FontCredit[] = [
  { name: "CS PraKas", credit: "ออกแบบโดย คุณชนก สามิติ" },
  {
    name: "Layiji MaHaNiYom",
    credit: "ออกแบบโดย คุณนำโชค สินมงคลรักษา | เลย์อิจิ",
  },
  { name: "Prompt", credit: "ออกแบบโดย คัดสรร ดีมาก" },
  {
    name: "Sarabun",
    credit: "ออกแบบโดย คุณศุภกิจ เฉลิมลาภ ปรับปรุงโดย คัดสรร ดีมาก",
  },
  {
    name: "Srisakdi",
    credit: "ออกแบบโดย ทีม อักษราเมธี (ไพโรจน์ เปี่ยมประจักพงษ์ และ บวร จรดล) ปรับปรุงโดย คัดสรร ดีมาก",
  },
  {
    name: "supermarket",
    credit: "ออกแบบโดย คุณฉัตรณรงค์ จริงศุภธาดา | ซูเปอร์สโตร์",
  },
];

export const RESOURCE_CREDITS: ResourceCredit[] = [
  {
    id: "dual-sub",
    label: "patch ซับสองภาษาต้นฉบับ",
    parts: ["svvv"],
  },
  {
    id: "hud-bg",
    label: "ภาพพื้นหลังในหน้าต่างปรับตำแหน่งซับ",
    parts: [
      "MILOGAME_AVIF HDR (",
      {
        label: "อัลบั้ม Zonerama",
        url: "https://eu.zonerama.com/PrestigiousCap4934/Album/16612460",
      },
      ")",
    ],
  },
  {
    id: "word-wrap-dict",
    label: "พจนานุกรมตัดคำ (65,758 คำ)",
    parts: [
      "union ของ ",
      {
        label: "pythainlp corpus",
        url: "https://github.com/PyThaiNLP/pythainlp",
      },
      " (Apache License 2.0) และ ICU thaidict (Unicode License) — รวมผ่าน ",
      {
        label: "thaiwrap",
        url: "https://github.com/AeyXD/thaiwrap",
      },
    ],
  },
  {
    id: "icons",
    label: "ไอคอนปุ่ม",
    parts: [
      {
        label: "Material Symbols",
        url: "https://github.com/google/material-design-icons",
      },
      " ของ Google (Apache License 2.0) สร้างด้วย devtools/make_ui_icons.py",
    ],
  },
];

export const LEGAL_NOTICE =
  "The Witcher 3: Wild Hunt © CD PROJEKT S.A. โปรแกรมนี้เป็นผลงานของแฟนเกม ไม่เกี่ยวข้องกับ CD PROJEKT RED";
