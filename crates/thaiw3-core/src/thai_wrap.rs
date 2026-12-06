//! Thai word segmentation (Trie + DP) inserting U+200A hair spaces for Scaleform wrapping.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::OnceLock;

use flate2::read::GzDecoder;
use rayon::prelude::*;
use regex::Regex;
use thiserror::Error;

use crate::paths::assets_dir;

pub const BREAK: char = '\u{200a}';
pub const NBSP: char = '\u{00a0}';
pub const WORDS_FILE: &str = "thai_words.txt.gz";
pub const SHORT_WORD: usize = 2;

#[derive(Debug, Error)]
pub enum WrapError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

fn is_no_break_before(c: char) -> bool {
    matches!(
        c,
        '\u{0e2f}'
            | '\u{0e30}'
            | '\u{0e31}'
            | '\u{0e32}'
            | '\u{0e33}'
            | '\u{0e34}'
            | '\u{0e35}'
            | '\u{0e36}'
            | '\u{0e37}'
            | '\u{0e38}'
            | '\u{0e39}'
            | '\u{0e3a}'
            | '\u{0e45}'
            | '\u{0e46}'
            | '\u{0e47}'
            | '\u{0e48}'
            | '\u{0e49}'
            | '\u{0e4a}'
            | '\u{0e4b}'
            | '\u{0e4c}'
            | '\u{0e4d}'
            | '\u{0e4e}'
    )
}

fn is_no_break_after(c: char) -> bool {
    matches!(c, '\u{0e40}' | '\u{0e41}' | '\u{0e42}' | '\u{0e43}' | '\u{0e44}')
}

pub fn thai_run_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[\u{0e01}-\u{0e4e}]+").unwrap())
}

fn yamok_space_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[ \u{200a}]+\u{0e46}").unwrap())
}

pub fn load_words() -> Result<HashSet<String>, WrapError> {
    let f = File::open(assets_dir().join(WORDS_FILE))?;
    let gz = GzDecoder::new(f);
    let reader = BufReader::new(gz);
    let mut words = HashSet::new();
    for line in reader.lines() {
        let w = line?;
        let trimmed = w.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('#') {
            words.insert(trimmed.to_string());
        }
    }
    Ok(words)
}

#[derive(Default)]
struct TrieNode {
    children: HashMap<char, usize>,
    end: bool,
}

pub struct ThaiWrapper {
    nodes: Vec<TrieNode>,
}

impl ThaiWrapper {
    pub fn new<I, S>(words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut wrapper = Self {
            nodes: vec![TrieNode::default()],
        };
        wrapper.add_words(words);
        wrapper
    }

    pub fn add_words<I, S>(&mut self, words: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for w in words {
            let mut idx = 0usize;
            for c in w.as_ref().chars() {
                if let Some(&next) = self.nodes[idx].children.get(&c) {
                    idx = next;
                } else {
                    let next = self.nodes.len();
                    self.nodes.push(TrieNode::default());
                    self.nodes[idx].children.insert(c, next);
                    idx = next;
                }
            }
            self.nodes[idx].end = true;
        }
    }

    pub fn split_run(&self, run: &str) -> Vec<String> {
        let chars: Vec<char> = run.chars().collect();
        let n = chars.len();
        if n == 0 {
            return Vec::new();
        }
        let mut ok = vec![false; n + 1];
        for i in 0..=n {
            ok[i] = i == 0
                || i == n
                || (!is_no_break_before(chars[i]) && !is_no_break_after(chars[i - 1]));
        }

        let inf = (n + 1, n + 1);
        let mut best = vec![inf; n + 1];
        let mut prev = vec![(0usize, false); n + 1];
        best[0] = (0, 0);

        for i in 0..n {
            if best[i] == inf || !ok[i] {
                continue;
            }
            let (unknown, count) = best[i];
            let mut node = 0usize;
            let mut j = i;
            while j < n {
                let Some(&next) = self.nodes[node].children.get(&chars[j]) else {
                    break;
                };
                node = next;
                j += 1;
                if self.nodes[node].end && ok[j] {
                    let cand = (unknown, count + 1);
                    if cand < best[j] {
                        best[j] = cand;
                        prev[j] = (i, true);
                    }
                }
            }

            let mut j2 = i + 1;
            while !ok[j2] {
                j2 += 1;
            }
            let cand = (unknown + j2 - i, count + 1);
            if cand < best[j2] {
                best[j2] = cand;
                prev[j2] = (i, false);
            }
        }

        let mut parts: Vec<(String, bool)> = Vec::new();
        let mut j = n;
        while j > 0 {
            let (i, word) = prev[j];
            let seg: String = chars[i..j].iter().collect();
            parts.push((seg, word));
            j = i;
        }
        parts.reverse();

        // Unknown text stays together with tiny words stuck to it (ท|ริ|สส์ -> ทริสส์).
        let mut merged: Vec<(String, bool)> = Vec::new();
        for (k, (text, word)) in parts.iter().enumerate() {
            let near_unknown = (k > 0 && !parts[k - 1].1)
                || (k + 1 < parts.len() && !parts[k + 1].1);
            let unknown = !*word || (text.chars().count() <= SHORT_WORD && near_unknown);
            if let Some(last) = merged.last_mut() {
                if unknown && !last.1 {
                    last.0.push_str(text);
                    continue;
                }
            }
            merged.push((text.clone(), !unknown));
        }

        merged.into_iter().map(|(s, _)| s).collect()
    }

    pub fn wrap(&self, text: &str) -> String {
        let re = thai_run_re();
        if !re.is_match(text) {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len() + text.len() / 8);
        let mut last = 0usize;
        for m in re.find_iter(text) {
            out.push_str(&text[last..m.start()]);
            let segs = self.split_run(m.as_str());
            for (idx, s) in segs.iter().enumerate() {
                if idx > 0 {
                    out.push(BREAK);
                }
                out.push_str(s);
            }
            last = m.end();
        }
        out.push_str(&text[last..]);

        yamok_space_re()
            .replace_all(&out, "\u{00a0}\u{0e46}")
            .into_owned()
    }

    pub fn wrap_batch(&self, items: &[&str]) -> Vec<String> {
        items.par_iter().map(|s| self.wrap(s)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thai_wrap_breaks_words_and_keeps_yamok_attached() {
        let words = load_words().unwrap();
        let w = ThaiWrapper::new(words);
        let out = w.wrap("สวัสดีโลกต่าง ๆ");
        assert!(out.contains(BREAK));
        assert!(out.contains("ต่าง\u{00a0}ๆ"));

        // Non-Thai strings pass through untouched
        assert_eq!(w.wrap("Hello world!"), "Hello world!");

        // Short word merged with adjacent unknown run
        let w2 = ThaiWrapper::new(["ใน", "ที่", "สุด"]);
        let joined = w2.wrap("ทริสส์");
        assert!(!joined.contains(BREAK));
    }
}
