//! Read a PE executable's `VS_FIXEDFILEINFO` version numbers (`a.b.c.d`) without Windows APIs.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const RT_VERSION: u32 = 16;
const FIXEDFILEINFO_SIGNATURE: u32 = 0xFEEF_04BD;
const DIRECTORY_ENTRY_RESOURCE: usize = 2;
const HEADER_BYTES: usize = 8192;
const SUBDIRECTORY: u32 = 0x8000_0000;

fn u16_le(data: &[u8], off: usize) -> Option<u16> {
    data.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

fn u32_le(data: &[u8], off: usize) -> Option<u32> {
    data.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

struct Rsrc<'a> {
    data: &'a [u8],
    base_rva: u32,
}

impl<'a> Rsrc<'a> {
    fn first_entry(&self, offset: usize) -> Option<u32> {
        if offset + 24 > self.data.len() {
            return None;
        }
        let named = u16_le(self.data, offset + 12)? as usize;
        let unnamed = u16_le(self.data, offset + 14)? as usize;
        if named + unnamed == 0 {
            return None;
        }
        u32_le(self.data, offset + 16 + 4)
    }

    fn find_entry(&self, offset: usize, wanted_id: u32) -> Option<u32> {
        if offset + 16 > self.data.len() {
            return None;
        }
        let named = u16_le(self.data, offset + 12)? as usize;
        let unnamed = u16_le(self.data, offset + 14)? as usize;
        let start = offset + 16 + named * 8;
        for i in 0..unnamed {
            let pos = start + i * 8;
            if pos + 8 > self.data.len() {
                return None;
            }
            let entry_id = u32_le(self.data, pos)?;
            let value = u32_le(self.data, pos + 4)?;
            if entry_id == wanted_id {
                return Some(value);
            }
        }
        None
    }
}

fn sections(data: &[u8]) -> Option<(Vec<(u32, u32, u32)>, u32)> {
    if data.len() < 0x40 || &data[..2] != b"MZ" {
        return None;
    }
    let pe = u32_le(data, 0x3C)? as usize;
    if pe + 24 > data.len() || data.get(pe..pe + 4) != Some(b"PE\0\0".as_slice()) {
        return None;
    }
    let n_sections = u16_le(data, pe + 6)? as usize;
    let opt_size = u16_le(data, pe + 20)? as usize;
    let opt = pe + 24;
    let magic = u16_le(data, opt)?;
    let (dirs, n_dirs_at) = match magic {
        0x20B => (opt + 112, opt + 108),
        0x10B => (opt + 96, opt + 92),
        _ => return None,
    };
    let n_dirs = u32_le(data, n_dirs_at)? as usize;
    if n_dirs <= DIRECTORY_ENTRY_RESOURCE {
        return None;
    }
    let rsrc_rva = u32_le(data, dirs + DIRECTORY_ENTRY_RESOURCE * 8)?;
    let table = opt + opt_size;
    let mut out = Vec::with_capacity(n_sections);
    for i in 0..n_sections {
        let pos = table + i * 40;
        if pos + 40 > data.len() {
            break;
        }
        let va = u32_le(data, pos + 12)?;
        let raw_size = u32_le(data, pos + 16)?;
        let raw_off = u32_le(data, pos + 20)?;
        out.push((va, raw_size, raw_off));
    }
    Some((out, rsrc_rva))
}

fn version_resource<'a>(rsrc: &'a Rsrc<'a>) -> Option<&'a [u8]> {
    let type_dir = rsrc.find_entry(0, RT_VERSION)?;
    if (type_dir & SUBDIRECTORY) == 0 {
        return None;
    }
    let name_dir = rsrc.first_entry((type_dir & !SUBDIRECTORY) as usize)?;
    if (name_dir & SUBDIRECTORY) == 0 {
        return None;
    }
    let leaf = rsrc.first_entry((name_dir & !SUBDIRECTORY) as usize)?;
    if (leaf & SUBDIRECTORY) != 0 {
        return None;
    }
    let leaf = leaf as usize;
    let data_rva = u32_le(rsrc.data, leaf)?;
    let data_size = u32_le(rsrc.data, leaf + 4)? as usize;
    let start = data_rva.checked_sub(rsrc.base_rva)? as usize;
    rsrc.data.get(start..start + data_size)
}

/// File version of a PE as `"a.b.c.d"`, or empty string when missing/unreadable.
pub fn file_version(path: &Path) -> String {
    let Ok(mut f) = File::open(path) else {
        return String::new();
    };
    let mut header = vec![0u8; HEADER_BYTES];
    let Ok(n) = f.read(&mut header) else {
        return String::new();
    };
    header.truncate(n);

    let Some((secs, rsrc_rva)) = sections(&header) else {
        return String::new();
    };
    if rsrc_rva == 0 {
        return String::new();
    }
    let Some(&(va, size, off)) = secs
        .iter()
        .find(|&&(va, sz, _)| rsrc_rva >= va && rsrc_rva < va.saturating_add(sz))
    else {
        return String::new();
    };
    let Ok(end) = f.seek(SeekFrom::End(0)) else {
        return String::new();
    };
    if u64::from(off) >= end {
        return String::new();
    }
    if f.seek(SeekFrom::Start(u64::from(off))).is_err() {
        return String::new();
    }
    let to_read = (u64::from(size)).min(end - u64::from(off)) as usize;
    let mut rsrc_buf = vec![0u8; to_read];
    if f.read_exact(&mut rsrc_buf).is_err() {
        return String::new();
    }

    let rsrc = Rsrc {
        data: &rsrc_buf,
        base_rva: va,
    };
    let Some(res) = version_resource(&rsrc) else {
        return String::new();
    };
    let sig = FIXEDFILEINFO_SIGNATURE.to_le_bytes();
    let Some(at) = res.windows(4).position(|w| w == sig) else {
        return String::new();
    };
    let Some(ms) = u32_le(res, at + 8) else {
        return String::new();
    };
    let Some(ls) = u32_le(res, at + 12) else {
        return String::new();
    };
    format!(
        "{}.{}.{}.{}",
        ms >> 16,
        ms & 0xFFFF,
        ls >> 16,
        ls & 0xFFFF
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const RSRC_VA: u32 = 0x4000;
    const RSRC_RAW: u32 = 0x400;
    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn version_resource_bytes(ms: u32, ls: u32) -> Vec<u8> {
        let mut key = Vec::new();
        for u in "VS_VERSION_INFO\0".encode_utf16() {
            key.extend_from_slice(&u.to_le_bytes());
        }
        let mut fixed = Vec::new();
        for w in [
            0xFEEF04BDu32,
            0x10000,
            ms,
            ls,
            ms,
            ls,
            0x3F,
            0,
            0x40004,
            1,
            0,
            0,
            0,
        ] {
            fixed.extend_from_slice(&w.to_le_bytes());
        }
        let mut head = Vec::new();
        head.extend_from_slice(&0u16.to_le_bytes());
        head.extend_from_slice(&(fixed.len() as u16).to_le_bytes());
        head.extend_from_slice(&0u16.to_le_bytes());
        head.extend_from_slice(&key);
        while head.len() % 4 != 0 {
            head.push(0);
        }
        let mut body = head;
        body.extend_from_slice(&fixed);
        let len = (body.len() as u16).to_le_bytes();
        body[0] = len[0];
        body[1] = len[1];
        body
    }

    fn directory(entries: &[(u32, u32)]) -> Vec<u8> {
        let mut out = vec![0u8; 12];
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        for &(id, val) in entries {
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&val.to_le_bytes());
        }
        out
    }

    fn rsrc_section(payload: &[u8], res_type: u32) -> Vec<u8> {
        let one = directory(&[(0, 0)]).len() as u32;
        let (name_off, lang_off, leaf_off) = (one, one * 2, one * 3);
        let data_off = leaf_off + 16;
        let mut blob = Vec::new();
        blob.extend_from_slice(&directory(&[(res_type, name_off | SUBDIRECTORY)]));
        blob.extend_from_slice(&directory(&[(1, lang_off | SUBDIRECTORY)]));
        blob.extend_from_slice(&directory(&[(0x409, leaf_off)]));
        blob.extend_from_slice(&(RSRC_VA + data_off).to_le_bytes());
        blob.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(payload);
        blob
    }

    fn make_pe(sections: &[(&[u8], u32, Vec<u8>)], rsrc_rva: u32, plus: bool) -> Vec<u8> {
        let mut opt = Vec::new();
        opt.extend_from_slice(&(if plus { 0x20Bu16 } else { 0x10Bu16 }).to_le_bytes());
        opt.resize(if plus { 108 } else { 92 }, 0);
        opt.extend_from_slice(&16u32.to_le_bytes());
        opt.extend_from_slice(&0u64.to_le_bytes());
        opt.extend_from_slice(&0u64.to_le_bytes());
        opt.extend_from_slice(&rsrc_rva.to_le_bytes());
        opt.extend_from_slice(&0u32.to_le_bytes());
        opt.resize(opt.len() + 13 * 8, 0);

        let mut coff = Vec::new();
        coff.extend_from_slice(&0x8664u16.to_le_bytes());
        coff.extend_from_slice(&(sections.len() as u16).to_le_bytes());
        coff.extend_from_slice(&0u32.to_le_bytes());
        coff.extend_from_slice(&0u32.to_le_bytes());
        coff.extend_from_slice(&0u32.to_le_bytes());
        coff.extend_from_slice(&(opt.len() as u16).to_le_bytes());
        coff.extend_from_slice(&0x22u16.to_le_bytes());

        let mut table = Vec::new();
        for (name, va, data) in sections {
            let mut n8 = [0u8; 8];
            let copy_len = name.len().min(8);
            n8[..copy_len].copy_from_slice(&name[..copy_len]);
            table.extend_from_slice(&n8);
            table.extend_from_slice(&(data.len() as u32).to_le_bytes());
            table.extend_from_slice(&va.to_le_bytes());
            table.extend_from_slice(&(data.len() as u32).to_le_bytes());
            table.extend_from_slice(&RSRC_RAW.to_le_bytes());
            table.extend_from_slice(&[0u8; 16]);
        }

        let mut out = Vec::new();
        out.extend_from_slice(b"MZ");
        out.resize(0x3C, 0);
        out.extend_from_slice(&0x40u32.to_le_bytes());
        out.extend_from_slice(b"PE\0\0");
        out.extend_from_slice(&coff);
        out.extend_from_slice(&opt);
        out.extend_from_slice(&table);
        out.resize(RSRC_RAW as usize, 0);
        for (_, _, data) in sections {
            out.extend_from_slice(data);
        }
        out
    }

    fn write_tmp(data: &[u8]) -> std::path::PathBuf {
        let idx = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!("thaiw3_pe_{}_{idx}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("witcher3.exe");
        fs::write(&p, data).unwrap();
        p
    }

    #[test]
    fn pe_version_cases_match_python_suite() {
        let blob = rsrc_section(&version_resource_bytes((5 << 16) | 0, (15 << 16) | 61352), RT_VERSION);
        let p1 = write_tmp(&make_pe(&[(b".rsrc", RSRC_VA, blob)], RSRC_VA, true));
        assert_eq!(file_version(&p1), "5.0.15.61352");

        let blob2 = rsrc_section(&version_resource_bytes((4 << 16) | 4, 0), RT_VERSION);
        let p2 = write_tmp(&make_pe(&[(b".rsrc", RSRC_VA, blob2)], RSRC_VA, false));
        assert_eq!(file_version(&p2), "4.4.0.0");

        let blob3 = rsrc_section(&version_resource_bytes(1 << 16, 0), 3); // RT_ICON
        let p3 = write_tmp(&make_pe(&[(b".rsrc", RSRC_VA, blob3.clone())], RSRC_VA, true));
        assert_eq!(file_version(&p3), "");

        let p4 = write_tmp(&make_pe(&[(b".text", RSRC_VA, vec![0u8; 64])], 0, true));
        assert_eq!(file_version(&p4), "");

        let p5 = write_tmp(b"#!/bin/sh\necho hello\n");
        assert_eq!(file_version(&p5), "");

        let full = make_pe(&[(b".rsrc", RSRC_VA, blob3)], RSRC_VA, true);
        let p6 = write_tmp(&full[..200]);
        assert_eq!(file_version(&p6), "");

        assert_eq!(file_version(Path::new("/nonexistent/witcher3.exe")), "");

        for p in [p1, p2, p3, p4, p5, p6] {
            if let Some(d) = p.parent() {
                let _ = fs::remove_dir_all(d);
            }
        }
    }
}
