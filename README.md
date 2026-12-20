# OmniMorph

Privacy-first, local-first universal file and image converter. Planned in Gemini from research on 20 famous open-source converter repositories, built phase by phase in Rust.

## Status

Phase 1, the kernel, is done and verified. The rest is blueprint, not built yet. See [BUILD_STATE.md](BUILD_STATE.md) for the honest state of every phase.

## What exists now

`crates/core-catalog` is the single source of truth for the whole product:

- Tool registry with 280 tools, including the pairwise image, audio and video conversion matrices
- MIME and format map with aliases and modalities
- Dijkstra format graph that synthesises multi-hop conversion paths, for example drawio to pdf to docx
- Tri-plane cost router that decides browser WASM, local daemon or server worker execution, with security verdicts taking precedence
- Preset profiles
- TypeScript codegen that emits the web catalog from the Rust registry

## Run it

```bash
cargo test --workspace --all-features
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p core-catalog --bin omnimorph-codegen -- apps/web/src/lib/catalog.gen.ts
```

The codegen command regenerates `apps/web/src/lib/catalog.gen.ts` with all 280 tools.

## Roadmap

1. Kernel: core-catalog registry, format graph, cost router. Done.
2. Security guard: file sanitising, zip bomb and SSRF protection.
3. WASM codecs: image conversion in the browser, no uploads.
4. Python workers: heavy PDF, office, OCR and AI jobs.
5. Web app, API and SDKs.
6. Deployment and end-to-end verification.

## License

MIT
