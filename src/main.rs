mod content;
mod render;
mod site;

use content::{KINDS, MODULES, Record, slug};
use render::{document, esc};
use serde_json::json;
use site::Page;
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
};

const DEFAULT_ORIGIN: &str = "https://sajenmaharjan.com.np";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
fn run() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["build"] => build(),
        ["validate"] => {
            println!("Validated {} records.", content::load()?.len());
            Ok(())
        }
        ["check-links"] => check_links(Path::new("dist")),
        ["new", kind, id] => new_entry(kind, id),
        ["preview"] => {
            build()?;
            if !Command::new("python")
                .args(["scripts/preview.py"])
                .status()?
                .success()
            {
                return Err("Preview server exited with an error".into());
            }
            Ok(())
        }
        _ => {
            println!(
                "cargo run -- [build | validate | check-links | preview | new article|project|paper|experiment SLUG]"
            );
            Ok(())
        }
    }
}
fn new_entry(kind: &str, id: &str) -> Result<()> {
    let kind = match kind {
        "article" => "articles",
        "project" => "projects",
        "paper" => "research",
        "experiment" => "lab",
        _ => return Err("Unknown entry type".into()),
    };
    if id.is_empty() || slug(id) != id {
        return Err("Use a lowercase URL slug".into());
    }
    let title = id.replace('-', " ");
    if Path::new(&format!("content/{kind}/{id}.md")).exists() {
        return Err("A published source file already uses that slug".into());
    }
    fs::create_dir_all(format!("drafts/{kind}"))?;
    let path = format!("drafts/{kind}/{id}.md");
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    writeln!(
        file,
        "+++\ntitle = {:?}\nsummary = \"Add a one-sentence abstract.\"\nstatus = \"draft\"\nlabel = \"\"\ntopics = []\n+++\n\n## Overview\n",
        title
    )?;
    println!("Created {path}");
    Ok(())
}
fn write(root: &Path, relative: &str, body: impl AsRef<[u8]>) -> Result<()> {
    let path = root.join(relative.trim_start_matches('/'));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, body)?;
    Ok(())
}
fn copy_tree(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    for file in fs::read_dir(src)? {
        let file = file?;
        let target = dest.join(file.file_name());
        let kind = file.file_type()?;
        if kind.is_dir() {
            copy_tree(&file.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(file.path(), target)?;
        } else {
            return Err(format!("Unsupported public asset: {}", file.path().display()).into());
        }
    }
    Ok(())
}
fn build() -> Result<()> {
    let origin = env::var("SITE_ORIGIN")
        .unwrap_or_else(|_| DEFAULT_ORIGIN.into())
        .trim_end_matches('/')
        .to_owned();
    let origin_parts = origin
        .split_once("://")
        .ok_or("SITE_ORIGIN must contain a scheme")?;
    if !matches!(origin_parts.0, "https" | "http")
        || origin_parts.1.is_empty()
        || !origin_parts
            .1
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b))
    {
        return Err("SITE_ORIGIN must be a plain HTTP(S) origin".into());
    }
    let records = content::load()?;
    let rows: Vec<_> = records.iter().filter(|r| r.public()).collect();
    let mut pages = BTreeMap::new();
    pages.insert("/".into(), site::home(&rows, &origin));
    for (kind, _) in KINDS {
        pages.insert(format!("/{kind}/"), site::index(kind, &rows));
    }
    for record in &rows {
        pages.insert(record.path(), site::detail(record, &rows, &origin));
    }
    pages.extend(site::collections(&rows));
    pages.insert("/search/".into(), site::search());
    static_pages(&mut pages, &origin)?;
    let stage = PathBuf::from(format!("target/site-{}", std::process::id()));
    if stage.exists() {
        return Err("A build staging path already exists".into());
    }
    fs::create_dir_all(&stage)?;
    let outcome = generate(&stage, &pages, &rows, &origin);
    if let Err(error) = outcome {
        let _ = fs::remove_dir_all(&stage);
        return Err(error);
    }
    let dest = Path::new("dist");
    let backup = stage.with_extension("previous");
    if dest.exists() {
        fs::rename(dest, &backup)?;
    }
    if let Err(error) = fs::rename(&stage, dest) {
        if backup.exists() {
            fs::rename(&backup, dest)?;
        }
        return Err(error.into());
    }
    if backup.exists() {
        fs::remove_dir_all(backup)?;
    }
    println!(
        "Built {} pages and {} independently loadable WebAssembly modules.",
        pages.len(),
        MODULES.len() + 1
    );
    Ok(())
}
fn generate(
    stage: &Path,
    pages: &BTreeMap<String, Page>,
    rows: &[&Record],
    origin: &str,
) -> Result<()> {
    copy_tree(Path::new("assets"), &stage.join("assets"))?;
    if Path::new("public").is_dir() {
        copy_tree(Path::new("public"), stage)?;
    }
    fs::create_dir_all(stage.join("wasm"))?;
    let mut release = std::collections::hash_map::DefaultHasher::new();
    for module in MODULES.into_iter().chain(["search"]) {
        let file = stage.join(format!("wasm/{module}.wasm"));
        let status = Command::new(env::var("RUSTC").unwrap_or_else(|_| "rustc".into()))
            .args([
                "--edition=2024",
                "--target",
                "wasm32-unknown-unknown",
                "--crate-type",
                "cdylib",
                "-C",
                "opt-level=z",
                "-C",
                "lto=fat",
                "-C",
                "panic=abort",
                "-C",
                "strip=symbols",
                "-C",
                "link-arg=--max-memory=2097152",
            ])
            .arg(format!("kernels/{module}.rs"))
            .arg("-o")
            .arg(&file)
            .status()?;
        if !status.success() {
            return Err(format!("WebAssembly compilation failed for {module}").into());
        }
        fs::read(file)?.hash(&mut release);
    }
    for path in ["assets/site.css", "assets/site.js"] {
        fs::read(path)?.hash(&mut release);
    }
    let index = search_index(rows, pages);
    index.hash(&mut release);
    let release = format!("{:016x}", release.finish());
    for (path, page) in pages {
        let dest = if path == "/404.html" {
            path.clone()
        } else {
            format!("{path}index.html")
        };
        write(stage, &dest, page.render(path, origin, &release))?;
    }
    write(stage, "search-index.json", index)?;
    let mut sitemap = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#,
    );
    for (path, page) in pages {
        let url = format!("{origin}{path}");
        if page.noindex || page.canonical_url(path, origin) != url {
            continue;
        }
        sitemap.push_str(&format!("<url><loc>{}</loc>", esc(&url)));
        if let Some(r) = rows.iter().find(|r| r.path() == *path) {
            let date = if r.meta.updated.is_empty() {
                &r.meta.date
            } else {
                &r.meta.updated
            };
            if !date.is_empty() {
                sitemap.push_str(&format!("<lastmod>{date}</lastmod>"));
            }
        }
        sitemap.push_str("</url>");
    }
    sitemap.push_str("</urlset>");
    write(stage, "sitemap.xml", sitemap)?;
    write(
        stage,
        "robots.txt",
        format!("User-agent: *\nAllow: /\nSitemap: {origin}/sitemap.xml\n"),
    )?;
    write(stage, "feed.xml", feed(rows, origin))?;
    for r in rows.iter().filter(|r| r.kind == "research") {
        write(
            stage,
            &format!("{}/citation.bib", r.path().trim_end_matches('/')),
            bib(r),
        )?;
    }
    check_links(stage)
}
fn feed(rows: &[&Record], origin: &str) -> String {
    let mut out = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel><title>Sajen Maharjan — Articles</title><link>{origin}/</link><description>Technical articles from Sajen Maharjan</description><atom:link href="{origin}/feed.xml" rel="self" type="application/rss+xml"/>"#
    );
    for r in rows.iter().filter(|r| r.kind == "articles").take(25) {
        let url = format!("{origin}{}", r.path());
        out.push_str(&format!("<item><title>{}</title><link>{url}</link><guid>{url}</guid><description>{}</description><pubDate>{}</pubDate></item>",esc(&r.meta.title),esc(&r.meta.summary),rss_date(&r.meta.date)));
    }
    out.push_str("</channel></rss>");
    out
}
fn rss_date(date: &str) -> String {
    let y: i32 = date[..4].parse().unwrap();
    let m: usize = date[5..7].parse().unwrap();
    let d: i32 = date[8..].parse().unwrap();
    let y_calc = if m < 3 { y - 1 } else { y };
    let shift = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][m - 1];
    let day = (y_calc + y_calc / 4 - y_calc / 100 + y_calc / 400 + shift + d) % 7;
    format!(
        "{}, {d:02} {} {y:04} 00:00:00 GMT",
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][day as usize],
        [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"
        ][m - 1]
    )
}
fn bib(r: &Record) -> String {
    let m = &r.meta;
    let kind = if m.label == "Journal article" {
        "article"
    } else {
        "misc"
    };
    let field = if kind == "article" {
        "journal"
    } else {
        "howpublished"
    };
    format!(
        "@{kind}{{maharjan{}{},\n  title = {{{}}},\n  author = {{{}}},\n  year = {{{}}},\n  {field} = {{{}}},\n  doi = {{{}}},\n  url = {{{}}}\n}}\n",
        &m.date[..4],
        r.id.replace('-', ""),
        m.title,
        m.authors.join(" and "),
        &m.date[..4],
        m.venue,
        m.doi,
        m.url
    )
}
fn search_index(rows: &[&Record], pages: &BTreeMap<String, Page>) -> String {
    let mut index = Vec::new();
    for r in rows {
        let content = document(&r.body).plain;
        let keywords = r
            .meta
            .topics
            .iter()
            .chain(&r.meta.tags)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ");
        index.push(json!({"title":r.meta.title,"summary":r.meta.summary,"url":r.path(),"kind":r.kind,"topics":r.meta.topics,"label":r.meta.label,"category":r.meta.category,"date":r.meta.date,"text":content.split_whitespace().collect::<Vec<_>>().join(" "),"keywords":keywords}));
    }
    for (path, page) in pages
        .iter()
        .filter(|(path, _)| path.starts_with("/topics/") && *path != "/topics/")
    {
        index.push(json!({"title":page.title,"summary":page.description,"url":path,"kind":"topics","topics":[],"label":"","category":"","date":"","text":"","keywords":""}));
    }
    serde_json::to_string(&index).unwrap()
}
fn static_pages(pages: &mut BTreeMap<String, Page>, origin: &str) -> Result<()> {
    for (route, title, description) in [
        (
            "about",
            "About",
            "Meet Sajen Maharjan, a Kathmandu engineer, researcher, and technology entrepreneur working across software, embedded systems, signal processing, and application security.",
        ),
        (
            "experience",
            "Engineering Experience",
            "Sajen Maharjan’s experience as CEO of Pragya Technologies and CTO of Enlighten Infosys, with earlier work in avionics and application security.",
        ),
        (
            "recognition",
            "Recognition",
            "Engineering competition results for Sajen Maharjan’s teams, including KU Hackfest, LOCUS, Vertex Hacks, and Asian Hack.",
        ),
        (
            "contact",
            "Contact",
            "Find Sajen Maharjan’s professional profiles and contact him about engineering collaboration or research.",
        ),
        (
            "colophon",
            "Colophon",
            "How the archive is built and published.",
        ),
        (
            "changelog",
            "Changelog",
            "Changes to the engineering archive.",
        ),
        (
            "cv",
            "Public CV",
            "Sajen Maharjan’s public CV, with engineering leadership, education at IOE Thapathali Campus, selected projects, and research publications.",
        ),
    ] {
        let content = fs::read_to_string(format!("content/pages/{route}.md"))?;
        let content = content.replace("{{profile-links}}", &site::profile_links());
        let heading = if route == "about" {
            "About Sajen Maharjan"
        } else {
            title
        };
        let mut body = site::page_header("Sajen Maharjan", heading, description);
        for section in content.split("\n{{profiles}}\n") {
            body.push_str("<div class=\"prose\">");
            body.push_str(&document(section).html);
            body.push_str("</div>");
            if content.contains("\n{{profiles}}\n")
                && section == content.split("\n{{profiles}}\n").next().unwrap_or("")
            {
                body.push_str(&site::profile_links());
            }
        }
        if route == "contact" {
            let contact = env::var("PUBLIC_CONTACT_EMAIL").unwrap_or_default();
            if !contact.is_empty()
                && contact.split_once('@').is_some()
                && contact
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"@.+_-".contains(&b))
            {
                body.push_str(&format!(
                    "<p><a href=\"mailto:{}\">{}</a></p>",
                    esc(&contact),
                    esc(&contact)
                ));
            }
        }
        if route == "experience" {
            body = body
                .replace(
                    "id=\"section-chief-executive-officer-pragya-technologies\"",
                    "id=\"pragya\"",
                )
                .replace(
                    "id=\"section-chief-technology-officer-enlighten-infosys\"",
                    "id=\"enlighten\"",
                );
        }
        let mut page = Page::new(title, description, body);
        if route == "about" {
            page.schema = site::profile_schema(origin, "/about/");
        }
        pages.insert(format!("/{route}/"), page);
    }
    let mut missing = Page::new(
        "Page not found",
        "This archive address could not be found.",
        format!(
            "{}<p><a href=\"/\">Return to the archive</a> · <a href=\"/search/\">Search the archive</a></p>",
            site::page_header(
                "404",
                "Page not found",
                "This archive address could not be found."
            )
        ),
    );
    missing.noindex = true;
    pages.insert("/404.html".into(), missing);
    Ok(())
}
fn check_links(root: &Path) -> Result<()> {
    fn walk(root: &Path, dir: &Path) -> Result<()> {
        for file in fs::read_dir(dir)? {
            let path = file?.path();
            if path.is_dir() {
                walk(root, &path)?;
            } else if path.extension().and_then(|e| e.to_str()) == Some("html") {
                let html = fs::read_to_string(&path)?;
                for key in ["href=\"/", "src=\"/"] {
                    for item in html.split(key).skip(1) {
                        let raw = item.split('"').next().unwrap_or("");
                        let mut parts = raw.splitn(2, '#');
                        let value = parts.next().unwrap_or("").split('?').next().unwrap_or("");
                        let target = root.join(value);
                        let target = if target.is_dir() {
                            target.join("index.html")
                        } else {
                            target
                        };
                        if !target.is_file() {
                            return Err(format!("{}: missing /{value}", path.display()).into());
                        }
                        if let Some(anchor) = parts.next().filter(|p| !p.is_empty())
                            && target.extension().and_then(|e| e.to_str()) == Some("html")
                            && !fs::read_to_string(&target)?.contains(&format!("id=\"{anchor}\""))
                        {
                            return Err(format!(
                                "{}: missing anchor /{value}#{anchor}",
                                path.display()
                            )
                            .into());
                        }
                    }
                }
            }
        }
        Ok(())
    }
    walk(root, root)?;
    println!("Checked generated internal links.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publication_and_draft_boundary() {
        let mut all = content::load().unwrap();
        all.push(
            content::parse(
                "articles",
                "compression-notes",
                "+++\ntitle='Example Draft'\nsummary='Draft test fixture'\nstatus='draft'\n+++\n\nA test fixture.",
            )
            .unwrap(),
        );
        let rows: Vec<_> = all.iter().filter(|r| r.public()).collect();
        let origin = "https://example.test";
        assert!(all.len() > rows.len());
        let index = search_index(&rows, &site::collections(&rows));
        assert!(!index.contains("compression-notes"));
        assert!(!feed(&rows, origin).contains("compression-notes"));
        assert!(feed(&rows, origin).contains("Wed, 16 Dec 2026"));
        let r = rows.iter().find(|r| r.id == "wireless-relay").unwrap();
        assert!(bib(r).contains("Dishan Shakya and Diwas Dahal"));
        assert!(
            site::detail(r, &rows, origin)
                .render(&r.path(), origin, "test")
                .contains("citation_author")
        );
    }
}
