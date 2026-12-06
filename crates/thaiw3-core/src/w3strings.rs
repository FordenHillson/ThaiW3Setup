//! Reader/writer for Witcher 3 `.w3strings` files (`RTSW`).

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

pub const LANGUAGES: &[(&str, (u32, u32))] = &[
    ("pl", (0x8349_6237, 0x7394_6816)),
    ("en", (0x4397_5139, 0x7932_1793)),
    ("de", (0x7588_6138, 0x4279_1159)),
    ("it", (0x4593_1894, 0x1237_5973)),
    ("fr", (0x2386_3176, 0x7592_1975)),
    ("cz", (0x2498_7354, 0x2179_3217)),
    ("es", (0x1879_6651, 0x4238_7566)),
    ("zh", (0x1863_2176, 0x1687_5467)),
    ("ru", (0x6348_1486, 0x4238_6347)),
    ("hu", (0x4237_8932, 0x6782_3218)),
    ("jp", (0x5483_4893, 0x5982_5646)),
    // Languages added after release ship unencrypted (key 0).
    ("tr", (0, 0)),
    ("ar", (0, 0)),
    ("br", (0, 0)),
    ("kr", (0, 0)),
    ("esmx", (0, 0)),
    ("ua", (0, 0)),
];

pub const VERSION_UTF16: u32 = 162;
pub const VERSION_UTF8: u32 = 164;

pub const MAX_INDEX_ENTRIES: usize = 1_000_000;
pub const MAX_KEY_ENTRIES: usize = 1_000_000;
pub const MAX_STRING_UNITS: usize = 64 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum W3StringsError {
    #[error("{0}")]
    Format(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub fn language_keys(lang: &str) -> Option<(u32, u32)> {
    LANGUAGES.iter().find(|(k, _)| *k == lang).map(|(_, v)| *v)
}

pub fn hash_key(key: &str) -> u32 {
    let mut h = 0u32;
    for unit in key.to_lowercase().encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(u32::from(unit));
    }
    h
}

pub fn read_bit6(data: &[u8], pos: &mut usize) -> Result<usize, W3StringsError> {
    let mut result = 0usize;
    let mut shift = 0u32;
    let mut i = 1usize;
    loop {
        if *pos >= data.len() {
            return Err(W3StringsError::Format(
                "unexpected end of file in bit6 value".into(),
            ));
        }
        let b = data[*pos];
        *pos += 1;

        let mut s = 6u32;
        let mut mask = 0xFFusize;
        if b > 127 {
            mask = 127;
            s = 7;
        } else if b > 63 && i == 1 {
            mask = 63;
        }
        if shift < 32 {
            result |= (b as usize & mask) << shift;
        }
        shift += s;
        if b < 64 || (i >= 3 && b < 128) {
            break;
        }
        i += 1;
    }
    Ok(result)
}

/// Encode `c` in the exact CDPR bit6 layout used by vanilla `.w3strings` files.
pub fn write_bit6(out: &mut Vec<u8>, c: usize) {
    if c == 0 {
        out.push(128);
        return;
    }
    let mut parts = Vec::new();
    let mut left = c;
    let mut i = 0usize;
    while left > 0 {
        if i == 0 {
            parts.push((left & 63) as u8);
            left >>= 6;
        } else {
            parts.push((left & 255) as u8);
            left >>= 7;
        }
        i += 1;
    }
    let n = parts.len();
    for (idx, &val0) in parts.iter().enumerate() {
        let mut val = val0;
        let last = idx == n - 1;
        let cleft = (n - 1) - idx;
        if !last {
            if cleft >= 1 && idx >= 1 {
                val |= 128;
            } else if val < 64 {
                val |= 64;
            } else {
                val |= 128;
            }
        }
        out.push(val);
    }
}

fn xor_utf16(raw: &[u8], strlen: usize, key_init: u16) -> Vec<u8> {
    let mut out = vec![0u8; raw.len()];
    let mut key = key_init;
    let mult = (strlen + 1) as u32;
    let mut i = 0;
    while i + 1 < raw.len() {
        let ck = (mult.wrapping_mul(key as u32) & 0xFFFF) as u16;
        out[i] = raw[i] ^ (ck as u8);
        out[i + 1] = raw[i + 1] ^ ((ck >> 8) as u8);
        key = key.rotate_left(1);
        i += 2;
    }
    out
}

fn xor_utf8(raw: &[u8], strlen: usize, key_init: u16) -> Vec<u8> {
    let mut out = vec![0u8; raw.len()];
    let mut key = key_init;
    let mult = (strlen + 1) as u32;
    for (dst, &src) in out.iter_mut().zip(raw.iter()) {
        *dst = src ^ (mult.wrapping_mul(key as u32) & 0xFF) as u8;
        key = key.rotate_left(1);
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3Strings {
    pub language: String,
    pub version: u32,
    pub strings: HashMap<u32, String>,
    pub keys: HashMap<u32, u32>,
    pub trailer: Vec<u8>,
}

impl Default for W3Strings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            version: VERSION_UTF16,
            strings: HashMap::new(),
            keys: HashMap::new(),
            trailer: Vec::new(),
        }
    }
}

