# Authoring guide

Use Markdown and TOML frontmatter delimited by lines of three plus signs. The filename is the stable slug. The new-entry commands write into the Git-ignored `drafts/` directory. When a record is ready for public review, move it into the corresponding `content/` directory and set the status to published, ongoing or archived for an article, or documented, active, prototype, experimental, research or archived for other records. Dates use YYYY-MM-DD.

```sh
cargo run --locked -- new article my-article
cargo run --locked -- new project my-project
cargo run --locked -- new paper my-paper
```

| Draft and destination | What to fill in before publishing |
|---|---|
| `drafts/articles/` → `content/articles/` | Set `status = "published"` and add the publication `date`. |
| `drafts/projects/` → `content/projects/` | Set `status = "documented"` or `"active"` and describe your role and the result. |
| `drafts/research/` → `content/research/` | Set `status = "documented"`, add `date` and `authors` in publication order, and include the venue and DOI or publisher URL when available. |

Replace the scaffold title and summary and write the Markdown body. After moving the file, run `cargo run --locked -- validate` and `cargo run --release --locked -- build`. Preview with `python scripts/preview.py`. Commit the ready Markdown and any public attachments, push to `main`, then run `bash scripts/deploy.sh` on the server. See the [deployment guide](deployment.md).

| Content | Metadata |
|---|---|
| Shared | title, summary, description, label, status, topics, tags, date, updated, featured, related, source |
| Article | authors, difficulty, series, order, cover, references, attachments, repo, dataset, disclosure, acknowledgements, license, canonical, revisions |
| Project | category, role, collaborators, technologies, repo, url, cover, recognition, media, attachments, references, related |
| Publication | authors in official order, venue, journal, volume, issue, first_page, last_page, date, updated, doi, url, pdf, repo, dataset, attachments, revisions |
| Experiment | module, label, topics, related, attachments |

Use related keys of the form `projects/slug` without slashes at the boundaries. URLs accept HTTPS and root-relative archive links. Place reviewed public assets in `public/downloads/` or `assets/`. Everything in those trees is copied into the public output, so keep private draft attachments elsewhere. A heading gets an ID prefixed by `section-`. Markdown supports reference links, footnotes, tables, blockquotes, images and native MathML from dollar-delimited equations. SVG diagrams can be linked as regular images with meaningful alternative text.

Code fences accept a language, `file=example.rs` and `highlight=3,4`. Use `asm` for instruction listings or `text` for terminal transcripts. A `hex` fence takes space-separated byte pairs and renders byte offsets and ASCII. Use Markdown headings and tables for methodology, packet fields, experiment conditions, results and limitations. Label sample data and identify byte order explicitly when relevant. The workbench shortcode is `{{lab:fourier}}`, alone on its own line. See the renderer in `src/render.rs`.

A `figure` fence takes a root-relative asset URL, alternative text and a caption on separate lines. The `hypothesis`, `observation`, `methodology`, `environment`, `limitations`, `definition`, `theorem`, `proof` and `spoiler` fences take plain text. They produce labeled callouts or a keyboard-accessible disclosure.

An investigation can use Research question, Scope, Prior work, Environment, Method, Observations, Results, Limitations, Reproduction and References. State who measured each result and under which conditions. For security records, include authorized scope, affected version, disclosure status, dates, mitigation and redactions. Withhold private data, operational exploit material and confidential customer details.

Run validation and a production build before review. `check-links` checks generated internal links and direct cross-page anchors. Recheck external references and publication revisions manually. Git history provides editorial revisions. The optional revisions list provides a public record. The build produces feeds and search data from public records only.
