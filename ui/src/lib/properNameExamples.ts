export type ProperNameChoice = "double" | "thai" | "english";

export interface ProperNameExample {
  /** Primary label/tag example (menus, bestiary, inventory, map) */
  badge: string;
  /** Short in-game sentence example showing how this choice reads in context */
  sentence: string;
}

export const INLINE_NAME_TABS = new Set(["ชื่อตัวละคร", "ชื่อเมือง", "ชื่อมอนสเตอร์"]);

interface CategoryExampleSpec {
  supportsInline: boolean;
  double: { badge: string; sentenceInline: string; sentencePlain: string };
  thai: { badge: string; sentence: string };
  english: { badge: string; sentence: string };
}

const CATEGORY_EXAMPLES: Record<string, CategoryExampleSpec> = {
  ชื่อตัวละคร: {
    supportsInline: true,
    double: {
      badge: "Yennefer (เยนเนเฟอร์)",
      sentenceInline: "“เยนเนเฟอร์ฝากจดหมายไว้ให้เกรอลท์”",
      sentencePlain: "“Yennefer ฝากจดหมายไว้ให้ Geralt”",
    },
    thai: {
      badge: "เยนเนเฟอร์",
      sentence: "“เยนเนเฟอร์ฝากจดหมายไว้ให้เกรอลท์”",
    },
    english: {
      badge: "Yennefer",
      sentence: "“Yennefer ฝากจดหมายไว้ให้ Geralt”",
    },
  },
  ชื่อเมือง: {
    supportsInline: true,
    double: {
      badge: "White Orchard (ไวท์ออร์ชาร์ด)",
      sentenceInline: "“ออกเดินทางไปยังไวท์ออร์ชาร์ดก่อนค่ำ”",
      sentencePlain: "“ออกเดินทางไปยัง White Orchard ก่อนค่ำ”",
    },
    thai: {
      badge: "ไวท์ออร์ชาร์ด",
      sentence: "“ออกเดินทางไปยังไวท์ออร์ชาร์ดก่อนค่ำ”",
    },
    english: {
      badge: "White Orchard",
      sentence: "“ออกเดินทางไปยัง White Orchard ก่อนค่ำ”",
    },
  },
  ชื่อมอนสเตอร์: {
    supportsInline: true,
    double: {
      badge: "Griffin (กริฟฟิน)",
      sentenceInline: "“รับสัญญาจ้างล่ากริฟฟินที่ค่ายทหาร”",
      sentencePlain: "“รับสัญญาจ้างล่า Griffin ที่ค่ายทหาร”",
    },
    thai: {
      badge: "กริฟฟิน",
      sentence: "“รับสัญญาจ้างล่ากริฟฟินที่ค่ายทหาร”",
    },
    english: {
      badge: "Griffin",
      sentence: "“รับสัญญาจ้างล่า Griffin ที่ค่ายทหาร”",
    },
  },
  ชื่อเควส: {
    supportsInline: false,
    double: {
      badge: "Lilac and Gooseberries (ไลแลคและกูสเบอร์รี่)",
      sentenceInline: "เริ่มเควสใหม่: Lilac and Gooseberries (ไลแลคและกูสเบอร์รี่)",
      sentencePlain: "เริ่มเควสใหม่: Lilac and Gooseberries (ไลแลคและกูสเบอร์รี่)",
    },
    thai: {
      badge: "ไลแลคและกูสเบอร์รี่",
      sentence: "เริ่มเควสใหม่: ไลแลคและกูสเบอร์รี่",
    },
    english: {
      badge: "Lilac and Gooseberries",
      sentence: "เริ่มเควสใหม่: Lilac and Gooseberries",
    },
  },
  ชื่อสกิล: {
    supportsInline: false,
    double: {
      badge: "Igni (อิกนี) · Whirl (เหวี่ยงดาบ)",
      sentenceInline: "ปลดล็อกสกิล Igni (อิกนี) ระดับถัดไป",
      sentencePlain: "ปลดล็อกสกิล Igni (อิกนี) ระดับถัดไป",
    },
    thai: {
      badge: "อิกนี · เหวี่ยงดาบ",
      sentence: "ปลดล็อกสกิล อิกนี ระดับถัดไป",
    },
    english: {
      badge: "Igni · Whirl",
      sentence: "ปลดล็อกสกิล Igni ระดับถัดไป",
    },
  },
  ชื่อไอเทม: {
    supportsInline: false,
    double: {
      badge: "Swallow (สวอลโลว์)",
      sentenceInline: "ได้รับไอเทม Swallow (สวอลโลว์) x1",
      sentencePlain: "ได้รับไอเทม Swallow (สวอลโลว์) x1",
    },
    thai: {
      badge: "สวอลโลว์",
      sentence: "ได้รับไอเทม สวอลโลว์ x1",
    },
    english: {
      badge: "Swallow",
      sentence: "ได้รับไอเทม Swallow x1",
    },
  },
  ชื่อการ์ดเกวนต์: {
    supportsInline: false,
    double: {
      badge: "Geralt of Rivia (เกรอลท์แห่งริเวีย)",
      sentenceInline: "ได้รับ การ์ด Geralt of Rivia (เกรอลท์แห่งริเวีย)",
      sentencePlain: "ได้รับ การ์ด Geralt of Rivia (เกรอลท์แห่งริเวีย)",
    },
    thai: {
      badge: "เกรอลท์แห่งริเวีย",
      sentence: "ได้รับ การ์ด เกรอลท์แห่งริเวีย",
    },
    english: {
      badge: "Geralt of Rivia",
      sentence: "ได้รับ การ์ด Geralt of Rivia",
    },
  },
  ชื่ออื่นๆ: {
    supportsInline: false,
    double: {
      badge: "Wild Hunt (ไวลด์ฮันต์)",
      sentenceInline: "บันทึกหัวข้อ: Wild Hunt (ไวลด์ฮันต์)",
      sentencePlain: "บันทึกหัวข้อ: Wild Hunt (ไวลด์ฮันต์)",
    },
    thai: {
      badge: "ไวลด์ฮันต์",
      sentence: "บันทึกหัวข้อ: ไวลด์ฮันต์",
    },
    english: {
      badge: "Wild Hunt",
      sentence: "บันทึกหัวข้อ: Wild Hunt",
    },
  },
};

export function getCategoryProperNameExample(
  tabName: string,
  choice: ProperNameChoice,
  inlineNames: boolean,
): ProperNameExample {
  const spec = CATEGORY_EXAMPLES[tabName];
  if (!spec) {
    if (choice === "thai") {
      return { badge: "ชื่อภาษาไทย", sentence: `แสดงคำแปลภาษาไทยในหมวด ${tabName}` };
    }
    if (choice === "english") {
      return { badge: "Original Name", sentence: `คงชื่อต้นฉบับภาษาอังกฤษในหมวด ${tabName}` };
    }
    return {
      badge: "English (ไทย)",
      sentence: `แสดงชื่อ 2 ภาษา อังกฤษ (ไทย) ในหมวด ${tabName}`,
    };
  }
  if (choice === "thai") return spec.thai;
  if (choice === "english") return spec.english;
  return {
    badge: spec.double.badge,
    sentence:
      spec.supportsInline && inlineNames
        ? spec.double.sentenceInline
        : spec.double.sentencePlain,
  };
}

export function getProperNameSheetChoice(sheet: {
  enabled: boolean;
  name_mode: string;
}): ProperNameChoice {
  if (!sheet.enabled) return "english";
  return sheet.name_mode === "thai" ? "thai" : "double";
}
