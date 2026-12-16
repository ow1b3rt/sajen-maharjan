# Testing and release verification

Use the same checkout and locked dependencies for production builds and tests.

```text
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python scripts/test-kernels.py
cargo run --locked -- validate
cargo run --release --locked -- build
cargo run --locked -- check-links
cargo audit
npm ci --ignore-scripts
npm audit --audit-level high
npx playwright install chromium
```

Start `python scripts/preview.py` in a separate terminal and run `npm test` and `npm run measure`. Set `BROWSER_PATH` to reuse an installed Chromium browser or `TEST_ORIGIN` to verify another environment. Tests save screenshots and the measurement script saves JSON under `.qa/`.

## Browser checks

The browser suite exercises direct URLs, navigation and keyboard focus, 360–1920 px reflow, reading without JavaScript, printing, code copy, citation downloads, all four WASM experiments, WASM failure and retry, filter URLs and draft isolation. axe scans representative home, projects, article, research, search and workbench states against WCAG 2.2 AA tags. Automated scans and keyboard checks provide partial accessibility evidence.

## Budgets

The initial homepage budget is 150 KiB transferred uncompressed, with no WASM requests. Target 25 KiB per WASM kernel, 250 KiB compressed for search data, and under 100 ms for a warm local query. All current modules use a 2 MiB maximum linear memory. Deployment targets p75 LCP ≤ 2.5 s, CLS ≤ 0.1 and INP ≤ 200 ms once field monitoring is available.

## Verification recorded 2026-12-16

| Check | Result |
|---|---|
| Formatting and Clippy | Passed with warnings denied for repository code |
| Native tests | 3 publisher tests and 5 kernel tests passed |
| Release and links | 62 HTML pages and 5 WASM kernels generated. Internal routes and cross-page anchors passed. |
| Browser | 6 Playwright journeys passed in desktop Edge with responsive viewports. The tested states had zero axe violations. |
| Private CV scan | The generated text output contained neither of the two extracted private contact strings. |
| Dependency checks | npm audit reported zero vulnerabilities. Cargo audit reported no vulnerability and one unmaintained dependency, bincode 1.3.3, used by Syntect to load bundled syntax data at build time. |
| Lighthouse 13.7.0 | Simulated mobile throttling in local Headless Chrome 159. Tested homepage scored 100 for performance, accessibility, best practices and SEO. FCP 905 ms, LCP 1,505 ms, CLS 0, TBT 0 ms and 120 KiB transferred. |

Unthrottled loopback timing in Edge measured 268 ms homepage FCP/LCP and 122,339 bytes transferred, without WASM initialization. The Fourier module initialized in 1.4 ms and showed its first result in 66 ms including automation. Search WASM initialized in 1.3 ms. A subsequent query took 36 ms including simulated typing and submission. The search page measured CLS 0.038. These are single lab runs and the scripted interaction durations are separate from INP. Fourier and search began with approximately 1.06 MiB and 1.13 MiB of linear memory respectively.

| WASM module | Raw bytes | gzip bytes |
|---|---:|---:|
| Fourier | 7,776 | 3,389 |
| Entropy | 874 | 634 |
| Wireframe | 8,955 | 3,629 |
| Compression | 15,497 | 6,486 |
| Search | 21,470 | 8,853 |

The search index is 21,738 bytes raw and 6,269 bytes with gzip. Raw browser JavaScript is 14,068 bytes. Lighthouse and Edge preview used uncompressed delivery.

### Visual QA

Inspected the home page at 360, 390, 768, 1024, 1440 and 1920 px plus the mobile article, mobile search results, mobile entropy panel, desktop article and tablet Fourier panel. Corrected the wordmark's accessible name and spacing of compact footer links. Rechecked at the same widths. Home navigation, the two-column desktop grid, the narrow reading column, SVG plots and the mobile table fit their tested containers.

Subjective rubric score: 90/100. Hierarchy 14/15, typography 9/10, composition 9/10, consistency 9/10, responsiveness 9/10, accessibility 13/15, interaction 9/10, performance 9/10, completeness 9/10. Limited editorial volume and single-engine local verification reduce breadth.

## Release limits

Local preview uses the production output and CSP with a Python static server. Real-user INP, screen reader sessions, physical mobile devices, cross-engine browsers and production CDN / TLS / Brotli behavior remain unverified. The repository includes CI configuration for Linux. The GitHub workflow has not been run remotely.

## Lab update verification

The release build, Clippy, three publisher tests, seven native kernel tests and all six browser journeys passed. The updated lab journey covers both waveform and projection modes, entropy presets, both encoders and the expanded byte listing. Active workbenches were checked for horizontal page overflow from 360 to 1920 px. The desktop and mobile screenshots informed two changes: a tighter wireframe viewport and wrapping for encoded bytes.
