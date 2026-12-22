# OmniMorph

Privacy-first, local-first file and image converter. Files never leave
your device. Planned in Gemini from research on 20 famous open-source
converter repositories, built in Rust.

## What works today

- **Web converter** in `apps/web`: drag and drop images, convert
  PNG, JPG and WebP in the browser with quality and resize, batch
  download. No uploads, no account, no build step.
- **CLI** in `crates/cli`: convert PNG, JPG, WebP, GIF and BMP
  locally, with JPEG quality and max-dimension resize.
- **Security guard** in `crates/security-guard`: magic-byte sniffing
  against the claimed extension, size caps, zip-bomb and path
  traversal limits, SSRF URL checks. Every CLI input passes it first.
- **Kernel** in `crates/core-catalog`: 280-tool registry, MIME map,
  Dijkstra format graph that synthesises multi-hop paths such as
  drawio to pdf to docx, tri-plane cost router, TypeScript codegen.

Honest scope: 7 of the 280 catalog tools run live in the web app,
1 is partial, 272 are registry entries with a planned path, not
working converters yet. The catalog section of the web app says this
plainly per tool. See [BUILD_STATE.md](BUILD_STATE.md).

## Run it

Web, any static server:

```bash
cd apps/web && python3 -m http.server 8000
```

CLI:

```bash
cargo build --release -p omnimorph-cli
./target/release/omnimorph convert photo.png photo.webp --quality 85
./target/release/omnimorph convert photo.jpg small.jpg --max-dimension 1200
./target/release/omnimorph inspect photo.png
./target/release/omnimorph plan drawio docx
./target/release/omnimorph catalog
```

Verify:

```bash
cargo fmt --all -- --check
cargo test --workspace --all-features
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p core-catalog --bin omnimorph-codegen -- apps/web/src/lib/catalog.gen.ts
python3 apps/web/tools/extract-catalog.py
```

## Roadmap

1. Kernel: registry, format graph, cost router. Done.
2. Security guard. Done.
3. Image codecs: Rust engine and browser Canvas. Done for
   PNG, JPG, WebP, GIF, BMP. WASM build of the Rust engine is next.
4. Python workers for heavy PDF, office, OCR and AI jobs. Not started.
5. Web app. Done as static app. API and SDKs not started.
6. Deployment and E2E verification. CI runs on every push.

## License

MIT
