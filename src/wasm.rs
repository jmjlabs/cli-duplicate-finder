use std::collections::HashMap;

use sha2::{Digest, Sha256};
use wasm_bindgen::prelude::*;

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Runs two-phase duplicate detection (group by size, then SHA-256) on newline-separated `name:content` entries.
#[wasm_bindgen]
pub fn find_virtual_duplicates(entries_text: &str, min_size: usize) -> String {
    let mut by_size: HashMap<usize, Vec<(String, String)>> = HashMap::new();
    let mut total_files = 0usize;

    for raw in entries_text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let Some((name, content)) = line.split_once(':') else {
            continue;
        };
        total_files += 1;
        let len = content.len();
        if len >= min_size {
            by_size
                .entry(len)
                .or_default()
                .push((name.trim().to_string(), content.to_string()));
        }
    }

    let mut groups: Vec<(usize, String, Vec<String>)> = Vec::new();
    let mut hashed_count = 0usize;
    for (size, files) in by_size {
        if files.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<String, Vec<String>> = HashMap::new();
        for (name, content) in files {
            hashed_count += 1;
            let mut hasher = Sha256::new();
            hasher.update(content.as_bytes());
            let digest: String = hasher
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            by_hash.entry(digest).or_default().push(name);
        }
        for (hash, mut names) in by_hash {
            if names.len() > 1 {
                names.sort();
                groups.push((size, hash, names));
            }
        }
    }

    groups.sort_by(|a, b| {
        let wa = a.0 * (a.2.len() - 1);
        let wb = b.0 * (b.2.len() - 1);
        wb.cmp(&wa).then_with(|| a.1.cmp(&b.1))
    });

    let wasted: usize = groups.iter().map(|(s, _, n)| s * (n.len() - 1)).sum();
    let mut report = String::new();
    if groups.is_empty() {
        report.push_str("No duplicate files found.");
    } else {
        for (idx, (size, hash, names)) in groups.iter().enumerate() {
            if idx > 0 {
                report.push('\n');
            }
            report.push_str(&format!(
                "[group {}] {} bytes | sha256:{}..\n",
                idx + 1,
                size,
                &hash[..16]
            ));
            for name in names {
                report.push_str(&format!("  = {name}\n"));
            }
        }
    }

    format!(
        "{{\"files\":{},\"hashed\":{},\"groups\":{},\"wasted\":{},\"report\":\"{}\"}}",
        total_files,
        hashed_count,
        groups.len(),
        wasted,
        escape_json(&report)
    )
}