impl W3Strings {
    pub fn new(language: &str, version: u32) -> Self {
        Self {
            language: language.into(),
            version,
            ..Default::default()
        }
    }

    pub fn load(path: &Path, language: Option<&str>) -> Result<Self, W3StringsError> {
        let data = fs::read(path)?;
        Self::parse(&data, language)
    }

    pub fn parse(data: &[u8], language: Option<&str>) -> Result<Self, W3StringsError> {
        if data.len() < 4 || &data[..4] != b"RTSW" {
            return Err(W3StringsError::Format("not a w3strings file".into()));
        }
        if data.len() < 12 {
            return Err(W3StringsError::Format(format!(
                "file too short ({} bytes)",
                data.len()
            )));
        }

        let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let key1 = u16::from_le_bytes(data[8..10].try_into().unwrap()) as u32;
        let key2 = u16::from_le_bytes(data[data.len() - 2..].try_into().unwrap()) as u32;
        let full_key = (key1 << 16) | key2;

        let lang = if let Some(req) = language {
            let expected = language_keys(req).map(|(k, _)| k);
            let ok = expected == Some(full_key)
                || expected.is_some_and(|exp| key1 == (exp >> 16));
            if ok {
                Some(req)
            } else {
                None
            }
        } else {
            LANGUAGES
                .iter()
                .find(|(_, (k, _))| *k == full_key)
                .map(|(name, _)| *name)
        }
        .ok_or_else(|| W3StringsError::Format(format!("unknown language key {full_key:08x}")))?;

        let (_, magic) = language_keys(lang).unwrap();
        let mut pos = 10usize;
        let footer_limit = data.len() - 2;

        // ---- n1: string index entries (12 bytes each) ----
        let n1 = read_bit6(data, &mut pos)?;
        if n1 > MAX_INDEX_ENTRIES {
            return Err(W3StringsError::Format(format!(
                "suspicious n1 (string entries)={n1}, possible corrupted header"
            )));
        }
        let remaining = footer_limit.saturating_sub(pos);
        if n1.saturating_mul(12) > remaining {
            return Err(W3StringsError::Format(format!(
                "n1={n1} entries need {} bytes but only {remaining} remain, file truncated",
                n1 * 12
            )));
        }
        let mut block1 = Vec::with_capacity(n1);
        for _ in 0..n1 {
            let sid = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap()) ^ magic;
            let off = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().unwrap()) as usize;
            let slen = u32::from_le_bytes(data[pos + 8..pos + 12].try_into().unwrap()) as usize;
            pos += 12;
            block1.push((sid, off, slen));
        }
        if !block1.is_empty()
            && block1.iter().filter(|(sid, _, _)| *sid >= (1 << 25)).count() * 2 > block1.len()
        {
            return Err(W3StringsError::Format(format!(
                "string ids do not decode as {lang}"
            )));
        }

        // ---- n2: key hashes (8 bytes each) ----
        let n2 = read_bit6(data, &mut pos)?;
        if n2 > MAX_KEY_ENTRIES {
            return Err(W3StringsError::Format(format!(
                "suspicious n2 (keys)={n2}, possible corrupted header"
            )));
        }
        let remaining = footer_limit.saturating_sub(pos);
        if n2.saturating_mul(8) > remaining {
            return Err(W3StringsError::Format(format!(
                "n2={n2} keys need {} bytes but only {remaining} remain, file truncated",
                n2 * 8
            )));
        }
        let mut keys = HashMap::with_capacity(n2);
        for _ in 0..n2 {
            let khex = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
            let sid = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().unwrap()) ^ magic;
            pos += 8;
            keys.insert(sid, khex);
        }

        // ---- n3: string buffer ----
        let n3 = read_bit6(data, &mut pos)?;
        let utf8 = version >= VERSION_UTF8;
        let unit = if utf8 { 1 } else { 2 };
        if n3 > MAX_STRING_UNITS {
            return Err(W3StringsError::Format(format!(
                "suspicious n3 (string units)={n3}, possible corrupted header"
            )));
        }
        let start = pos;
        let end = start.saturating_add(n3.saturating_mul(unit));
        if end > footer_limit {
            return Err(W3StringsError::Format(format!(
                "string buffer overruns file (version {version})"
            )));
        }
        let trailer = data[end..footer_limit].to_vec();

        let key_init = ((magic >> 8) & 0xFFFF) as u16;
        let mut strings = HashMap::with_capacity(block1.len());
        for (sid, off, slen) in block1 {
            let p = start.saturating_add(off.saturating_mul(unit));
            let byte_end = p.saturating_add(slen.saturating_mul(unit));
            if byte_end > end {
                return Err(W3StringsError::Format(format!(
                    "string {sid} offset overruns buffer"
                )));
            }
            let raw = &data[p..byte_end];
            let decoded = if utf8 {
                let plain = xor_utf8(raw, slen, key_init);
                String::from_utf8_lossy(&plain).into_owned()
            } else {
                let plain = xor_utf16(raw, slen, key_init);
                let units: Vec<u16> = plain
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                String::from_utf16_lossy(&units)
            };
            strings.insert(sid, decoded);
        }

        Ok(Self {
            language: lang.to_string(),
            version,
            strings,
            keys,
            trailer,
        })
    }

    pub fn build(&self) -> Result<Vec<u8>, W3StringsError> {
        let (key, magic) = language_keys(&self.language).ok_or_else(|| {
            W3StringsError::Format(format!("unknown language {}", self.language))
        })?;
        let key_init = ((magic >> 8) & 0xFFFF) as u16;

        let mut ids: Vec<u32> = self.strings.keys().copied().collect();
        ids.sort_unstable_by_key(|&sid| sid ^ magic);

        let utf8 = self.version >= VERSION_UTF8;
        let unit = if utf8 { 1 } else { 2 };
        let mut buf = Vec::new();
        let mut entries = Vec::with_capacity(ids.len());

        for sid in ids {
            let text = &self.strings[&sid];
            if utf8 {
                let bytes = text.as_bytes();
                let slen = bytes.len();
                entries.push((sid ^ magic, buf.len() as u32, slen as u32));
                buf.extend_from_slice(&xor_utf8(bytes, slen, key_init));
                buf.push(0);
            } else {
                let mut units = Vec::with_capacity(text.len() * 2);
                for u in text.encode_utf16() {
                    units.extend_from_slice(&u.to_le_bytes());
                }
                let slen = units.len() / 2;
                entries.push((sid ^ magic, (buf.len() / 2) as u32, slen as u32));
                buf.extend_from_slice(&xor_utf16(&units, slen, key_init));
                buf.extend_from_slice(&[0, 0]);
            }
        }

        let mut out = Vec::with_capacity(64 + entries.len() * 12 + self.keys.len() * 8 + buf.len());
        out.extend_from_slice(b"RTSW");
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&((key >> 16) as u16).to_le_bytes());

        write_bit6(&mut out, entries.len());
        for (sid_x, off, slen) in entries {
            out.extend_from_slice(&sid_x.to_le_bytes());
            out.extend_from_slice(&off.to_le_bytes());
            out.extend_from_slice(&slen.to_le_bytes());
        }

        let mut key_items: Vec<(u32, u32)> = self.keys.iter().map(|(&sid, &k)| (k, sid)).collect();
        key_items.sort_unstable();
        write_bit6(&mut out, key_items.len());
        for (khex, sid) in key_items {
            out.extend_from_slice(&khex.to_le_bytes());
            out.extend_from_slice(&(sid ^ magic).to_le_bytes());
        }

        write_bit6(&mut out, buf.len() / unit);
        out.extend_from_slice(&buf);
        out.extend_from_slice(&self.trailer);
        out.extend_from_slice(&((key & 0xFFFF) as u16).to_le_bytes());
        Ok(out)
    }

    pub fn save(&self, path: &Path) -> Result<(), W3StringsError> {
        fs::write(path, self.build()?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn bit6_matches_cdpr_golden_vectors() {
        let golden = [
            (96915usize, "53ea0b"),
            (17152, "408c02"),
            (6338745, "79e28506"),
            (97023, "7feb0b"),
            (17143, "778b02"),
            (7089568, "60b6e106"),
            (1169, "5112"),
            (51, "33"),
            (1, "01"),
            (63, "3f"),
            (64, "4001"),
        ];
        for (v, want) in golden {
            let mut out = Vec::new();
            write_bit6(&mut out, v);
            assert_eq!(hex(&out), want, "value={v}");
        }
        let mut zero = Vec::new();
        write_bit6(&mut zero, 0);
        assert_eq!(zero, vec![128]);
    }

    #[test]
    fn bit6_roundtrips_reported_and_wide_ranges() {
        let reported = [
            15732134usize,
            15729041,
            15729168,
            15731337,
            15730749,
            15733010,
            15734734,
        ];
        let mut values = BTreeSet::new();
        values.extend(reported);
        values.extend(1usize..4096);
        values.extend(8192usize..(1 << 15));
        for base in [1usize << 20, 15 << 20, 1 << 27] {
            values.extend((base - 300)..(base + 300));
        }
        values.extend(((15usize << 20)..((15usize << 20) + (1 << 13))).step_by(7));

        for v in values {
            let mut out = Vec::new();
            write_bit6(&mut out, v);
            out.push(0xFF);
            let mut pos = 0;
            let got = read_bit6(&out, &mut pos).unwrap();
            assert_eq!(got, v, "roundtrip failed for {v} ({})", hex(&out));
        }
    }

    #[test]
    fn w3strings_roundtrip_large_and_thai_keyed() {
        let mut w = W3Strings::new("tr", VERSION_UTF8);
        w.strings.insert(1, "a".repeat(15729041 - 1));
        w.keys.insert(1, 0x1234);
        let data = w.build().unwrap();
        let back = W3Strings::parse(&data, Some("tr")).unwrap();
        assert_eq!(back.strings, w.strings);
        assert_eq!(back.keys, w.keys);

        let mut wk = W3Strings::new("tr", VERSION_UTF8);
        wk.strings.insert(1, "สวัสดี".into());
        wk.strings.insert(2, "โลก".into());
        wk.keys.insert(1, 0x1111);
        wk.keys.insert(2, 0x2222);
        let data_k = wk.build().unwrap();
        let back_k = W3Strings::parse(&data_k, Some("tr")).unwrap();
        assert_eq!(back_k.strings, wk.strings);
        assert_eq!(back_k.keys, wk.keys);
    }

    #[test]
    fn w3strings_en_xor_roundtrip() {
        let mut w = W3Strings::new("en", VERSION_UTF16);
        w.strings.insert(42, "Geralt of Rivia".into());
        w.keys.insert(42, hash_key("panel_title"));
        let raw = w.build().unwrap();
        let back = W3Strings::parse(&raw, None).unwrap();
        assert_eq!(back.language, "en");
        assert_eq!(back.strings.get(&42).map(String::as_str), Some("Geralt of Rivia"));
        assert_eq!(back.keys.get(&42).copied(), Some(hash_key("panel_title")));
    }

    #[test]
    fn truncated_inputs_return_error() {
        let mut n1_claim = Vec::new();
        n1_claim.extend_from_slice(b"RTSW");
        n1_claim.extend_from_slice(&164u32.to_le_bytes());
        n1_claim.extend_from_slice(&0x4397u16.to_le_bytes());
        n1_claim.push(5);
        n1_claim.extend_from_slice(&[0u8; 10]);
        n1_claim.extend_from_slice(&0x5139u16.to_le_bytes());

        for raw in [
            b"RTSW".as_slice(),
            &[b'R', b'T', b'S', b'W', 0, 0, 0, 0, 0, 0],
            &n1_claim,
        ] {
            assert!(W3Strings::parse(raw, Some("en")).is_err());
        }
    }

    #[test]
    fn real_game_en_w3strings_parses_and_roundtrips_if_present() {
        let path = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\The Witcher 3\content\content0\en.w3strings");
        if !path.is_file() {
            return;
        }
        let parsed = W3Strings::load(path, Some("en")).unwrap();
        assert!(parsed.strings.len() > 10_000);
        let rebuilt = parsed.build().unwrap();
        let again = W3Strings::parse(&rebuilt, Some("en")).unwrap();
        assert_eq!(again.strings.len(), parsed.strings.len());
        assert_eq!(again.keys.len(), parsed.keys.len());
    }
}
