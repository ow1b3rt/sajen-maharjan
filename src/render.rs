use latex2mathml::{DisplayStyle, latex_to_mathml};
use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html,
};
use std::{collections::BTreeMap, sync::LazyLock};
use syntect::{
    easy::HighlightLines, highlighting::ThemeSet, parsing::SyntaxSet, util::LinesWithEndings,
};

use crate::content::{safe_url, slug};

pub fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
pub fn href(url: &str, label: &str) -> String {
    format!("<a href=\"{}\">{}</a>", esc(url), esc(label))
}
fn raw(value: String) -> Event<'static> {
    Event::Html(CowStr::from(value))
}
const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_MATH);

pub struct Document {
    pub html: String,
    pub toc: Vec<(String, String, HeadingLevel)>,
    pub plain: String,
}
pub fn document(source: &str) -> Document {
    let mut events = Parser::new_ext(source, OPTIONS).peekable();
    let mut out = Vec::new();
    let mut toc = Vec::new();
    let mut plain = String::new();
    let mut headings = BTreeMap::new();
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                let mut parts = Vec::new();
                let mut label = String::new();
                for inner in events.by_ref() {
                    if matches!(inner, Event::End(TagEnd::Heading(_))) {
                        break;
                    }
                    if let Event::Text(t) | Event::Code(t) = &inner {
                        label.push_str(t);
                    }
                    parts.push(clean(inner));
                }
                let base = format!("section-{}", slug(&label));
                let count = headings.entry(base.clone()).or_insert(0);
                *count += 1;
                let id = if *count == 1 {
                    base
                } else {
                    format!("{base}-{count}")
                };
                let level = if level == HeadingLevel::H1 {
                    HeadingLevel::H2
                } else {
                    level
                };
                out.push(raw(format!("<{level} id=\"{id}\">")));
                out.extend(parts);
                out.push(raw(format!("</{level}>")));
                plain.push_str(&format!(" {label}"));
                toc.push((id, label, level));
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let mut lines = String::new();
                for inner in events.by_ref() {
                    match inner {
                        Event::Text(t) => lines.push_str(&t),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info,
                    CodeBlockKind::Indented => "".into(),
                };
                out.push(raw(code(&info, &lines)));
                plain.push_str(&format!(" {lines}"));
            }
            Event::Start(Tag::Paragraph) if matches!(events.peek(),Some(Event::Text(t)) if t.starts_with("{{lab:")&&t.ends_with("}}")) =>
            {
                if let Some(Event::Text(t)) = events.next() {
                    let id = &t[6..t.len() - 2];
                    if crate::content::MODULES.contains(&id) {
                        out.push(raw(experiment(id)));
                    }
                }
                if matches!(events.peek(), Some(Event::End(TagEnd::Paragraph))) {
                    events.next();
                }
            }
            Event::Start(Tag::Table(_)) => {
                out.push(raw("<div class=\"table-scroll\" role=\"region\" aria-label=\"Scrollable table\" tabindex=\"0\">".into()));
                out.push(clean(event));
            }
            Event::End(TagEnd::Table) => {
                out.push(clean(event));
                out.push(raw("</div>".into()));
            }
            Event::Text(ref t) | Event::Code(ref t) => {
                plain.push(' ');
                plain.push_str(t);
                out.push(clean(event));
            }
            _ => out.push(clean(event)),
        }
    }
    let mut rendered = String::new();
    html::push_html(&mut rendered, out.into_iter());
    // Keep Markdown table alignment compatible with the site's external stylesheet.
    let rendered = rendered
        .replace(" style=\"text-align: left\"", " class=\"align-left\"")
        .replace(" style=\"text-align: center\"", " class=\"align-center\"")
        .replace(" style=\"text-align: right\"", " class=\"align-right\"");
    Document {
        html: rendered,
        toc,
        plain,
    }
}

fn clean(event: Event<'_>) -> Event<'static> {
    match event {
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t.into_static()),
        Event::InlineMath(t) => raw(math(&t, DisplayStyle::Inline)),
        Event::DisplayMath(t) => raw(format!(
            "<span class=\"display-math\">{}</span>",
            math(&t, DisplayStyle::Block)
        )),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Link {
            link_type,
            dest_url: destination(dest_url),
            title: title.into_static(),
            id: id.into_static(),
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Image {
            link_type,
            dest_url: destination(dest_url),
            title: title.into_static(),
            id: id.into_static(),
        }),
        event => event.into_static(),
    }
}
fn math(source: &str, style: DisplayStyle) -> String {
    if let Ok(markup) = latex_to_mathml(source, style) {
        let markup = markup
            .replace("><</mo>", ">&lt;</mo>")
            .replace(">&</mo>", ">&amp;</mo>");
        if markup.split('<').skip(1).all(math_tag) {
            return markup;
        }
    }
    format!("<code>{}</code>", esc(source))
}

