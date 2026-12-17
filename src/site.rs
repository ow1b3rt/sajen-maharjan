use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    content::{KINDS, Record, slug},
    render::{document, esc, href},
};

pub const NAME: &str = "Sajen Maharjan";
pub const LINKEDIN: &str = "https://np.linkedin.com/in/sajenmaharjan";
pub const GITHUB: &str = "https://github.com/ow1b3rt";
pub const SOCIAL: &str = "https://x.com/sajen_maharjan";
const FACEBOOK: &str = "https://www.facebook.com/sajenmaharjan.127.0.0.1";
const SOCIAL_IMAGE_ALT: &str =
    "Sajen Maharjan Engineering Archive with a green wireframe illustration";
pub fn title(kind: &str) -> &str {
    KINDS
        .iter()
        .find(|x| x.0 == kind)
        .map(|x| x.1)
        .unwrap_or("Archive")
}
pub fn profile_links() -> String {
    format!(
        r#"<div class="profile-links"><a href="{GITHUB}">GitHub <span aria-hidden="true">↗</span></a><a href="{LINKEDIN}">LinkedIn <span aria-hidden="true">↗</span></a><a href="{SOCIAL}">X <span aria-hidden="true">↗</span></a><a href="{FACEBOOK}">Facebook <span aria-hidden="true">↗</span></a><a href="/cv/">CV <span aria-hidden="true">↘</span></a></div>"#
    )
}
fn person_ref(origin: &str) -> Value {
    json!({"@id":format!("{origin}/#person")})
}

fn author_entity(name: &str, origin: &str) -> Value {
    match name {
        NAME => person_ref(origin),
        "Engineering Archive" => {
            json!({"@type":"Organization","name":name,"url":format!("{origin}/colophon/")})
        }
        _ => json!({"@type":"Person","name":name}),
    }
}

