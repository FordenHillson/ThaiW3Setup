//! Small in-place edits of ActionScript 3 bytecode (`DoABC` tags) preserving byte offsets.

use thiserror::Error;

pub const DO_ABC: u16 = 82;
pub const OP_PUSHBYTE: u8 = 0x24;
pub const OP_SETPROPERTY: u8 = 0x61;
pub const OP_GETLEX: u8 = 0x60;
pub const OP_GETPROPERTY: u8 = 0x66;

#[derive(Debug, Error)]
pub enum AbcError {
    #[error("{0}")]
    Invalid(String),
}

pub fn u30(d: &[u8], mut p: usize) -> Result<(usize, usize), AbcError> {
    let mut v = 0usize;
    let mut shift = 0u32;
    loop {
        let b = *d
            .get(p)
            .ok_or_else(|| AbcError::Invalid("truncated u30".into()))?;
        p += 1;
        v |= ((b & 0x7F) as usize) << shift;
        if (b & 0x80) == 0 {
            return Ok((v, p));
        }
        shift += 7;
    }
}

pub fn string_pool(
    d: &[u8],
    mut p: usize,
) -> Result<(usize, Vec<(usize, usize)>, usize), AbcError> {
    p += 4;
    for _ in 0..2 {
        let (n, next) = u30(d, p)?;
        p = next;
        for _ in 0..n.saturating_sub(1) {
            let (_, next) = u30(d, p)?;
            p = next;
        }
    }
    let (n, next) = u30(d, p)?;
    p = next + 8 * n.saturating_sub(1);
    let start = p;
    let (n, next) = u30(d, p)?;
    p = next;
    let mut spans = Vec::with_capacity(n.saturating_sub(1));
    for _ in 0..n.saturating_sub(1) {
        let (ln, next) = u30(d, p)?;
        p = next;
        spans.push((p, p + ln));
        p += ln;
    }
    Ok((start, spans, p))
}

fn multiname_names(d: &[u8], p: usize) -> Result<Vec<Option<String>>, AbcError> {
    let (_, spans, mut p) = string_pool(d, p)?;
    let mut strings = Vec::with_capacity(spans.len() + 1);
    strings.push(String::new());
    for (a, b) in spans {
        strings.push(String::from_utf8_lossy(&d[a..b]).into_owned());
    }

    let (n, next) = u30(d, p)?;
    p = next;
    for _ in 0..n.saturating_sub(1) {
        let (_, next) = u30(d, p + 1)?;
        p = next;
    }
    let (n, next) = u30(d, p)?;
    p = next;
    for _ in 0..n.saturating_sub(1) {
        let (count, mut next) = u30(d, p)?;
        for _ in 0..count {
            let (_, n2) = u30(d, next)?;
            next = n2;
        }
        p = next;
    }
    let (n, next) = u30(d, p)?;
    p = next;
    let mut names = Vec::with_capacity(n.max(1));
    names.push(None);
    for _ in 0..n.saturating_sub(1) {
        let kind = *d
            .get(p)
            .ok_or_else(|| AbcError::Invalid("truncated multiname".into()))?;
        p += 1;
        match kind {
            0x07 | 0x0D => {
                let (_, next) = u30(d, p)?;
                let (name, next2) = u30(d, next)?;
                p = next2;
                names.push(strings.get(name).cloned());
            }
            0x0F | 0x10 => {
                let (name, next) = u30(d, p)?;
                p = next;
                names.push(strings.get(name).cloned());
            }
            0x11 | 0x12 => names.push(None),
            0x09 | 0x0E => {
                let (name, next) = u30(d, p)?;
                let (_, next2) = u30(d, next)?;
                p = next2;
                names.push(strings.get(name).cloned());
            }
            0x1B | 0x1C => {
                let (_, next) = u30(d, p)?;
                p = next;
                names.push(None);
            }
            0x1D => {
                let (_, next) = u30(d, p)?;
                let (count, mut next2) = u30(d, next)?;
                for _ in 0..count {
                    let (_, n2) = u30(d, next2)?;
                    next2 = n2;
                }
                p = next2;
                names.push(None);
            }
            other => {
                return Err(AbcError::Invalid(format!(
                    "unknown multiname kind {other:#x}"
                )));
            }
        }
    }
    Ok(names)
}

/// Offsets of the `pushbyte` operand in `<object>.prop = <byte constant>` inside one DoABC tag.
pub fn constant_sets(
    body: &[u8],
    abc_start: usize,
    abc_end: usize,
    prop: &str,
) -> Result<Vec<usize>, AbcError> {
    let nul_rel = body[abc_start + 4..]
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| AbcError::Invalid("missing DoABC name terminator".into()))?;
    let p = abc_start + 4 + nul_rel + 1;
    let names = multiname_names(body, p)?;
    let mut found = Vec::new();
    if abc_end < p + 3 {
        return Ok(found);
    }
    for i in p..(abc_end - 3) {
        if body[i] != OP_SETPROPERTY || body[i - 2] != OP_PUSHBYTE {
            continue;
        }
        let Ok((idx, _)) = u30(body, i + 1) else {
            continue;
        };
        if names.get(idx).and_then(|o| o.as_deref()) != Some(prop) {
            continue;
        }
        for back in 3..9 {
            if i >= back && matches!(body[i - back], OP_GETLEX | OP_GETPROPERTY) {
                if let Ok((_, end)) = u30(body, i - back + 1) {
                    if end == i - 2 {
                        found.push(i - 1);
                        break;
                    }
                }
            }
        }
    }
    Ok(found)
}
