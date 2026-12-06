//! Reader/writer for Witcher 3 POTATO70 bundles (v3 read, v5 read/write).

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use thiserror::Error;

pub const MAGIC: &[u8; 8] = b"POTATO70";
pub const HEADER_SIZE: usize = 32;
pub const V3_ENTRY: usize = 320;
pub const V5_ENTRY: usize = 304;

pub const COMP_NONE: u32 = 0;
pub const COMP_ZLIB: u32 = 1;
pub const COMP_LZ4_A: u32 = 4;
pub const COMP_LZ4_B: u32 = 5;

#[derive(Debug, Error)]
pub enum BundleError {
    #[error("{0}")]
    Invalid(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleFile {
    pub path: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedEntry {
    pub path: String,
    pub offset: u64,
    pub size: u32,
    pub zsize: u32,
    pub compression: u32,
}

fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn read_u64_le(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

fn decode_latin1(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    bytes[..end].iter().map(|&b| b as char).collect()
}

fn encode_latin1(s: &str) -> Result<Vec<u8>, BundleError> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        let code = ch as u32;
        if code > 0xFF {
            return Err(BundleError::Invalid(format!(
                "non-latin-1 character in bundle path: {s}"
            )));
        }
        out.push(code as u8);
    }
    Ok(out)
}

pub fn lz4_block_decompress(src: &[u8], expected_size: usize) -> Result<Vec<u8>, BundleError> {
    let mut dst = Vec::with_capacity(expected_size);
    let mut i = 0usize;
    let n = src.len();

    while i < n {
        let token = src[i];
        i += 1;

        let mut lit = (token >> 4) as usize;
        if lit == 15 {
            loop {
                if i >= n {
                    return Err(BundleError::Invalid("corrupt LZ4 stream (lit len)".into()));
                }
                let b = src[i] as usize;
                i += 1;
                lit += b;
                if b != 255 {
                    break;
                }
            }
        }
        if i + lit > n {
            return Err(BundleError::Invalid("corrupt LZ4 stream (lit data)".into()));
        }
        dst.extend_from_slice(&src[i..i + lit]);
        i += lit;

        if i >= n {
            break;
        }
        if i + 2 > n {
            return Err(BundleError::Invalid("corrupt LZ4 stream (offset)".into()));
        }
        let off = u16::from_le_bytes([src[i], src[i + 1]]) as usize;
        i += 2;
        if off == 0 {
            return Err(BundleError::Invalid("corrupt LZ4 stream (zero offset)".into()));
        }

        let mut mlen = (token & 15) as usize;
        if mlen == 15 {
            loop {
                if i >= n {
                    return Err(BundleError::Invalid("corrupt LZ4 stream (match len)".into()));
                }
                let b = src[i] as usize;
                i += 1;
                mlen += b;
                if b != 255 {
                    break;
                }
            }
        }
        mlen += 4;

        let Some(start) = dst.len().checked_sub(off) else {
            return Err(BundleError::Invalid("corrupt LZ4 stream".into()));
        };
        if off >= mlen {
            dst.extend_from_within(start..start + mlen);
        } else {
            for k in 0..mlen {
                let byte = dst[start + k];
                dst.push(byte);
            }
        }
    }

    if dst.len() != expected_size {
        return Err(BundleError::Invalid(format!(
            "LZ4 size mismatch: {} != {expected_size}",
            dst.len()
        )));
    }
    Ok(dst)
}

fn unpack(z: &[u8], size: usize, comp: u32) -> Result<Vec<u8>, BundleError> {
    match comp {
        COMP_NONE => {
            if z.len() < size {
                return Err(BundleError::Invalid(format!(
                    "uncompressed short read {}/{size}",
                    z.len()
                )));
            }
            Ok(z[..size].to_vec())
        }
        COMP_ZLIB => {
            let mut dec = ZlibDecoder::new(z);
            let mut out = Vec::with_capacity(size);
            dec.read_to_end(&mut out)
                .map_err(|e| BundleError::Invalid(format!("zlib decompress failed ({e})")))?;
            Ok(out)
        }
        COMP_LZ4_A | COMP_LZ4_B => lz4_block_decompress(z, size),
        other => Err(BundleError::Invalid(format!(
            "unsupported compression type {other}"
        ))),
    }
}

pub fn read_bundle(path: &Path) -> Result<Vec<BundleFile>, BundleError> {
    let blob = std::fs::read(path)?;
    if blob.len() < HEADER_SIZE || &blob[..8] != MAGIC {
        return Err(BundleError::Invalid(format!(
            "{}: not a POTATO70 bundle",
            path.display()
        )));
    }
    let toc_size = read_u32_le(&blob, 16) as usize;
    let version = read_u16_le(&blob, 20);
    if HEADER_SIZE + toc_size > blob.len() {
        return Err(BundleError::Invalid(format!(
            "{}: truncated TOC",
            path.display()
        )));
    }
    let toc = &blob[HEADER_SIZE..HEADER_SIZE + toc_size];
    let entry_size = if version >= 5 { V5_ENTRY } else { V3_ENTRY };
    let count = toc_size / entry_size;
    let mut files = Vec::with_capacity(count);

    for i in 0..count {
        let e = &toc[i * entry_size..(i + 1) * entry_size];
        let name = decode_latin1(&e[..256]);
        let (off, usz, zsz, comp) = if version >= 5 {
            (
                read_u64_le(e, 272) as usize,
                read_u32_le(e, 280) as usize,
                read_u32_le(e, 284) as usize,
                read_u32_le(e, 292),
            )
        } else {
            (
                read_u32_le(e, 284) as usize,
                read_u32_le(e, 276) as usize,
                read_u32_le(e, 280) as usize,
                read_u32_le(e, 316),
            )
        };
        if off.saturating_add(zsz) > blob.len() {
            return Err(BundleError::Invalid(format!(
                "{}: {name}: truncated payload",
                path.display()
            )));
        }
        let data = unpack(&blob[off..off + zsz], usz, comp)
            .map_err(|exc| BundleError::Invalid(format!("{}: {name}: {exc}", path.display())))?;
        files.push(BundleFile { path: name, data });
    }
    Ok(files)
}

pub fn iter_bundle<F>(path: &Path, mut want: F) -> Result<Vec<BundleFile>, BundleError>
where
    F: FnMut(&str, u32) -> bool,
{
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut head = [0u8; HEADER_SIZE];
    reader.read_exact(&mut head).map_err(|_| {
        BundleError::Invalid(format!("{}: not a POTATO70 bundle", path.display()))
    })?;
    if &head[..8] != MAGIC {
        return Err(BundleError::Invalid(format!(
            "{}: not a POTATO70 bundle",
            path.display()
        )));
    }
    let toc_size = read_u32_le(&head, 16) as usize;
    let version = read_u16_le(&head, 20);
    let mut toc = vec![0u8; toc_size];
    reader.read_exact(&mut toc)?;

    let entry_size = if version >= 5 { V5_ENTRY } else { V3_ENTRY };
    let count = toc_size / entry_size;
    let mut files = Vec::new();
    for i in 0..count {
        let e = &toc[i * entry_size..(i + 1) * entry_size];
        let name = decode_latin1(&e[..256]);
        let (off, usz, zsz, comp) = if version >= 5 {
            (
                read_u64_le(e, 272),
                read_u32_le(e, 280),
                read_u32_le(e, 284),
                read_u32_le(e, 292),
            )
        } else {
            (
                read_u32_le(e, 284) as u64,
                read_u32_le(e, 276),
                read_u32_le(e, 280),
                read_u32_le(e, 316),
            )
        };
        if !want(&name, usz) {
            continue;
        }
        reader.seek(SeekFrom::Start(off))?;
        let mut raw = vec![0u8; zsz as usize];
        reader.read_exact(&mut raw).map_err(|_| {
            BundleError::Invalid(format!(
                "{}: {name}: short read (expected {zsz})",
                path.display()
            ))
        })?;
        let data = unpack(&raw, usz as usize, comp)
            .map_err(|exc| BundleError::Invalid(format!("{}: {name}: {exc}", path.display())))?;
        files.push(BundleFile { path: name, data });
    }
    Ok(files)
}

pub fn write_bundle(
    path: &Path,
    files: &[BundleFile],
) -> Result<(u64, u64, Vec<PackedEntry>), BundleError> {
    let toc_size = V5_ENTRY * files.len();
    let data_offset = (HEADER_SIZE + toc_size) as u64;

    let mut toc = Vec::with_capacity(toc_size);
    let mut body = Vec::new();
    let mut entries = Vec::with_capacity(files.len());

    for bf in files {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
        enc.write_all(&bf.data)?;
        let z = enc.finish()?;

        let (payload, comp): (&[u8], u32) = if z.len() < bf.data.len() {
            (&z, COMP_ZLIB)
        } else {
            (&bf.data, COMP_NONE)
        };

        let off = data_offset + body.len() as u64;
        let name = encode_latin1(&bf.path)?;
        if name.len() >= 256 {
            return Err(BundleError::Invalid(format!("path too long: {}", bf.path)));
        }

        let mut name_buf = [0u8; 256];
        name_buf[..name.len()].copy_from_slice(&name);
        toc.extend_from_slice(&name_buf);
        toc.extend_from_slice(&[0u8; 16]);
        toc.extend_from_slice(&off.to_le_bytes());
        toc.extend_from_slice(&(bf.data.len() as u32).to_le_bytes());
        toc.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        toc.extend_from_slice(&crc32fast::hash(&bf.data).to_le_bytes());
        toc.extend_from_slice(&comp.to_le_bytes());
        toc.extend_from_slice(&[0u8; 8]);

        body.extend_from_slice(payload);
        entries.push(PackedEntry {
            path: bf.path.clone(),
            offset: off,
            size: bf.data.len() as u32,
            zsize: payload.len() as u32,
            compression: comp,
        });
    }

    let total = data_offset + body.len() as u64;
    let mut header = Vec::with_capacity(HEADER_SIZE);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&(total as u32).to_le_bytes());
    header.extend_from_slice(&0u32.to_le_bytes());
    header.extend_from_slice(&(toc_size as u32).to_le_bytes());
    header.extend_from_slice(&5u16.to_le_bytes());
    header.extend_from_slice(&(data_offset as u32).to_le_bytes());
    header.extend_from_slice(&[0u8; 6]);

    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    writer.write_all(&header)?;
    writer.write_all(&toc)?;
    writer.write_all(&body)?;
    writer.flush()?;

    Ok((total, data_offset, entries))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    #[test]
    fn v5_bundle_roundtrip_and_iter_filter() {
        let dir = env::temp_dir().join(format!("thaiw3_bundle_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let bundle_path = dir.join("blob0.bundle");

        let files = vec![
            BundleFile {
                path: "gameplay\\gui_new\\test.redswf".into(),
                data: b"repeated repeated repeated repeated repeated data".to_vec(),
            },
            BundleFile {
                path: "tiny.bin".into(),
                data: vec![1, 2, 3],
            },
        ];

        let (total, data_off, entries) = write_bundle(&bundle_path, &files).unwrap();
        assert_eq!(data_off as usize, HEADER_SIZE + 2 * V5_ENTRY);
        assert_eq!(entries[0].compression, COMP_ZLIB);
        assert_eq!(entries[1].compression, COMP_NONE);
        assert_eq!(total, fs::metadata(&bundle_path).unwrap().len());

        let back = read_bundle(&bundle_path).unwrap();
        assert_eq!(back, files);

        let filtered = iter_bundle(&bundle_path, |name, _| name == "tiny.bin").unwrap();
        assert_eq!(filtered, vec![files[1].clone()]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn lz4_decompress_handles_overlapping_rle_match() {
        // 1 literal 'A' (token = (1<<4)|0 = 0x10), then offset=1, mlen=0+4=4 -> "AAAAA"
        let src = [0x10u8, b'A', 0x01, 0x00];
        let out = lz4_block_decompress(&src, 5).unwrap();
        assert_eq!(out, b"AAAAA");
    }

    #[test]
    fn lz4_decompress_handles_extended_lengths() {
        let mut src = vec![0xF0u8, 0u8]; // 15 + 0 literals, mlen unused
        src.extend_from_slice(b"0123456789abcde");
        let out = lz4_block_decompress(&src, 15).unwrap();
        assert_eq!(out, b"0123456789abcde");
    }
}
