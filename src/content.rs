use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path};

pub const KINDS: [(&str, &str); 4] = [
    ("articles", "Articles"),
    ("projects", "Projects"),
    ("research", "Research"),
    ("lab", "Lab"),
];
pub const MODULES: [&str; 4] = ["fourier", "entropy", "wireframe", "compression"];

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Meta {
    pub title: String,
    pub summary: String,
    pub description: String,
    pub label: String,
    pub status: String,
    pub topics: Vec<String>,
    pub tags: Vec<String>,
    pub authors: Vec<String>,
    pub date: String,
    pub updated: String,
    pub featured: bool,
    pub related: Vec<String>,
    pub source: String,
    pub url: String,
    pub pdf: String,
    pub doi: String,
    pub venue: String,
    pub journal: String,
    pub volume: String,
    pub issue: String,
    pub first_page: String,
    pub last_page: String,
    pub module: String,
    pub series: String,
    pub order: u32,
    pub difficulty: String,
    pub cover: String,
    pub references: Vec<String>,
    pub attachments: Vec<String>,
    pub revisions: Vec<String>,
    pub repo: String,
    pub dataset: String,
    pub disclosure: String,
    pub acknowledgements: String,
    pub license: String,
    pub canonical: String,
    pub role: String,
    pub collaborators: Vec<String>,
    pub technologies: Vec<String>,
    pub recognition: Vec<String>,
    pub media: Vec<String>,
    pub category: String,
}

#[derive(Debug)]
pub struct Record {
    pub kind: String,
    pub id: String,
    pub meta: Meta,
    pub body: String,
}
impl Record {
    pub fn key(&self) -> String {
        format!("{}/{}", self.kind, self.id)
    }
    pub fn path(&self) -> String {
        format!("/{}/", self.key())
    }
    pub fn public(&self) -> bool {
        self.meta.status != "draft"
    }
}
pub fn slug(value: &str) -> String {
    value
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}
pub fn valid_date(value: &str) -> bool {
    let parts: Vec<_> = value.split('-').collect();
    if parts.len() != 3
        || parts[0].len() != 4
        || parts[1].len() != 2
        || parts[2].len() != 2
        || !parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let y: u16 = parts[0].parse().unwrap_or(0);
    let m: usize = parts[1].parse().unwrap_or(0);
    let d: u8 = parts[2].parse().unwrap_or(0);
    let feb = if y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400)) {
        29
    } else {
        28
    };
    y > 0
        && (1..=12).contains(&m)
        && (1..=[31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1]).contains(&d)
}
pub fn safe_url(value: &str) -> bool {
    !value
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
        && (value.starts_with("https://")
            || (value.starts_with('/') && !value.starts_with("//"))
            || value.starts_with('#'))
}
pub fn parse(kind: &str, id: &str, text: &str) -> Result<Record, String> {
    let text = text.replace("\r\n", "\n");
    let (front, body) = text
        .strip_prefix("+++\n")
        .and_then(|s| s.split_once("\n+++\n"))
        .ok_or("Expected TOML frontmatter")?;
    let meta: Meta = toml::from_str(front).map_err(|e| e.to_string())?;
    let record = Record {
        kind: kind.into(),
        id: id.into(),
        meta,
        body: body.trim().into(),
    };
    let m = &record.meta;
    if id.is_empty() || slug(id) != id || m.title.trim().is_empty() || m.summary.trim().is_empty() {
        return Err("Valid slug, title and summary are required".into());
    }
    let states = if kind == "articles" {
        &["draft", "published", "ongoing", "archived"][..]
    } else {
        &[
            "draft",
            "documented",
            "active",
            "prototype",
            "experimental",
            "archived",
            "research",
        ][..]
    };
    if !states.contains(&m.status.as_str()) {
        return Err("Invalid status".into());
    }
    if [m.date.as_str(), m.updated.as_str()]
        .iter()
        .any(|date| !date.is_empty() && !valid_date(date))
        || (!m.updated.is_empty() && m.updated < m.date)
    {
        return Err("Invalid date or update order".into());
    }
    if record.public()
        && ((kind == "articles" && m.date.is_empty())
            || (kind == "research" && (m.date.is_empty() || m.authors.is_empty()))
            || record.body.is_empty())
    {
        return Err("Public record has missing body or required metadata".into());
    }
    for url in [&m.url, &m.pdf, &m.cover, &m.repo, &m.dataset, &m.canonical]
        .into_iter()
        .chain(m.references.iter())
        .chain(m.attachments.iter())
        .chain(m.media.iter())
    {
        if !url.is_empty() && !safe_url(url) {
            return Err(format!("Invalid URL: {url}"));
        }
    }
    if m.canonical.contains('#') {
        return Err("Canonical URLs cannot contain a fragment".into());
    }
    if !m.module.is_empty() && !MODULES.contains(&m.module.as_str()) {
        return Err("Unknown lab module".into());
    }
    Ok(record)
}
pub fn load() -> Result<Vec<Record>, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for (kind, _) in KINDS {
        for file in fs::read_dir(Path::new("content").join(kind))? {
            let path = file?.path();
            if path.extension().and_then(|x| x.to_str()) != Some("md") {
                continue;
            }
            let id = path
                .file_stem()
                .and_then(|x| x.to_str())
                .ok_or("Invalid filename")?;
            result.push(
                parse(kind, id, &fs::read_to_string(&path)?)
                    .map_err(|e| format!("{}: {e}", path.display()))?,
            );
        }
    }
    result.sort_by(|a, b| b.meta.date.cmp(&a.meta.date).then(a.id.cmp(&b.id)));
    let public: BTreeMap<_, _> = result
        .iter()
        .filter(|x| x.public())
        .map(|x| (x.key(), x))
        .collect();
    for record in public.values() {
        for key in &record.meta.related {
            if !public.contains_key(key) {
                return Err(format!("{}: missing public relation {key}", record.key()).into());
            }
        }
        for line in record.body.lines() {
            if let Some(id) = line
                .strip_prefix("{{lab:")
                .and_then(|s| s.strip_suffix("}}"))
                && (!MODULES.contains(&id) || !public.contains_key(&format!("lab/{id}")))
            {
                return Err(format!("{}: unknown lab {id}", record.key()).into());
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_and_dates() {
        assert!(valid_date("2024-02-29"));
        assert!(!valid_date("2026-02-29"));
        assert!(!valid_date("2-10-10"));
        assert!(!safe_url("//other.example"));
        assert!(!safe_url("javascript:alert(1)"));
        assert!(
            parse(
                "articles",
                "x",
                "+++\ntitle='X'\nsummary='Y'\nstatus='published'\n+++\n\nBody"
            )
            .is_err()
        );
        assert!(
            !parse(
                "articles",
                "draft",
                "+++\ntitle='X'\nsummary='Y'\nstatus='draft'\n+++\n\nBody"
            )
            .unwrap()
            .public()
        );
    }
}