fn math_tag(fragment: &str) -> bool {
    const TAGS: &[&str] = &[
        "math",
        "mi",
        "mn",
        "mo",
        "mrow",
        "mtext",
        "mstyle",
        "msup",
        "msub",
        "msubsup",
        "mfrac",
        "msqrt",
        "mroot",
        "mover",
        "munder",
        "munderover",
        "mspace",
        "mtable",
        "mtr",
        "mtd",
    ];
    const ATTRS: &[&str] = &[
        "xmlns",
        "display",
        "mathvariant",
        "stretchy",
        "form",
        "minsize",
        "maxsize",
        "width",
        "displaystyle",
        "linethickness",
        "accent",
        "columnalign",
    ];
    let Some((tag, _)) = fragment.split_once('>') else {
        return false;
    };
    let tag = tag.trim_start_matches('/').trim_end_matches('/');
    let name_end = tag.find(char::is_whitespace).unwrap_or(tag.len());
    if !TAGS.contains(&&tag[..name_end]) {
        return false;
    }
    let mut attributes = tag[name_end..].trim_start();
    while !attributes.is_empty() {
        let Some((name, value)) = attributes.split_once("=\"") else {
            return false;
        };
        let Some((value, rest)) = value.split_once('"') else {
            return false;
        };
        if !ATTRS.contains(&name)
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b" .:/-%".contains(&byte))
            || (!rest.is_empty() && !rest.starts_with(char::is_whitespace))
        {
            return false;
        }
        attributes = rest.trim_start();
    }
    true
}

fn destination(url: CowStr<'_>) -> CowStr<'static> {
    if safe_url(&url) {
        url.into_static()
    } else {
        "#".into()
    }
}
static SYNTAX: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
static THEMES: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);

fn code(info: &str, listing: &str) -> String {
    let mut args = info.split_whitespace();
    let language = args.next().unwrap_or("text");
    let options: BTreeMap<_, _> = args.filter_map(|arg| arg.split_once('=')).collect();
    if language == "hex" {
        return hex_listing(listing);
    }
    if language == "figure" {
        let mut fields = listing.lines();
        let source = fields.next().unwrap_or("").trim();
        let alt = fields.next().unwrap_or("").trim();
        let caption = fields.collect::<Vec<_>>().join(" ");
        if safe_url(source) && source.starts_with('/') && !alt.is_empty() {
            return format!(
                "<figure class=\"technical-figure\"><img src=\"{}\" alt=\"{}\" loading=\"lazy\"><figcaption>{}</figcaption></figure>",
                esc(source),
                esc(alt),
                esc(&caption)
            );
        }
    }
    let annotation = match language {
        "hypothesis" => "Hypothesis",
        "observation" => "Observation",
        "methodology" => "Methodology",
        "environment" => "Test environment",
        "limitations" => "Limitations",
        "definition" => "Definition",
        "theorem" => "Theorem",
        "proof" => "Proof",
        "spoiler" => "Reveal spoiler",
        _ => "",
    };
    if !annotation.is_empty() {
        let content = esc(listing.trim());
        return if language == "spoiler" {
            format!(
                "<details class=\"technical-note\"><summary>{annotation}</summary><p>{content}</p></details>"
            )
        } else {
            format!(
                "<aside class=\"technical-note\" aria-label=\"{annotation}\"><strong>{annotation}</strong><p>{content}</p></aside>"
            )
        };
    }
    let syntax = SYNTAX
        .find_syntax_by_token(language)
        .unwrap_or_else(|| SYNTAX.find_syntax_plain_text());
    let mut highlighter = HighlightLines::new(syntax, &THEMES.themes["base16-ocean.dark"]);
    let mut output = String::new();
    let mark = options
        .get("highlight")
        .copied()
        .unwrap_or("")
        .split(',')
        .collect::<Vec<_>>();
    let count = listing.lines().count();
    let filename = options
        .get("file")
        .map(|x| format!(" · {}", esc(x)))
        .unwrap_or_default();
    if count > 24 {
        output.push_str(&format!(
            "<details class=\"long-code\"><summary>Show {count}-line listing</summary>"
        ));
    }
    output.push_str(&format!("<div class=\"listing\"><div class=\"listing-bar\"><span>{}{filename}</span><button type=\"button\" class=\"copy\" hidden>Copy code</button></div><pre tabindex=\"0\"><code>",esc(language)));
    for (i, line) in LinesWithEndings::from(listing).enumerate() {
        let number = (i + 1).to_string();
        let highlight = if mark.contains(&number.as_str()) {
            " marked"
        } else {
            ""
        };
        let text = highlighter
            .highlight_line(line, &SYNTAX)
            .map(|regions| {
                regions
                    .iter()
                    .map(|(style, part)| {
                        let f = style.foreground;
                        let class = if f.r > f.g.saturating_add(16) {
                            "tok-warm"
                        } else if f.g > f.r.saturating_add(20) {
                            "tok-green"
                        } else {
                            "tok-neutral"
                        };
                        format!(
                            "<span class=\"{class}\">{}</span>",
                            esc(part.trim_end_matches('\n'))
                        )
                    })
                    .collect::<String>()
            })
            .unwrap_or_else(|_| esc(line.trim_end_matches('\n')));
        output.push_str(&format!(
            "<span class=\"code-line{highlight}\" data-line=\"{number}\">{text}</span>"
        ));
    }
    output.push_str("</code></pre><span class=\"copy-status\" role=\"status\"></span></div>");
    if count > 24 {
        output.push_str("</details>");
    }
    output
}

