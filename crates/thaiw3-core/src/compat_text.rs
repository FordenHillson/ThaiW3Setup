//! Thai for ActionScript string tables, Gwent HUD alignment, action-mark centering, and menu titles.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::abc_patch::{string_pool, u30, DO_ABC};
use crate::text_builder::guard_trailing_mark;
use crate::thai_wrap::{load_words, ThaiWrapper};

pub const OP_PUSHSTRING: u8 = 0x2C;
pub const LOC_CODES: [&str; 2] = ["EN", "TR"];

pub const MARK_Y_FACTOR_FROM: u8 = 19; // 0.6
pub const MARK_Y_FACTOR_TO: u8 = 4; // 0.5
const MARK_Y_PREFIX: [u8; 2] = [0xA1, 0x2F];
const MARK_Y_SUFFIX: [u8; 2] = [0xA2, 0xA0];

pub const GWENT_OPPONENT_NAME_DTY: i32 = 200;
pub const GWENT_PLAYER_NAME_DTY: i32 = -200;
pub const GWENT_SCORE_DTY: i32 = -140;

pub fn ink_and_iron_texts() -> HashMap<String, String> {
    [
        ("Lv {0}", "เลเวล {0}"),
        ("Ready to craft", "พร้อมสร้าง"),
        ("Maximum sockets", "ช่องใส่รูนเต็มแล้ว"),
        ("New socket", "ช่องใส่รูนใหม่"),
        ("Equip a mutagen to add a group bonus", "ใส่สารกลายพันธุ์เพื่อรับโบนัสกลุ่ม"),
        ("No mutagen", "ไม่มีสารกลายพันธุ์"),
        ("Mutagen slot locked", "ช่องสารกลายพันธุ์ล็อคอยู่"),
        ("Unlocks at {0} skill points earned", "ปลดล็อคเมื่อได้แต้มทักษะครบ {0} แต้ม"),
        ("Available", "ใช้ได้"),
        ("Equipped", "สวมใส่แล้ว"),
        ("Group {0}, slot {1}", "กลุ่ม {0} ช่อง {1}"),
        ("In the tree", "ในสายทักษะ"),
        ("Leads to  {0}", "นำไปสู่  {0}"),
        ("Learned", "เรียนแล้ว"),
        ("Locked", "ล็อคอยู่"),
        ("Mutagens held", "สารกลายพันธุ์ที่มี"),
        ("No mutagen in this group.", "กลุ่มนี้ไม่มีสารกลายพันธุ์"),
        (
            "The group mutagen is another colour: no synergy with this skill. Bonus {0}",
            "สารกลายพันธุ์ของกลุ่มเป็นคนละสี ไม่เสริมกับทักษะนี้ โบนัส {0}",
        ),
        ("Not equipped", "ยังไม่ได้สวมใส่"),
        ("Not learned yet", "ยังไม่ได้เรียน"),
        ("Requires  {0}", "ต้องมี  {0}"),
        ("Select a skill in the tree to read what it does.", "เลือกทักษะในสายทักษะเพื่ออ่านว่าทำอะไรได้"),
        (
            "Mutagen synergy: this skill raises the group bonus. Now {0}",
            "สารกลายพันธุ์เสริมกัน ทักษะนี้เพิ่มโบนัสกลุ่ม ตอนนี้ {0}",
        ),
        ("Armorer", "ช่างทำชุดเกราะ"),
        ("Auction", "ประมูล"),
        ("Axii", "Axii"),
        ("Back", "กลับ"),
        ("Bribe", "ติดสินบน"),
        ("Contract", "สัญญาจ้าง"),
        ("Craftsman", "ช่างฝีมือ"),
        ("Dice poker", "โป๊กเกอร์ลูกเต๋า"),
        ("Drinking", "ดื่ม"),
        ("Fistfight", "ดวลหมัด"),
        ("Gift", "ของขวัญ"),
        ("Gwent", "Gwent"),
        ("Barber", "ช่างตัดผม"),
        ("House", "บ้าน"),
        ("Knife throwing", "ปามีด"),
        ("Leave", "จากไป"),
        ("Persuade", "โน้มน้าว"),
        ("Runewright", "Runewright"),
        ("Shave", "โกนหนวด"),
        ("Blacksmith", "ช่างตีเหล็ก"),
        ("Stash", "กล่องเก็บของ"),
        ("Teacher", "ครู"),
        ("Shop", "ร้านขายของ"),
        ("Fast Travel", "เดินทางเร็ว"),
        ("Wager", "พนัน"),
        ("Arm wrestling", "งัดข้อ"),
        ("Inventory", "ช่องเก็บของ"),
        ("Select an item to preview", "เลือกไอเท็มเพื่อดูตัวอย่าง"),
        ("The items that fit it open right beside it.", "ไอเท็มที่ใส่ได้จะเปิดขึ้นข้างๆ"),
        ("Choose a slot", "เลือกช่อง"),
        ("Compare", "เปรียบเทียบ"),
        ("{0} fit", "ใส่ได้ {0}"),
        ("Nothing in your bag fits here.", "ไม่มีของในกระเป๋าที่ใส่ช่องนี้ได้"),
        ("Satchel", "ย่าม"),
        ("Items that fit no slot", "ไอเท็มที่ไม่มีช่องใส่"),
        ("{0} more", "อีก {0}"),
        ("Hide background", "ซ่อนพื้นหลัง"),
        ("Show background", "แสดงพื้นหลัง"),
        ("Sections", "หมวด"),
        ("Jump to day", "ไปยังวัน"),
        ("New save", "เซฟใหม่"),
        ("It will be replaced by the current game.", "เซฟนี้จะถูกแทนที่ด้วยเกมปัจจุบัน"),
        ("Overwrite this save?", "บันทึกทับเซฟนี้หรือไม่?"),
        ("Overwrite", "บันทึกทับ"),
        ("Paused", "หยุดชั่วคราว"),
        ("Dawn", "รุ่งสาง"),
        ("Dusk", "พลบค่ำ"),
        ("Midnight", "เที่ยงคืน"),
        ("Noon", "เที่ยงวัน"),
        ("Hide card", "ซ่อนการ์ด"),
        ("Show card", "แสดงการ์ด"),
        ("Quest", "เควส"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

pub fn ink_and_iron_titles() -> HashMap<String, String> {
    [
        ("THE WITCHER", "เดอะ วิทเชอร์"),
        ("WILD HUNT", "ไวลด์ ฮันท์"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

fn shared_wrapper() -> &'static ThaiWrapper {
    static WRAPPER: OnceLock<ThaiWrapper> = OnceLock::new();
    WRAPPER.get_or_init(|| {
        let words = load_words().unwrap_or_default();
        ThaiWrapper::new(words)
    })
}

pub fn prepare(text: &str) -> String {
    guard_trailing_mark(&shared_wrapper().wrap(text))
}

pub fn u30_bytes(mut v: usize, width: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let b = (v & 0x7F) as u8;
        v >>= 7;
        out.push(b);
        if v == 0 && out.len() >= width {
            break;
        }
        *out.last_mut().unwrap() |= 0x80;
    }
    out
}

fn pushes(d: &[u8], idx: usize, start: usize) -> Vec<usize> {
    let mut needle = Vec::with_capacity(6);
    needle.push(OP_PUSHSTRING);
    needle.extend_from_slice(&u30_bytes(idx, 0));
    let mut found = Vec::new();
    let mut p = start;
    while let Some(rel) = d[p..].windows(needle.len()).position(|w| w == needle) {
        let abs = p + rel;
        found.push(abs);
        p = abs + 1;
    }
    found
}

#[derive(Clone)]
struct Entry {
    code: &'static str,
    value: usize,
    operand: usize,
    width: usize,
}

fn loc_rows(d: &[u8], strings: &[String], code_start: usize) -> Vec<Vec<Entry>> {
    let mut events = Vec::new();
    for (code_idx, s) in strings.iter().enumerate() {
        let Some(&code) = LOC_CODES.iter().find(|&&c| c == s.as_str()) else {
            continue;
        };
        for p in pushes(d, code_idx, code_start) {
            let Ok((_, q)) = u30(d, p + 1) else {
                continue;
            };
            if d.get(q) == Some(&OP_PUSHSTRING) {
                if let Ok((value, end)) = u30(d, q + 1) {
                    if value > 0 && value < strings.len() {
                        events.push(Entry {
                            code,
                            value,
                            operand: q + 1,
                            width: end - q - 1,
                        });
                    }
                }
            }
        }
    }
    events.sort_by_key(|e| e.operand);
    let mut rows: Vec<Vec<Entry>> = Vec::new();
    for e in events {
        if e.code == LOC_CODES[0] || rows.is_empty() {
            rows.push(Vec::new());
        }
        rows.last_mut().unwrap().push(e);
    }
    rows
}

fn zero_draw_letter_spacing(abc: &mut [u8], code_start: usize) -> usize {
    let mut patched = 0usize;
    let mut j = code_start;
    while j + 4 < abc.len() {
        if abc[j] == 0x24 && matches!(abc[j + 2], 0x46 | 0x4F) {
            if let Ok((_, q)) = u30(abc, j + 3) {
                if q < abc.len() && abc[q] == 9 && abc[j + 1] != 0 {
                    abc[j + 1] = 0;
                    patched += 1;
                    j = q + 1;
                    continue;
                }
            }
        }
        j += 1;
    }
    patched
}

fn read_bits(data: &[u8], mut bit_pos: usize, n: usize) -> (i32, usize) {
    let mut v = 0i32;
    for _ in 0..n {
        let byte = data[bit_pos >> 3];
        let bit = 7 - (bit_pos & 7);
        v = (v << 1) | i32::from((byte >> bit) & 1);
        bit_pos += 1;
    }
    (v, bit_pos)
}

fn read_sbits(data: &[u8], bit_pos: usize, n: usize) -> (i32, usize) {
    let (mut v, next) = read_bits(data, bit_pos, n);
    if n > 0 && (v & (1 << (n - 1))) != 0 {
        v -= 1 << n;
    }
    (v, next)
}

fn sbits_needed(v: i32) -> usize {
    let mut n = 1usize;
    while n < 31 {
        let min = -(1i64 << (n - 1));
        let max = 1i64 << (n - 1);
        if i64::from(v) >= min && i64::from(v) < max {
            return n;
        }
        n += 1;
    }
    32
}

fn write_bits(data: &mut Vec<u8>, mut bit_pos: usize, n: usize, value: i32) -> usize {
    let mask = if n >= 32 {
        u32::MAX
    } else if n > 0 {
        (1u32 << n) - 1
    } else {
        0
    };
    let u = (value as u32) & mask;
    for i in (0..n).rev() {
        let byte_i = bit_pos >> 3;
        while byte_i >= data.len() {
            data.push(0);
        }
        let b = 7 - (bit_pos & 7);
        if ((u >> i) & 1) != 0 {
            data[byte_i] |= 1 << b;
        } else {
            data[byte_i] &= !(1 << b);
        }
        bit_pos += 1;
    }
    bit_pos
}

fn parse_place_matrix(place: &[u8]) -> Option<(usize, usize, i32, i32, usize)> {
    let flags = *place.first()?;
    if (flags & 0x04) == 0 {
        return None;
    }
    let p = 3 + if (flags & 0x02) != 0 { 2 } else { 0 };
    let mut bit = p * 8;
    let (has_scale, b1) = read_bits(place, bit, 1);
    bit = b1;
    if has_scale != 0 {
        let (n, b2) = read_bits(place, bit, 5);
        let (_, b3) = read_sbits(place, b2, n as usize);
        let (_, b4) = read_sbits(place, b3, n as usize);
        bit = b4;
    }
    let (has_rotate, b5) = read_bits(place, bit, 1);
    bit = b5;
    if has_rotate != 0 {
        let (n, b6) = read_bits(place, bit, 5);
        let (_, b7) = read_sbits(place, b6, n as usize);
        let (_, b8) = read_sbits(place, b7, n as usize);
        bit = b8;
    }
    let nbits_at = bit;
    let (nbits, b9) = read_bits(place, bit, 5);
    let (tx, b10) = read_sbits(place, b9, nbits as usize);
    let (ty, b11) = read_sbits(place, b10, nbits as usize);
    Some((p * 8, nbits_at, tx, ty, b11))
}

fn bump_place_matrix(place: &[u8], dtx: i32, dty: i32) -> Option<Vec<u8>> {
    let (_start, nbits_at, tx, ty, matrix_end) = parse_place_matrix(place)?;
    let new_tx = tx + dtx;
    let new_ty = ty + dty;
    let (old_nbits, _) = read_bits(place, nbits_at, 5);
    if old_nbits > 0 {
        let limit = 1i64 << (old_nbits - 1);
        if i64::from(new_tx) >= -limit
            && i64::from(new_tx) < limit
            && i64::from(new_ty) >= -limit
            && i64::from(new_ty) < limit
        {
            let mut out = place.to_vec();
            let mut bit = nbits_at;
            bit = write_bits(&mut out, bit, 5, old_nbits);
            bit = write_bits(&mut out, bit, old_nbits as usize, new_tx);
            write_bits(&mut out, bit, old_nbits as usize, new_ty);
            return Some(out);
        }
    }

    let need = sbits_needed(new_tx).max(sbits_needed(new_ty)).max(1);
    let old_after = matrix_end.div_ceil(8);
    let mut out = if (nbits_at & 7) != 0 {
        let mut v = place[..(nbits_at >> 3) + 1].to_vec();
        let last = v.last_mut().unwrap();
        *last &= (0xFFu16 << (8 - (nbits_at & 7))) as u8;
        v
    } else {
        place[..(nbits_at >> 3)].to_vec()
    };
    let mut bit = nbits_at;
    bit = write_bits(&mut out, bit, 5, need as i32);
    bit = write_bits(&mut out, bit, need, new_tx);
    bit = write_bits(&mut out, bit, need, new_ty);
    if (bit & 7) != 0 {
        bit = write_bits(&mut out, bit, 8 - (bit & 7), 0);
    }
    out.truncate(bit >> 3);
    out.extend_from_slice(&place[old_after..]);
    Some(out)
}

fn encode_tag(tag: u16, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 6);
    if payload.len() < 0x3F {
        out.extend_from_slice(&((tag << 6) | payload.len() as u16).to_le_bytes());
    } else {
        out.extend_from_slice(&((tag << 6) | 0x3F).to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    }
    out.extend_from_slice(payload);
    out
}

pub fn shift_game_version(body: &[u8], dtx_twips: i32, dty_twips: i32) -> Option<Vec<u8>> {
    let needle = b"txtVersion\0";
    let mut moved = 0usize;

    fn walk(
        data: &[u8],
        root: bool,
        needle: &[u8],
        dtx: i32,
        dty: i32,
        moved: &mut usize,
    ) -> Vec<u8> {
        let mut p = if root {
            let nbits = (data[0] >> 3) as usize;
            (5 + 4 * nbits).div_ceil(8) + 4
        } else {
            0
        };
        let mut out = if root { data[..p].to_vec() } else { Vec::new() };
        while p + 2 <= data.len() {
            let code_len = u16::from_le_bytes([data[p], data[p + 1]]);
            let tag = code_len >> 6;
            let mut ln = (code_len & 0x3F) as usize;
            let mut hp = p + 2;
            if ln == 0x3F {
                ln = u32::from_le_bytes(data[hp..hp + 4].try_into().unwrap()) as usize;
                hp += 4;
            }
            let payload = &data[hp..hp + ln];
            if tag == 39 && payload.len() >= 4 {
                let nested = walk(&payload[4..], false, needle, dtx, dty, moved);
                let mut combined = payload[..4].to_vec();
                combined.extend_from_slice(&nested);
                out.extend_from_slice(&encode_tag(tag, &combined));
            } else if tag == 26 && payload.windows(needle.len()).any(|w| w == needle) {
                if let Some(bumped) = bump_place_matrix(payload, dtx, dty) {
                    out.extend_from_slice(&encode_tag(tag, &bumped));
                    *moved += 1;
                } else {
                    out.extend_from_slice(&data[p..hp + ln]);
                }
            } else {
                out.extend_from_slice(&data[p..hp + ln]);
            }
            p = hp + ln;
            if tag == 0 {
                break;
            }
        }
        out.extend_from_slice(&data[p..]);
        out
    }

    let res = walk(body, true, needle, dtx_twips, dty_twips, &mut moved);
    if moved == 0 {
        None
    } else {
        Some(res)
    }
}

fn symbol_classes(body: &[u8]) -> HashMap<u16, String> {
    let nbits = (body[0] >> 3) as usize;
    let mut p = (5 + 4 * nbits).div_ceil(8) + 4;
    let mut out = HashMap::new();
    while p + 2 <= body.len() {
        let code_len = u16::from_le_bytes([body[p], body[p + 1]]);
        let tag = code_len >> 6;
        let mut ln = (code_len & 0x3F) as usize;
        let mut hp = p + 2;
        if ln == 0x3F {
            ln = u32::from_le_bytes(body[hp..hp + 4].try_into().unwrap()) as usize;
            hp += 4;
        }
        if tag == 76 && ln >= 2 {
            let n = u16::from_le_bytes([body[hp], body[hp + 1]]) as usize;
            let mut q = hp + 2;
            for _ in 0..n {
                if q + 2 > hp + ln {
                    break;
                }
                let cid = u16::from_le_bytes([body[q], body[q + 1]]);
                q += 2;
                let Some(rel_z) = body[q..hp + ln].iter().position(|&b| b == 0) else {
                    break;
                };
                out.insert(
                    cid,
                    String::from_utf8_lossy(&body[q..q + rel_z]).into_owned(),
                );
                q += rel_z + 1;
            }
        }
        p = hp + ln;
        if tag == 0 {
            break;
        }
    }
    out
}

fn gwent_place_dty(sprite_name: &str, payload: &[u8]) -> Option<i32> {
    let score = b"txtScore\0";
    if payload.windows(score.len()).any(|w| w == score) {
        return Some(GWENT_SCORE_DTY);
    }
    let has_name = [b"txtPlayerName\0".as_slice(), b"txtFactionName\0".as_slice()]
        .iter()
        .any(|n| payload.windows(n.len()).any(|w| w == *n));
    if !has_name {
        return None;
    }
    match sprite_name.rsplit('.').next() {
        Some("PlayerRendererOpponent") => Some(GWENT_OPPONENT_NAME_DTY),
        Some("PlayerRenderer") => Some(GWENT_PLAYER_NAME_DTY),
        _ => None,
    }
}

pub fn align_gwent_hud(body: &[u8]) -> Option<Vec<u8>> {
    let symbols = symbol_classes(body);
    let has_renderer = symbols.values().any(|n| {
        matches!(
            n.rsplit('.').next(),
            Some("PlayerRenderer" | "PlayerRendererOpponent")
        )
    });
    if !has_renderer {
        return None;
    }
    let mut moved = 0usize;

    fn walk(
        data: &[u8],
        root: bool,
        sprite_id: Option<u16>,
        symbols: &HashMap<u16, String>,
        moved: &mut usize,
    ) -> Vec<u8> {
        let mut p = if root {
            let nbits = (data[0] >> 3) as usize;
            (5 + 4 * nbits).div_ceil(8) + 4
        } else {
            0
        };
        let mut out = if root { data[..p].to_vec() } else { Vec::new() };
        let sprite_name = sprite_id
            .and_then(|id| symbols.get(&id))
            .map(String::as_str)
            .unwrap_or("");
        while p + 2 <= data.len() {
            let code_len = u16::from_le_bytes([data[p], data[p + 1]]);
            let tag = code_len >> 6;
            let mut ln = (code_len & 0x3F) as usize;
            let mut hp = p + 2;
            if ln == 0x3F {
                ln = u32::from_le_bytes(data[hp..hp + 4].try_into().unwrap()) as usize;
                hp += 4;
            }
            let payload = &data[hp..hp + ln];
            if tag == 39 && payload.len() >= 4 {
                let sid = u16::from_le_bytes([payload[0], payload[1]]);
                let nested = walk(&payload[4..], false, Some(sid), symbols, moved);
                let mut combined = payload[..4].to_vec();
                combined.extend_from_slice(&nested);
                out.extend_from_slice(&encode_tag(tag, &combined));
            } else if tag == 26 {
                if let Some(dty) = gwent_place_dty(sprite_name, payload) {
                    if let Some(bumped) = bump_place_matrix(payload, 0, dty) {
                        out.extend_from_slice(&encode_tag(tag, &bumped));
                        *moved += 1;
                    } else {
                        out.extend_from_slice(&data[p..hp + ln]);
                    }
                } else {
                    out.extend_from_slice(&data[p..hp + ln]);
                }
            } else {
                out.extend_from_slice(&data[p..hp + ln]);
            }
            p = hp + ln;
            if tag == 0 {
                break;
            }
        }
        out.extend_from_slice(&data[p..]);
        out
    }

    let res = walk(body, true, None, &symbols, &mut moved);
    if moved == 0 {
        None
    } else {
        Some(res)
    }
}

pub fn translate_abc(
    d: &[u8],
    table: &HashMap<String, String>,
    plain: Option<&HashMap<String, String>>,
) -> Option<(Vec<u8>, usize)> {
    let nul_rel = d.get(4..)?.iter().position(|&b| b == 0)?;
    let abc = 4 + nul_rel + 1;
    let (pool_start, spans, pool_end) = string_pool(d, abc).ok()?;
    let mut strings = Vec::with_capacity(spans.len() + 1);
    strings.push(String::new());
    for &(a, b) in &spans {
        strings.push(String::from_utf8_lossy(&d[a..b]).into_owned());
    }

    let mut replaced: HashMap<usize, &String> = HashMap::new();
    if let Some(pl) = plain {
        for (i, s) in strings.iter().enumerate() {
            if let Some(val) = pl.get(s) {
                replaced.insert(i, val);
            }
        }
    }
    if replaced.is_empty() && !strings.iter().any(|s| LOC_CODES.contains(&s.as_str())) {
        return None;
    }

    let mut added_order: Vec<String> = Vec::new();
    let mut added_map: HashMap<String, usize> = HashMap::new();
    let mut repoint: Vec<(Entry, usize)> = Vec::new();

    if !table.is_empty() {
        for row in loc_rows(d, &strings, pool_end) {
            let Some(en) = row.iter().find(|e| e.code == LOC_CODES[0]) else {
                continue;
            };
            let Some(thai_raw) = table.get(&strings[en.value]) else {
                continue;
            };
            let thai = prepare(thai_raw);
            let idx = if let Some(&existing) = added_map.get(&thai) {
                existing
            } else {
                let next = strings.len() + added_order.len();
                added_map.insert(thai.clone(), next);
                added_order.push(thai.clone());
                next
            };
            for e in row {
                let cap = 1usize.checked_shl((7 * e.width) as u32).unwrap_or(usize::MAX);
                if idx < cap && strings[e.value] != thai {
                    repoint.push((e, idx));
                }
            }
        }
    }

    if repoint.is_empty() && replaced.is_empty() {
        return None;
    }

    let mut pool = u30_bytes(strings.len() + added_order.len(), 0);
    for (idx_0, &(a, b)) in spans.iter().enumerate() {
        let i = idx_0 + 1;
        let raw = if let Some(val) = replaced.get(&i) {
            val.as_bytes()
        } else {
            &d[a..b]
        };
        pool.extend_from_slice(&u30_bytes(raw.len(), 0));
        pool.extend_from_slice(raw);
    }
    for thai in &added_order {
        let raw = thai.as_bytes();
        pool.extend_from_slice(&u30_bytes(raw.len(), 0));
        pool.extend_from_slice(raw);
    }

    let mut out = Vec::with_capacity(d.len() + pool.len());
    out.extend_from_slice(&d[..pool_start]);
    out.extend_from_slice(&pool);
    out.extend_from_slice(&d[pool_end..]);

    let shift = pool.len() as isize - (pool_end - pool_start) as isize;
    for (e, idx) in &repoint {
        let pos = (e.operand as isize + shift) as usize;
        let encoded = u30_bytes(*idx, e.width);
        out[pos..pos + e.width].copy_from_slice(&encoded);
    }
    zero_draw_letter_spacing(&mut out, pool_start + pool.len());
    Some((out, repoint.len() + replaced.len()))
}

pub fn align_dialog_action_mark(body: &[u8]) -> Option<Vec<u8>> {
    let nbits = (body[0] >> 3) as usize;
    let mut p = (5 + 4 * nbits).div_ceil(8) + 4;
    let mut out = body[..p].to_vec();
    let mut changed = 0usize;
    let needle = [
        MARK_Y_PREFIX[0],
        MARK_Y_PREFIX[1],
        MARK_Y_FACTOR_FROM,
        MARK_Y_SUFFIX[0],
        MARK_Y_SUFFIX[1],
    ];
    let replacement = u30_bytes(usize::from(MARK_Y_FACTOR_TO), 0);

    while p + 2 <= body.len() {
        let code_len = u16::from_le_bytes([body[p], body[p + 1]]);
        let tag = code_len >> 6;
        let mut ln = (code_len & 0x3F) as usize;
        let mut hp = p + 2;
        if ln == 0x3F {
            ln = u32::from_le_bytes(body[hp..hp + 4].try_into().unwrap()) as usize;
            hp += 4;
        }
        if tag == DO_ABC {
            let mut chunk = body[hp..hp + ln].to_vec();
            let mut sites = Vec::new();
            let mut pos = 0usize;
            while let Some(rel) = chunk[pos..].windows(needle.len()).position(|w| w == needle) {
                let abs = pos + rel;
                sites.push(abs + 2);
                pos = abs + 1;
            }
            for &op in &sites {
                chunk[op] = replacement[0];
                changed += 1;
            }
            if !sites.is_empty() {
                out.extend_from_slice(&((tag << 6) | 0x3F).to_le_bytes());
                out.extend_from_slice(&(chunk.len() as u32).to_le_bytes());
                out.extend_from_slice(&chunk);
            } else {
                out.extend_from_slice(&body[p..hp + ln]);
            }
        } else {
            out.extend_from_slice(&body[p..hp + ln]);
        }
        p = hp + ln;
        if tag == 0 {
            break;
        }
    }
    if changed == 0 {
        None
    } else {
        out.extend_from_slice(&body[p..]);
        Some(out)
    }
}

pub fn translate_swf(
    body: &[u8],
    table: &HashMap<String, String>,
    plain: Option<&HashMap<String, String>>,
) -> Option<Vec<u8>> {
    let nbits = (body[0] >> 3) as usize;
    let mut p = (5 + 4 * nbits).div_ceil(8) + 4;
    let mut out = body[..p].to_vec();
    let mut changed = 0usize;

    while p + 2 <= body.len() {
        let code_len = u16::from_le_bytes([body[p], body[p + 1]]);
        let tag = code_len >> 6;
        let mut ln = (code_len & 0x3F) as usize;
        let mut hp = p + 2;
        if ln == 0x3F {
            ln = u32::from_le_bytes(body[hp..hp + 4].try_into().unwrap()) as usize;
            hp += 4;
        }
        if tag == DO_ABC {
            if let Some((new_abc, n)) = translate_abc(&body[hp..hp + ln], table, plain) {
                out.extend_from_slice(&((tag << 6) | 0x3F).to_le_bytes());
                out.extend_from_slice(&(new_abc.len() as u32).to_le_bytes());
                out.extend_from_slice(&new_abc);
                changed += n;
            } else {
                let mut chunk = body[hp..hp + ln].to_vec();
                let n = if let Some(nul) = chunk.get(4..).and_then(|s| s.iter().position(|&b| b == 0))
                {
                    if let Ok((_, _, pool_end)) = string_pool(&chunk, 4 + nul + 1) {
                        zero_draw_letter_spacing(&mut chunk, pool_end)
                    } else {
                        0
                    }
                } else {
                    0
                };
                if n > 0 {
                    out.extend_from_slice(&((tag << 6) | 0x3F).to_le_bytes());
                    out.extend_from_slice(&(chunk.len() as u32).to_le_bytes());
                    out.extend_from_slice(&chunk);
                    changed += n;
                } else {
                    out.extend_from_slice(&body[p..hp + ln]);
                }
            }
        } else {
            out.extend_from_slice(&body[p..hp + ln]);
        }
        p = hp + ln;
        if tag == 0 {
            break;
        }
    }

    if changed == 0 {
        None
    } else {
        out.extend_from_slice(&body[p..]);
        Some(out)
    }
}

pub fn apply_translator(
    body: &[u8],
    table: &HashMap<String, String>,
    plain: Option<&HashMap<String, String>>,
) -> Option<Vec<u8>> {
    let translated = translate_swf(body, table, plain);
    let mut base = translated.clone().unwrap_or_else(|| body.to_vec());
    let mut changed = translated.is_some();

    if plain.is_some_and(|p| !p.is_empty()) {
        if let Some(shifted) = shift_game_version(&base, 2400, 0) {
            base = shifted;
            changed = true;
        }
    }
    if let Some(out) = align_dialog_action_mark(&base) {
        base = out;
        changed = true;
    }
    if let Some(out) = align_gwent_hud(&base) {
        base = out;
        changed = true;
    }
    if changed {
        Some(base)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u30_encoding_pads_to_requested_width() {
        assert_eq!(u30_bytes(5, 0), vec![5]);
        assert_eq!(u30_bytes(5, 2), vec![0x85, 0x00]);
        let (decoded, end) = u30(&u30_bytes(5, 2), 0).unwrap();
        assert_eq!((decoded, end), (5, 2));
    }

    #[test]
    fn bump_place_matrix_widens_nbits_when_needed() {
        // PlaceObject2: flags=0x06 (HasCharacter|HasMatrix), depth=1, cid=2,
        // matrix: has_scale=0, has_rotate=0, nbits=2, tx=1, ty=-1 -> bits: 0 0 00010 01 11 0000 = 0x04 0xE0
        let place = vec![0x06, 0x01, 0x00, 0x02, 0x00, 0x04, 0xE0];
        let bumped = bump_place_matrix(&place, 2400, 0).unwrap();
        let (_, _, tx, ty, _) = parse_place_matrix(&bumped).unwrap();
        assert_eq!((tx, ty), (2401, -1));
    }
}
