use crate::{Counts, Stats};
use std::{
    fmt::Write,
    time::{SystemTime, UNIX_EPOCH},
};

pub const METHOD: &str = "physical-v3: whitespace first, code beats comments; .gitignore; .gitattributes ignored, generated and vendored included, every line of every language counts; ambiguous extensions and languages outside the built-in table detected by whichlang-rs with GitHub Linguist data; no symlinks or submodules; data/config (JSON, YAML, TOML, XML, INI, CSV) in data_total, programming languages in code_total, total is their sum";

fn quoted(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\0'..='\x1f' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
}

fn counts(out: &mut String, n: Counts) {
    write!(
        out,
        r#"{{"code":{},"comments":{},"blank":{},"files":{}}}"#,
        n.code, n.comments, n.blank, n.files
    )
    .unwrap();
}

/// A snapshot timestamp is UTC in Unix seconds, not the commit's author date.
pub fn snapshot(project: &str, commit: Option<&str>, stats: &Stats) -> String {
    let mut out = String::with_capacity(320 + stats.languages.len() * 70);
    out.push_str(r#"{"project":"#);
    quoted(&mut out, project);
    out.push_str(",\"commit\":");
    if let Some(s) = commit {
        quoted(&mut out, s);
    } else {
        out.push_str("null");
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    write!(out, r#", "date":{now},"method":"#).unwrap();
    quoted(&mut out, METHOD);
    out.push_str(",\"total\":");
    counts(&mut out, stats.total);
    out.push_str(",\"code_total\":");
    counts(&mut out, stats.code_total);
    out.push_str(",\"data_total\":");
    counts(&mut out, stats.data_total);
    out.push_str(",\"languages\":{");
    for (i, (name, n)) in stats.languages.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        quoted(&mut out, name);
        out.push(':');
        counts(&mut out, *n);
    }
    out.push_str("}}");
    out
}

#[test]
fn escapes_project_names() {
    let json = snapshot("\"x\\\n\t", None, &Stats::default());
    assert!(json.starts_with(r#"{"project":"\"x\\\u000a\u0009","commit":null,"#));
    assert!(json.contains(r#""code_total":{"code":0"#));
    assert!(json.contains(r#""data_total":{"code":0"#));
}
