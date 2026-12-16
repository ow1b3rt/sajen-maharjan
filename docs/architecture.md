# ADR 001 — Publishing and browser runtime

Accepted 2026-12-16. Maintainer: Sajen Maharjan.

Generate semantic documents with native Rust and compile search ranking and individual experiments to core WebAssembly.

| Option | Evaluation |
|---|---|
| Leptos | Shared Rust SSR and hydration fit interactive apps. Static routes are available. Hydration and routing dependencies add work to document pages. |
| Dioxus | Prerendering and WASM hydration are available. CLI, virtual DOM and cross-platform features add unnecessary responsibilities here. |
| Yew | Offers SSR and hydration. A static publication would still need its own content and export pipeline. |
| Sycamore | Supports fine-grained SSR and hydration. Integrating a smaller framework ecosystem would add a dependency to otherwise independent features. |
| Rust core WASM | Native generator and browser kernels share language and testing. Scalar and fixed-buffer ABIs keep payloads small. Browser DOM glue is explicit. |
| wasm-bindgen, wasm-pack and web-sys | Better fit for richer Rust DOM islands. Current browser API usage fits handwritten bindings. |
| C/C++ and Emscripten | Strong option for an SDL port. Emscripten adds another SDK and glue. Freestanding C removes that overhead but requires manual memory safety. |
| Zig and AssemblyScript | Both can build standalone kernels. They add a second language and toolchain here. |
| WASI and Component Model | Useful for hosted I/O and component composition. Neither is needed by the bounded browser arithmetic and ranking modules. |

HTML owns navigation, documents, metadata and print. CSS owns presentation. JavaScript owns browser APIs, DOM rendering and WASM loading. WASM owns plotting math, byte statistics, projection and ranking. Native Rust renders Markdown, syntax highlighting and MathML. Static Nginx deployment avoids a runtime service and credentials.

Git-based Markdown and TOML frontmatter make editorial changes reviewable. A browser or hybrid CMS can reuse schemas if editorial demand later justifies authentication and synchronization. Search requests a bounded text-and-metadata index only on the search route. Revisit sharding above 250 KiB compressed or 100 ms query time. Revisit SSR hydration if sustained interactive state becomes central to the site.

Use release LTO, size optimization, stripping, versioned URLs and on-demand module loading. Move future heavy kernels to workers if frame-budget measurements justify it. Release directories provide rollback and limit cache inconsistencies.

References: [Leptos](https://book.leptos.dev/ssr/), [Dioxus](https://dioxuslabs.com/learn/0.7/essentials/fullstack/static_site_generation/), [Yew](https://yew.rs/docs/advanced-topics/server-side-rendering), [Sycamore](https://sycamore.dev/book/introduction), [Rust WASM](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html), [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/book/commands/build.html), [wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/), [Emscripten](https://emscripten.org/docs/compiling/WebAssembly.html), [Zig](https://ziglang.org/documentation/master/#WebAssembly), [AssemblyScript](https://www.assemblyscript.org/introduction.html), [Component Model](https://component-model.bytecodealliance.org/).
