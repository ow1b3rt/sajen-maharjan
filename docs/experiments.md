# WebAssembly experiments

Each file under `kernels/` is compiled independently with Rust's wasm32-unknown-unknown target. Release kernels have LTO, stripped symbols, abort-on-panic and a 2 MiB memory ceiling. Current modules import no host callbacks. Implement with scalar arguments or fixed buffers and reject invalid lengths and ranges.

| Module | Exports and bounds |
|---|---|
| Fourier | sample(x, terms, waveform) and rms_error(terms, waveform), finite x, 1–64 odd harmonics, square (0) or triangle (1) |
| Wireframe | project(vertex, axis, yaw, pitch, distance, mode), 8 vertices, projected x and y plus camera depth, distance 3–12, perspective (0) or orthographic (1) |
| Entropy | input(), analyze(length), count(byte), up to 16,384 bytes |
| Compression | input(), output(), compress(length, format), run pairs (0) or mixed blocks (1), up to 16,384 bytes, worst case 32,768 encoded bytes |
| Search | query_ptr(), record_ptr(), rank(query_length, record_length), 1,024-byte query and 65,536-byte record buffer |

An instance owns its linear memory. JavaScript fills a view over an exported input buffer before a synchronous call. Rust checks ranges first. The compression kernel verifies decoded bytes before returning size. Both formats share the output buffer, so the browser copies the hex preview before calling the next encoder. Search transfers lowercased fields with NUL separators and uses U+001F between multi-valued fields. The four lab modules start only after a Run action. Inputs and outputs stay in the page.

To add a workbench, add its Rust file and tests, register the module in `src/content.rs`, add accessible fields in `src/render.rs`, add a browser adapter in `assets/site.js`, and create a Lab record. Render an equivalent description for plots and report errors through status text. Revisit worker execution before adding large input limits or expensive algorithms.
