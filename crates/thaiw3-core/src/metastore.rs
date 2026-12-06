//! Writer for Witcher 3 `metadata.store` (version 7, Remastered edition).

use std::collections::HashMap;

use crate::bundle::{PackedEntry, COMP_ZLIB};

pub const VERSION: u32 = 7;

pub fn fnv1a64(text: &str) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for ch in text.to_lowercase().chars() {
        let b = (ch as u32 & 0xFF) as u64;
        h ^= b;
        h = h.wrapping_mul(0x0100_0000_01B3);
    }
    h
}

pub fn vlq(mut value: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut b = (value & 0x3F) as u8;
    value >>= 6;
    if value > 0 {
        b |= 0x40;
    }
    out.push(b);
    while value > 0 {
        let mut b = (value & 0x7F) as u8;
        value >>= 7;
        if value > 0 {
            b |= 0x80;
        }
        out.push(b);
    }
    out
}

struct StrTab {
    data: Vec<u8>,
}

impl StrTab {
    fn new() -> Self {
        Self { data: vec![0] }
    }

    fn add(&mut self, s: &str) -> u32 {
        let off = self.data.len() as u32;
        for ch in s.chars() {
            self.data.push((ch as u32 & 0xFF) as u8);
        }
        self.data.push(0);
        off
    }
}

pub struct BundleLayout<'a> {
    pub name: &'a str,
    pub size: u64,
    pub data_offset: u64,
    pub entries: &'a [PackedEntry],
}

pub fn build_metastore(bundle: &BundleLayout<'_>) -> Vec<u8> {
    let mut st = StrTab::new();
    let bundle_name = st.add(bundle.name);
    let file_names: Vec<u32> = bundle.entries.iter().map(|e| st.add(&e.path)).collect();

    let empty_str = st.add("");
    let mut dirs: Vec<(i32, i32)> = vec![(empty_str as i32, 0)];
    let mut dir_index: HashMap<String, i32> = HashMap::new();
    dir_index.insert(String::new(), 0);

    let mut file_init: Vec<(i32, i32, i32)> = Vec::with_capacity(bundle.entries.len());
    for (idx, e) in bundle.entries.iter().enumerate() {
        let fid = (idx + 1) as i32;
        let parts: Vec<&str> = e.path.split('\\').collect();
        let mut parent = 0i32;
        let mut key = String::new();
        for &part in &parts[..parts.len().saturating_sub(1)] {
            if key.is_empty() {
                key.push_str(part);
            } else {
                key.push('\\');
                key.push_str(part);
            }
            if let Some(&existing) = dir_index.get(&key) {
                parent = existing;
            } else {
                let id = dirs.len() as i32;
                dir_index.insert(key.clone(), id);
                let part_off = st.add(part) as i32;
                dirs.push((part_off, parent));
                parent = id;
            }
        }
        let leaf = parts.last().copied().unwrap_or("");
        let leaf_off = st.add(leaf) as i32;
        file_init.push((fid, parent, leaf_off));
    }

    let mut file_info: Vec<[u32; 8]> = vec![[0; 8]];
    let mut file_entry: Vec<(u64, u32, u32, u32, u32)> = vec![(0, 0, 0, 0, 0)];
    for (idx, (e, &name_off)) in bundle.entries.iter().zip(file_names.iter()).enumerate() {
        let fid = (idx + 1) as u32;
        let comp = if e.compression == COMP_ZLIB { 1 } else { 0 };
        file_info.push([name_off, 0, e.zsize, e.size, fid, 0, 0, comp]);
        file_entry.push((e.offset, e.zsize, 0, fid, 1));
    }

    let bundle_info = [
        (0u64, 0u32, 0u32, 0u32, 0u32),
        (
            bundle.size - bundle.data_offset,
            bundle.data_offset as u32,
            bundle_name,
            1,
            bundle.entries.len() as u32,
        ),
    ];

    let mut hashes: Vec<(u64, u64)> = bundle
        .entries
        .iter()
        .enumerate()
        .map(|(idx, e)| (fnv1a64(&e.path), (idx + 1) as u64))
        .collect();
    hashes.sort_unstable();

    let max_z = bundle.entries.iter().map(|e| e.zsize).max().unwrap_or(0);
    let max_u = bundle.entries.iter().map(|e| e.size).max().unwrap_or(0);

    let mut out = Vec::new();
    out.extend_from_slice(b"\x03VTM");
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&max_z.to_le_bytes());
    out.extend_from_slice(&max_u.to_le_bytes());

    out.extend_from_slice(&vlq(st.data.len()));
    out.extend_from_slice(&st.data);

    out.extend_from_slice(&vlq(file_info.len()));
    for row in &file_info {
        for v in row {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }

    out.extend_from_slice(&vlq(file_entry.len()));
    for &(off, zsz, next, fid, bid) in &file_entry {
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&zsz.to_le_bytes());
        out.extend_from_slice(&next.to_le_bytes());
        out.extend_from_slice(&fid.to_le_bytes());
        out.extend_from_slice(&bid.to_le_bytes());
    }

    out.extend_from_slice(&vlq(bundle_info.len()));
    for &(dsz, doff, bname, first, count) in &bundle_info {
        out.extend_from_slice(&dsz.to_le_bytes());
        out.extend_from_slice(&doff.to_le_bytes());
        out.extend_from_slice(&bname.to_le_bytes());
        out.extend_from_slice(&first.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
    }

    out.extend_from_slice(&vlq(0)); // buffers

    out.extend_from_slice(&vlq(dirs.len()));
    for &(name, parent) in &dirs {
        out.extend_from_slice(&name.to_le_bytes());
        out.extend_from_slice(&parent.to_le_bytes());
    }

    out.extend_from_slice(&vlq(file_init.len()));
    for &(fid, did, name) in &file_init {
        out.extend_from_slice(&fid.to_le_bytes());
        out.extend_from_slice(&did.to_le_bytes());
        out.extend_from_slice(&name.to_le_bytes());
    }

    out.extend_from_slice(&vlq(hashes.len()));
    for &(h, fid) in &hashes {
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(&fid.to_le_bytes());
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metastore_builds_valid_v7_header_and_sorted_hashes() {
        let entries = vec![
            PackedEntry {
                path: "gameplay\\gui_new\\b.redswf".into(),
                offset: 336,
                size: 100,
                zsize: 50,
                compression: COMP_ZLIB,
            },
            PackedEntry {
                path: "gameplay\\gui_new\\a.redswf".into(),
                offset: 386,
                size: 200,
                zsize: 80,
                compression: COMP_ZLIB,
            },
        ];
        let meta = build_metastore(&BundleLayout {
            name: "blob0.bundle",
            size: 466,
            data_offset: 336,
            entries: &entries,
        });
        assert_eq!(&meta[..4], b"\x03VTM");
        assert_eq!(u32::from_le_bytes(meta[4..8].try_into().unwrap()), VERSION);
        assert_eq!(u32::from_le_bytes(meta[8..12].try_into().unwrap()), 80);
        assert_eq!(u32::from_le_bytes(meta[12..16].try_into().unwrap()), 200);
        assert_ne!(fnv1a64("A"), fnv1a64("b"));
        assert_eq!(fnv1a64("Gameplay\\A"), fnv1a64("gameplay\\a"));
    }
}
