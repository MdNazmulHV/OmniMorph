# BUILD_STATE

Last updated: 2026-12-23

## Phase 1: The Kernel - DONE, verified

- crates/core-catalog: 280-tool registry, MIME map, Dijkstra format
  graph, tri-plane cost router, presets, TypeScript codegen.
- Extracted from the Gemini OmniMorph chat on 2026-12-18, compile
  fixes applied and recorded in git history.

## Phase 2: Security guard - DONE, verified 2026-12-23

- crates/security-guard: magic-byte sniffing for png, jpg, gif, webp,
  bmp, pdf, zip, mp3, mp4, wav, gz; extension mismatch rejection;
  100 MB default size cap; zip entry count, uncompressed size and
  compression ratio limits parsed from the central directory;
  path traversal rejection; SSRF URL checks blocking loopback,
  private, link-local, CGNAT and metadata addresses.
- 4 unit tests pass. CLI rejects a PNG renamed to .jpg, verified live.

## Phase 3: Image codecs - DONE for five formats, verified 2026-12-23

- crates/image-engine on the image crate: PNG, JPEG, WebP, GIF, BMP
  decode and encode, JPEG quality, max-dimension resize, 100 megapixel
  pixel-bomb cap. WebP encode is lossless in this engine.
- 3 unit tests pass, including round-trip decode of every output.
- Browser conversion uses Canvas today. A WASM build of the Rust
  engine is not done yet.

## Phase 4: Python workers - NOT STARTED

Blueprint only. No PDF, office, OCR or AI worker code yet. Those
catalog tools are planned, not working.

## Phase 5: Web app - DONE, API and SDKs NOT STARTED

- apps/web: static converter, drag-drop batch PNG/JPG/WebP with
  quality and resize, per-file errors, before and after sizes.
- Catalog section reads catalog.json generated from the Rust
  registry: 280 tools, 7 live, 1 partial, 272 planned, labelled
  honestly per tool with search and filters.
- No API, gateway or SDK code yet.

## Phase 6: Deployment and E2E - PARTIAL

- GitHub Actions CI workflow is written locally at
  .github/workflows/ci.yml but not pushed yet: the GitHub integration
  lacks workflows permission (403). It runs fmt, test, clippy with
  warnings denied, release build, CLI smoke test, web checks.
- Web app deployed on Vercel from apps/web, production READY
  2026-12-23 at https://omnimorph.vercel.app/
- Verified locally 2026-12-23: cargo test 11 passed, clippy clean,
  release binary 2.5 MB, PNG to JPG 127006 to 6651 bytes at quality
  80, PNG to WebP resized 160x120, JPG back to PNG, plan paths for
  png to webp and drawio to docx.
- Web conversion is syntax and unit checked and served over HTTP;
  a live in-browser conversion pass is still owed.

## Source notes

- Architecture and master prompt were planned in Gemini, as intended.
- The MBSTU account chat "Start phrase one." could not be audited
  because it is too large to load in Gemini. If it is exported later,
  reconcile it against this state before claiming any phase is done.
- Neon in the Gemini spec meant ARM NEON SIMD and the Gemini Neon
  model, not a Neon Postgres database. No database is used.