fn author_links(authors: &[String]) -> String {
    authors
        .iter()
        .map(|name| {
            if name == NAME {
                href("/about/", name)
            } else {
                esc(name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn person(origin: &str) -> Value {
    json!({
        "@type":"Person",
        "@id":format!("{origin}/#person"),
        "name":NAME,
        "url":format!("{origin}/about/"),
        "jobTitle":"Engineer and Researcher",
        "homeLocation":{"@type":"Place","name":"Kathmandu, Nepal"},
        "sameAs":[GITHUB,LINKEDIN,FACEBOOK],
        "worksFor":[
            {"@type":"Organization","name":"Pragya Technologies","url":"https://pragyatechnologies.com/"},
            {"@type":"Organization","name":"Enlighten Infosys","url":"https://enlighteninfosys.com/"}
        ],
        "knowsAbout":["Software Engineering","Embedded Systems","Digital Signal Processing","Application Security"]
    })
}

pub fn profile_schema(origin: &str, path: &str) -> Value {
    json!({"@type":"ProfilePage","@id":format!("{origin}{path}#profile"),"mainEntity":person_ref(origin)})
}
pub struct Page {
    pub title: String,
    pub description: String,
    pub body: String,
    pub schema: Value,
    pub styles: bool,
    pub noindex: bool,
    pub extra: String,
    pub canonical: String,
}
impl Page {
    pub fn new(title: impl Into<String>, description: impl Into<String>, body: String) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            body,
            schema: Value::Null,
            styles: false,
            noindex: false,
            extra: String::new(),
            canonical: String::new(),
        }
    }
    pub fn canonical_url(&self, path: &str, origin: &str) -> String {
        if self.canonical.is_empty() {
            format!("{origin}{path}")
        } else if self.canonical.starts_with('/') {
            format!("{origin}{}", self.canonical)
        } else {
            self.canonical.clone()
        }
    }

    pub fn render(&self, path: &str, origin: &str, version: &str) -> String {
        let canonical = self.canonical_url(path, origin);
        let page_title = if path == "/" {
            format!("{NAME} — Engineer & Researcher in Kathmandu")
        } else {
            format!("{} — {NAME}", self.title)
        };
        let active = path.trim_matches('/').split('/').next().unwrap_or("");
        let nav = [
            ("", "Home"),
            ("articles", "Articles"),
            ("projects", "Projects"),
            ("research", "Research"),
            ("lab", "Lab"),
            ("about", "About"),
        ]
        .into_iter()
        .map(|(route, label)| {
            let dest = if route.is_empty() {
                "/".into()
            } else {
                format!("/{route}/")
            };
            let current = if path == dest {
                " aria-current=\"page\""
            } else if active == route {
                " class=\"section-current\""
            } else {
                ""
            };
            format!("<a href=\"{dest}\"{current}>{label}</a>")
        })
        .collect::<String>();
        let website_id = format!("{origin}/#website");
        let mut graph = vec![
            json!({"@type":"WebSite","@id":website_id,"name":NAME,"alternateName":format!("{NAME} Engineering Archive"),"url":format!("{origin}/"),"inLanguage":"en","publisher":person_ref(origin)}),
            person(origin),
        ];
        if let Some(fields) = self.schema.as_object() {
            let mut entity = fields.clone();
            entity.insert("url".into(), json!(canonical));
            entity.insert("isPartOf".into(), json!({"@id":website_id}));
            graph.push(Value::Object(entity));
        }
        if path != "/" && !self.noindex {
            let segments = path.trim_matches('/').split('/').collect::<Vec<_>>();
            let mut crumbs = vec![
                json!({"@type":"ListItem","position":1,"name":"Home","item":format!("{origin}/")}),
            ];
            if segments.len() > 1 {
                let section = segments[0];
                let label = match section {
                    "topics" => "Topics",
                    "series" => "Series",
                    _ => title(section),
                };
                crumbs.push(json!({"@type":"ListItem","position":2,"name":label,"item":format!("{origin}/{section}/")}));
            }
            crumbs.push(json!({"@type":"ListItem","position":crumbs.len()+1,"name":self.title,"item":canonical}));
            graph.push(json!({"@type":"BreadcrumbList","itemListElement":crumbs}));
        }
        let schema = json!({"@context":"https://schema.org","@graph":graph})
            .to_string()
            .replace('<', "\\u003c");
        let robots = if self.noindex {
            "noindex,follow"
        } else {
            "max-image-preview:large"
        };
        let og_type = match self.schema.get("@type").and_then(Value::as_str) {
            Some("BlogPosting" | "ScholarlyArticle") => "article",
            _ => "website",
        };
        let main_class = match active {
            "research" => " research-main",
            _ if self.styles => " home-main",
            _ => "",
        };
        let display_title = esc(&page_title);
        let description = esc(&self.description);
        let canonical = esc(&canonical);
        let primary = if active == "search" {
            " aria-current=\"page\""
        } else {
            ""
        };
        format!(
            r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{display_title}</title><meta name="description" content="{description}"><meta name="theme-color" content="#0a0c09"><meta name="robots" content="{robots}">
<link rel="canonical" href="{canonical}"><link rel="alternate" type="application/rss+xml" href="/feed.xml" title="Sajen Maharjan — Articles">
<link rel="icon" href="/favicon.ico" sizes="16x16 32x32 48x48"><link rel="icon" href="/assets/mark.svg" type="image/svg+xml" sizes="any"><link rel="stylesheet" href="/assets/site.css?v={version}"><script type="module" src="/assets/site.js?v={version}"></script>
<meta property="og:title" content="{display_title}"><meta property="og:description" content="{description}"><meta property="og:url" content="{canonical}"><meta property="og:type" content="{og_type}"><meta property="og:site_name" content="{NAME}">
<meta property="og:image" content="{origin}/assets/social.png"><meta property="og:image:type" content="image/png"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="{SOCIAL_IMAGE_ALT}">
<meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="{display_title}"><meta name="twitter:description" content="{description}"><meta name="twitter:image" content="{origin}/assets/social.png"><meta name="twitter:image:alt" content="{SOCIAL_IMAGE_ALT}">{}
<script type="application/ld+json">{schema}</script></head>
<body data-release="{version}"><a class="skip-link" href="#main">Skip to content</a>
<div class="wrap"><header class="site-header"><a class="brand" href="/"><span class="brand-icon" aria-hidden="true">S<span>_</span></span><span>SAJEN<span class="brand-dot">.</span><small>ENGINEERING ARCHIVE</small></span></a>
<nav class="primary-nav" aria-label="Primary">{nav}</nav><a class="search-link" href="/search/" aria-keyshortcuts="Alt+/"{primary}><svg viewBox="0 0 20 20" fill="none" aria-hidden="true"><circle cx="8.5" cy="8.5" r="4.5"/><path d="m12 12 4 4"/></svg><span>Search</span><kbd aria-hidden="true">Alt /</kbd></a></header>
<main id="main" class="main{main_class}">{}</main>
<footer class="site-footer"><div><a class="footer-brand" href="/">SAJEN<span>.</span> MAHARJAN</a><p>© 2026 Sajen Maharjan · Kathmandu, Nepal</p></div><nav aria-label="Footer"><a href="/contact/">Contact</a><a href="/topics/">Topics</a><a href="/recognition/">Recognition</a><a href="/feed.xml">RSS</a><a href="/changelog/">Changelog</a><a href="/colophon/">Colophon</a></nav></footer>
</div></body></html>"##,
            self.extra, self.body
        )
    }
}

fn art(id: &str) -> Option<(&str, &str)> {
    match id {
        "isonet" => Some(("signal", "Audio waveforms")),
        "hall-effect-glove" => Some(("sensor", "Magnetic sensor field diagram")),
        "fmtg" => Some(("network", "Radio relay topology")),
        _ => None,
    }
}
pub fn topic_links(topics: &[String]) -> String {
    topics
        .iter()
        .map(|t| href(&format!("/topics/{}/", slug(t)), t))
        .collect::<Vec<_>>()
        .join(" <span aria-hidden=\"true\">/</span> ")
}
fn section(n: &str, name: &str, url: &str, label: &str) -> String {
    format!(
        r#"<div class="section-head"><h2><span>{n} /</span> {name}</h2><a href="{url}">{label} <span aria-hidden="true">↗</span></a></div>"#
    )
}
fn row(record: &Record, heading: &str) -> String {
    let m = &record.meta;
    let date = if m.date.is_empty() {
        String::new()
    } else {
        format!(
            "<time datetime=\"{}\">{}</time><span> / </span>",
            esc(&m.date),
            esc(&m.date)
        )
    };
    format!(
        r#"<article class="index-row"><div class="row-meta">{date}{}</div><{heading}>{}</{heading}><p>{}</p><div class="topics">{}</div></article>"#,
        esc(&m.label),
        href(&record.path(), &m.title),
        esc(&m.summary),
        topic_links(&m.topics)
    )
}
pub fn home(rows: &[&Record], origin: &str) -> Page {
    let mut body = format!(
        r#"<div class="archive-line"><span><i></i> PERSONAL ENGINEERING ARCHIVE</span><span>27.7172° N &nbsp; 85.3240° E</span></div>
<section class="hero"><div class="hero-copy"><p class="eyebrow"><span></span> KATHMANDU, NEPAL</p>
<h1>Sajen<br><em>Maharjan<span>.</span></em></h1>
<p class="hero-role">Engineer, researcher &amp; technology entrepreneur</p>
<p class="hero-intro">I build and take apart systems across hardware, software and computation to understand how they work.</p>
<div class="affiliations"><a href="/experience/#pragya">CEO, Pragya Technologies</a><a href="/experience/#enlighten">CTO, Enlighten Infosys</a></div>
{}</div>
<figure class="hero-figure"><div class="figure-label"><span>FIG. 01</span><span>DISCRETE SURFACE / X·Y·Z</span></div><img src="/assets/surface.svg" width="520" height="365" alt="Projected radial wave on a three-dimensional coordinate grid"><figcaption><span>f(r) = sin(r) / r</span><span><i></i> COMPUTATIONAL STUDY</span></figcaption></figure></section>
<nav class="directory" aria-label="Archive sections">
<a href="/articles/"><span>01</span><strong>Articles</strong><b aria-hidden="true">↗</b></a>
<a href="/projects/"><span>02</span><strong>Projects</strong><b aria-hidden="true">↗</b></a>
<a href="/research/"><span>03</span><strong>Research</strong><b aria-hidden="true">↗</b></a>
<a href="/lab/"><span>04</span><strong>Lab</strong><b aria-hidden="true">↗</b></a></nav>"#,
        profile_links()
    );
    body.push_str("<div class=\"home-split\"><section>");
    body.push_str(&section(
        "01",
        "Latest writing",
        "/articles/",
        "All articles",
    ));
    for record in rows.iter().filter(|r| r.kind == "articles").take(2) {
        body.push_str(&row(record, "h3"));
    }
    body.push_str("</section><section>");
    body.push_str(&section(
        "02",
        "Selected projects",
        "/projects/",
        "Project archive",
    ));
    body.push_str("<div class=\"selected-list\">");
    for id in ["isonet", "hall-effect-glove", "fmtg"] {
        if let Some(r) = rows
            .iter()
            .find(|r| r.kind == "projects" && r.id == id && r.meta.featured)
        {
            let (img, _) = art(id).unwrap();
            body.push_str(&format!(r#"<article class="selected"><img src="/assets/{img}.svg" width="90" height="58" alt=""><div><h3>{}</h3><p>{}</p></div><span aria-hidden="true">↗</span></article>"#,href(&r.path(),&r.meta.title),esc(&r.meta.summary)));
        }
    }
    body.push_str("</div></section></div><div class=\"home-split bottom-split\"><section>");
    body.push_str(&section(
        "03",
        "Research papers",
        "/research/",
        "All research",
    ));
    for record in rows.iter().filter(|r| r.kind == "research") {
        body.push_str(&row(record, "h3"));
    }
    body.push_str("</section><section>");
    body.push_str(&section("04", "Engineering lab", "/lab/", "Open lab"));
    for id in ["fourier", "entropy", "wireframe", "compression"] {
        if let Some(record) = rows.iter().find(|r| r.kind == "lab" && r.id == id) {
            body.push_str(&row(record, "h3"));
        }
    }
    body.push_str("</section></div>");
    let mut page = Page::new(
        NAME,
        "Sajen Maharjan is an engineer and researcher in Kathmandu, Nepal. Explore his software and embedded systems projects, publications, and WebAssembly experiments.",
        body,
    );
    page.styles = true;
    page.schema = profile_schema(origin, "/");
    page
}
pub fn index(kind: &str, rows: &[&Record]) -> Page {
    let name = title(kind);
    let description = match kind {
        "articles" => {
            "Technical notes and reproducible experiments across engineering, computation and science."
        }
        "projects" => {
            "Engineering projects by Sajen Maharjan, from document intelligence and backend tools to embedded sensors, wireless relays, and speech extraction."
        }
        "research" => {
            "Research publications co-authored by Sajen Maharjan on face-guided speech extraction, a sign-language sensor glove, and multi-hop wireless networks."
        }
        "lab" => {
            "Run Sajen Maharjan’s Rust and WebAssembly experiments in Fourier synthesis, information entropy, 3D projection, and lossless compression."
        }
        _ => "",
    };
    let mut body = page_header("Archive", name, description);
    body.push_str("<div class=\"archive-grid\">");
    for record in rows.iter().filter(|x| x.kind == kind) {
        let illustration = if kind == "projects" {
            art(&record.id)
        } else {
            None
        };
        body.push_str("<div class=\"archive-entry\">");
        if let Some((image, alt)) = illustration {
            body.push_str(&format!(r#"<img class="entry-art" src="/assets/{image}.svg" alt="{alt}" width="270" height="100">"#));
        }
        body.push_str(&row(record, "h2"));
        body.push_str("</div>");
    }
    body.push_str("</div>");
    Page::new(name, description, body)
}
pub fn page_header(label: &str, name: &str, description: &str) -> String {
    format!(
        r#"<header class="page-heading"><p class="eyebrow"><span></span> {}</p><h1>{}</h1><p class="lede">{}</p></header>"#,
        esc(label),
        esc(name),
        esc(description)
    )
}
pub fn detail(record: &Record, rows: &[&Record], origin: &str) -> Page {
    let m = &record.meta;
    let doc = document(&record.body);
    let mut body = format!(
        r#"<nav aria-label="Breadcrumb" class="breadcrumbs"><a href="/">Home</a><span>/</span>{}</nav>"#,
        href(&format!("/{}/", record.kind), title(&record.kind))
    );
    body.push_str(&page_header(&m.label, &m.title, &m.summary));
    body.push_str("<div class=\"detail-meta\">");
    if !m.date.is_empty() {
        body.push_str(&format!(
            "<time datetime=\"{}\">{}</time>",
            esc(&m.date),
            esc(&m.date)
        ));
    }
    if !m.updated.is_empty() {
        body.push_str(&format!(
            "<span>Updated <time datetime=\"{}\">{}</time></span>",
            esc(&m.updated),
            esc(&m.updated)
        ));
    }
    if record.kind == "articles" {
        body.push_str(&format!(
            "<span>{} min read</span>",
            doc.plain.split_whitespace().count().div_ceil(225).max(1)
        ));
        body.push_str(&format!(
            "<span>{}</span>",
            if m.authors.is_empty() {
                href("/about/", NAME)
            } else {
                author_links(&m.authors)
            }
        ));
        if m.status != "published" {
            body.push_str(&format!("<span>{}</span>", esc(&m.status)));
        }
    }
    body.push_str(&topic_links(&m.topics));
    body.push_str("</div><div class=\"reading-layout\">");
    if !doc.toc.is_empty() {
        body.push_str("<aside class=\"toc\"><details open><summary>On this page</summary><nav aria-label=\"On this page\"><ol>");
        for (id, label, level) in &doc.toc {
            body.push_str(&format!(
                "<li class=\"toc-{level}\">{}</li>",
                href(&format!("#{id}"), label)
            ));
        }
        body.push_str("</ol></nav></details></aside>");
    }
    body.push_str("<article class=\"prose\">");
    if !m.authors.is_empty() && record.kind != "articles" {
        body.push_str(&format!(
            "<p class=\"authors\">{}</p>",
            author_links(&m.authors)
        ));
    }
    if !m.venue.is_empty() {
        body.push_str(&format!("<p>{}</p>", esc(&m.venue)));
    }
    for (url, label) in [
        (&m.url, "Official record"),
        (&m.pdf, "Paper PDF"),
        (&m.repo, "Repository"),
        (&m.dataset, "Dataset"),
    ] {
        if !url.is_empty() {
            body.push_str(&format!("<p>{}</p>", href(url, label)));
        }
    }
    if !m.doi.is_empty() {
        body.push_str(&format!(
            "<p>DOI · {}</p>",
            href(&format!("https://doi.org/{}", m.doi), &m.doi)
        ));
    }
    if !m.cover.is_empty() {
        body.push_str(&format!(
            "<figure><img src=\"{}\" alt=\"{}\"></figure>",
            esc(&m.cover),
            esc(&m.description)
        ));
    }
    body.push_str(&doc.html);
    if record.kind == "research" {
        body.push_str(&format!("<h2>Citation</h2><p>{} ({}). <cite>{}</cite>. {}.</p><p><a href=\"{}/citation.bib\" download>Download BibTeX</a></p>",esc(&m.authors.join(", ")),&m.date[..4],esc(&m.title),esc(&m.venue),record.path().trim_end_matches('/')));
    }
    if record.kind == "articles" && m.status != "ongoing" {
        body.push_str(&format!(
            "<h2>Cite this article</h2><p>{} ({}). <cite>{}</cite>. {}</p>",
            if m.authors.is_empty() {
                NAME.into()
            } else {
                esc(&m.authors.join(", "))
            },
            esc(&m.date),
            esc(&m.title),
            href(
                &format!("{origin}{}", record.path()),
                &format!("{origin}{}", record.path())
            )
        ));
    }
    for (label, items) in [
        ("References", &m.references),
        ("Attachments", &m.attachments),
        ("Media", &m.media),
    ] {
        if !items.is_empty() {
            body.push_str(&format!("<h2>{label}</h2><ul>"));
            for link in items {
                body.push_str(&format!("<li>{}</li>", href(link, link)));
            }
            body.push_str("</ul>");
        }
    }
    for (label, items) in [
        ("Technologies", &m.technologies),
        ("Collaborators", &m.collaborators),
        ("Recognition", &m.recognition),
        ("Revisions", &m.revisions),
    ] {
        if !items.is_empty() {
            body.push_str(&format!(
                "<h2>{label}</h2><ul>{}</ul>",
                items
                    .iter()
                    .map(|s| format!("<li>{}</li>", esc(s)))
                    .collect::<String>()
            ));
        }
    }
    for (label, value) in [
        ("Role", &m.role),
        ("Category", &m.category),
        ("Difficulty", &m.difficulty),
        ("Disclosure", &m.disclosure),
        ("Acknowledgements", &m.acknowledgements),
        ("License", &m.license),
        ("Source", &m.source),
    ] {
        if !value.is_empty() {
            body.push_str(&format!(
                "<p><strong>{label}</strong> · {}</p>",
                if crate::content::safe_url(value) {
                    href(value, value)
                } else {
                    esc(value)
                }
            ));
        }
    }
    if !m.related.is_empty() {
        body.push_str("<h2>Related records</h2><ul>");
        for related in &m.related {
            if let Some(r) = rows.iter().find(|r| r.key() == *related) {
                body.push_str(&format!("<li>{}</li>", href(&r.path(), &r.meta.title)));
            }
        }
        body.push_str("</ul>");
    }
    if !m.series.is_empty() {
        body.push_str(&format!(
            "<h2>{}</h2>",
            href(&format!("/series/{}/", slug(&m.series)), &m.series)
        ));
        let mut parts = rows
            .iter()
            .filter(|r| r.meta.series == m.series)
            .collect::<Vec<_>>();
        parts.sort_by_key(|r| r.meta.order);
        if let Some(index) = parts.iter().position(|r| r.key() == record.key()) {
            body.push_str("<nav class=\"series-nav\" aria-label=\"Series navigation\">");
            if index > 0 {
                let r = parts[index - 1];
                body.push_str(&href(&r.path(), &format!("Previous · {}", r.meta.title)));
            }
            if let Some(r) = parts.get(index + 1) {
                body.push_str(&href(&r.path(), &format!("Next · {}", r.meta.title)));
            }
            body.push_str("</nav>");
        }
    }
    body.push_str("</article></div>");
    let mut page = Page::new(&m.title, &m.summary, body);
    page.canonical = m.canonical.clone();
    if record.kind == "research" {
        let mut meta = vec![
            ("citation_title", m.title.as_str()),
            ("citation_publication_date", m.date.as_str()),
            ("citation_doi", m.doi.as_str()),
            ("citation_pdf_url", m.pdf.as_str()),
            ("citation_journal_title", m.journal.as_str()),
            ("citation_volume", m.volume.as_str()),
            ("citation_issue", m.issue.as_str()),
            ("citation_firstpage", m.first_page.as_str()),
            ("citation_lastpage", m.last_page.as_str()),
        ];
        meta.extend(m.authors.iter().map(|a| ("citation_author", a.as_str())));
        page.extra = meta
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("<meta name=\"{k}\" content=\"{}\">", esc(v)))
            .collect();
        page.schema = json!({
            "@type":"ScholarlyArticle",
            "headline":m.title,
            "description":m.summary,
            "datePublished":m.date,
            "dateModified":if m.updated.is_empty(){&m.date}else{&m.updated},
            "keywords":m.topics,
            "author":m.authors.iter().map(|name| author_entity(name,origin)).collect::<Vec<_>>()
        });
        if !m.doi.is_empty() {
            page.schema["identifier"] = json!(m.doi);
        }
        if !m.url.is_empty() {
            page.schema["sameAs"] = json!(m.url);
        }
    } else if record.kind == "articles" {
        let authors = if m.authors.is_empty() {
            vec![person_ref(origin)]
        } else {
            m.authors
                .iter()
                .map(|name| author_entity(name, origin))
                .collect()
        };
        page.schema = json!({
            "@type":"BlogPosting",
            "headline":m.title,
            "description":m.summary,
            "datePublished":m.date,
            "dateModified":if m.updated.is_empty(){&m.date}else{&m.updated},
            "author":authors,
            "publisher":person_ref(origin),
            "keywords":m.topics,
            "mainEntityOfPage":page.canonical_url(&record.path(),origin)
        });
    } else if record.kind == "projects" && (!m.repo.is_empty() || m.label == "Library") {
        page.schema = json!({"@type":"SoftwareSourceCode","name":m.title,"description":m.summary,"codeRepository":if m.repo.is_empty(){&m.url}else{&m.repo}});
    }
    page
}
pub fn collections(rows: &[&Record]) -> BTreeMap<String, Page> {
    let initial = [
        "Reverse Engineering",
        "Cybersecurity",
        "CTF",
        "Networking",
        "Algorithms",
        "Mathematics",
        "Physics",
        "Compression",
        "File Formats",
        "Binary Analysis",
        "Operating Systems",
        "Compilers",
        "Programming Languages",
        "Computer Graphics",
        "Electronics",
        "Embedded Systems",
        "RF Engineering",
        "Digital Signal Processing",
        "Machine Learning",
        "Artificial Intelligence",
        "Software Engineering",
        "Systems Engineering",
        "Engineering Hacks",
        "Research Methodology",
        "Entrepreneurship",
    ];
    let mut pages = BTreeMap::new();
    for (taxonomy, values) in [
        (
            "topics",
            initial
                .into_iter()
                .chain(
                    rows.iter()
                        .flat_map(|r| r.meta.topics.iter().map(String::as_str)),
                )
                .collect::<BTreeSet<_>>(),
        ),
        (
            "series",
            rows.iter()
                .map(|r| r.meta.series.as_str())
                .filter(|s| !s.is_empty())
                .collect::<BTreeSet<_>>(),
        ),
    ] {
        let label = if taxonomy == "topics" {
            "Topics"
        } else {
            "Series"
        };
        let desc = format!(
            "Browse public archive records by {}.",
            if taxonomy == "topics" {
                "topic"
            } else {
                "series"
            }
        );
        let mut listing = page_header("Discovery", label, &desc);
        listing.push_str("<ul class=\"topic-list\">");
        for value in values {
            let mut found = rows
                .iter()
                .filter(|r| {
                    if taxonomy == "topics" {
                        r.meta.topics.iter().any(|t| t == value)
                    } else {
                        r.meta.series == value
                    }
                })
                .copied()
                .collect::<Vec<_>>();
            if taxonomy == "series" {
                found.sort_by_key(|r| r.meta.order);
            }
            let path = format!("/{taxonomy}/{}/", slug(value));
            if found.is_empty() {
                listing.push_str(&format!("<li>{} <small>0</small></li>", esc(value)));
                continue;
            }
            listing.push_str(&format!(
                "<li>{} <small>{}</small></li>",
                href(&path, value),
                found.len()
            ));
            let desc = format!("Browse {} records in {value}.", found.len());
            let mut body = page_header(label, value, &desc);
            body.push_str("<div class=\"archive-grid\">");
            for record in found {
                body.push_str(&row(record, "h2"));
            }
            body.push_str("</div>");
            pages.insert(path, Page::new(value, &desc, body));
        }
        listing.push_str("</ul>");
        if taxonomy == "topics" || !rows.iter().all(|r| r.meta.series.is_empty()) {
            pages.insert(format!("/{taxonomy}/"), Page::new(label, &desc, listing));
        }
    }
    pages
}
pub fn search() -> Page {
    let desc = "Find articles, projects, publications, experiments and topics.";
    let body = format!(
        r#"{}<form class="search-form" action="/search/" method="get"><label>Search the archive <input type="search" name="q" maxlength="160" placeholder="Try signal processing or networking"></label><button>Search</button><div class="filters"><label>Collection<select name="kind"><option value="">All collections</option><option value="articles">Articles</option><option value="projects">Projects</option><option value="research">Research</option><option value="lab">Lab</option><option value="topics">Topics</option></select></label><label>Topic<select name="topic"><option value="">All topics</option></select></label><label>Type or category<select name="label"><option value="">All types</option></select></label><label>Sort<select name="sort"><option value="">Relevance</option><option value="date">Newest first</option></select></label></div></form><noscript><p>Search requires WebAssembly and scripting. Browse the <a href="/topics/">topic directory</a>.</p></noscript><p id="search-status" role="status"></p><div id="results" class="search-results"></div>"#,
        page_header("Discovery", "Search", desc)
    );
    let mut page = Page::new("Search", desc, body);
    page.noindex = true;
    page
}
