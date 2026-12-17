# Sajen Maharjan · Engineering archive

A native Rust static publisher with standalone WASM kernels for archive search, Fourier synthesis, byte entropy, 3D projection and run-length compression.

## Local use

Requirements are Rustup, Python 3 for preview, and Node.js for browser verification. Rustup reads the pinned toolchain and WASM target from the repository. On Windows, Cargo also needs the MSVC linker and Windows SDK. To keep large caches on G:, set the paths before invoking Rustup or npm.

```powershell
Set-Location G:/sajen-maharjan
$env:RUSTUP_HOME = 'G:/sajen-toolchain/rustup'
$env:CARGO_HOME = 'G:/sajen-toolchain/cargo'
$env:npm_config_cache = 'G:/sajen-toolchain/npm'
cargo run --locked -- build
python scripts/preview.py
```

Open http://127.0.0.1:4368. Set `PORT` to change the local port. The production build uses `cargo run --release --locked -- build` and writes to `dist/`.

```text
cargo run --locked -- new article example-slug
cargo run --locked -- new project example-project
cargo run --locked -- new paper example-paper
cargo run --locked -- new experiment example-experiment
cargo run --locked -- validate
cargo run --locked -- check-links
cargo run --locked -- preview
```

## Project guides

- [Architecture and decisions](docs/architecture.md)
- [Design system](docs/design.md)
- [Content authoring](docs/authoring.md)
- [Experiment interfaces](docs/experiments.md)
- [Verification ledger and pending materials](docs/verification.md)
- [Testing and measurements](docs/testing.md)
- [Nginx and Cloudflare deployment](docs/deployment.md)

The source CV was used to produce a public, printable CV at `/cv/`. The original CV stays outside the repository. Configure professional email through `PUBLIC_CONTACT_EMAIL` only when approved for public use.