fn hex_listing(input: &str) -> String {
    let bytes = input
        .split_whitespace()
        .map(|n| u8::from_str_radix(n, 16))
        .collect::<Result<Vec<_>, _>>();
    let Ok(bytes) = bytes else {
        return format!("<pre><code>{}</code></pre>", esc(input));
    };
    let mut result = String::from(
        "<div class=\"table-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"Hexadecimal byte listing\"><table><thead><tr><th scope=\"col\">Offset</th><th scope=\"col\">Bytes</th><th scope=\"col\">ASCII</th></tr></thead><tbody>",
    );
    for (i, chunk) in bytes.chunks(16).enumerate() {
        let hex = chunk
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(" ");
        let ascii: String = chunk
            .iter()
            .map(|b| {
                if b.is_ascii_graphic() || *b == b' ' {
                    *b as char
                } else {
                    '.'
                }
            })
            .collect();
        result.push_str(&format!("<tr><th scope=\"row\"><code>{:08x}</code></th><td><code>{hex}</code></td><td><code>{}</code></td></tr>",i*16,esc(&ascii)));
    }
    result.push_str("</tbody></table></div>");
    result
}
pub fn experiment(id: &str) -> String {
    let controls = match id {
        "fourier" => {
            r#"<div class="lab-controls"><label>Waveform<select name="waveform"><option value="0">Square wave</option><option value="1">Triangle wave</option></select></label><label>Odd harmonics<input type="range" name="terms" min="1" max="64" value="8"></label></div>"#
        }
        "entropy" => {
            r#"<label>Sample text<select name="preset"><option value="">Custom text</option><option value="runs">Grouped A and B</option><option value="alternating">Alternating A and B</option><option value="nepali">Nepali text</option></select></label><label>Text to analyze<textarea name="text" rows="4" maxlength="4096">banana bandana</textarea></label>"#
        }
        "wireframe" => {
            r#"<div class="lab-controls"><label>Projection<select name="projection"><option value="0">Perspective</option><option value="1">Orthographic</option></select></label><label>Camera distance<input type="range" name="distance" min="3" max="12" step="0.1" value="4.5"></label><label>Yaw<input type="range" name="yaw" min="-180" max="180" value="34"></label><label>Pitch<input type="range" name="pitch" min="-85" max="85" value="25"></label></div>"#
        }
        "compression" => {
            r#"<label>Sample text<select name="preset"><option value="">Custom text</option><option value="runs">Grouped A and B</option><option value="alternating">Alternating A and B</option><option value="nepali">Nepali text</option></select></label><label>Text to compress<textarea name="text" rows="4" maxlength="4096">AAAAABBBBBBBBBBBBCCCCC</textarea></label>"#
        }
        _ => return String::new(),
    };
    format!(
        r#"<section class="experiment" data-experiment="{id}" aria-label="Interactive workbench"><div class="workbench-bar"><span>INTERACTIVE WORKBENCH</span><button type="button" class="run">Run experiment</button></div><noscript><p>Interactive controls require browser scripting and WebAssembly.</p></noscript><fieldset disabled><legend>Experiment input</legend>{controls}</fieldset><div class="plot" hidden></div><p class="lab-status" role="status">Ready to load the local WebAssembly module.</p></section>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_math_headings_and_escapes_html() {
        let doc = document(
            "## Test\n\n## Test\n\n$x^2$\n\n<script>alert(1)</script>\n\n[bad](javascript:alert%281%29)",
        );
        assert!(doc.html.contains("section-test-2"));
        assert!(doc.html.contains("<math"));
        assert!(!doc.html.contains("<script"));
        assert!(!doc.html.contains("href=\"javascript"));
        assert!(document("$x < y$").html.contains("&lt;"));
        assert!(!math_tag("mtext onclick=\"value\">"));
        assert!(!math_tag("script>"));
        assert!(
            document("| Value |\n| ---: |\n| 1 |")
                .html
                .contains("class=\"align-right\"")
        );
    }
}
