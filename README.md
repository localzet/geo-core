# Localzet Geo Core

Portable, deterministic Rust geospatial matching kernel. Geometry evidence only; never automatic cadastral registration or legal conclusions. Separate cadastral, cartographic, and observed/ML inputs.

## First vertical slice (0.1.0 development)

- Rust library and JSON CLI; no HTTP/database/network in the core.
- Explicit two-snapshot comparison modes; roof-to-cadastre uses original cadastral polygons, never a fused cartographic baseline.
- WGS84 2D Polygon/MultiPolygon, local affine projection for approximate metric areas, true intersection, IoU and coverage in both directions. Holes respected; invalid topology rejected rather than silently repaired.
- R-tree candidate index, stable order, ambiguity and cross-subject competing-claim downgrade. Strict feature/vertex/overlay budgets; no candidate does not establish missing registration.
- Source/version/provenance retained in report, source-local IDs only. Observation acquisition/method/georeferencing metadata required; values are supplied by caller, not authenticated.
- Thresholds inherited from the stand: strong IoU ≥ 0.75, ambiguity if multiple candidates have IoU ≥ 0.2 or subject coverage ≥ 0.25. Policy `local-footprint-v1`. Deliberate differences: strict topology validation, incomplete references cannot give definitive negatives, weak competing claims block strong matches.

```sh
cargo test --workspace
cargo run -p localzet-geo-cli -- compare < fixtures/exact.json
```

See [contract](docs/contract.md) and [roadmap](docs/roadmap.md). This is an experimental kernel, not a released package; no measured performance claim or legal conclusion.

License selection pending maintainer confirmation before open-source distribution. Suggested MIT OR Apache-2.0; do not publish to crates.io yet.

## Reproducibility and parity
Rust 1.100.1 and Cargo.lock are pinned from the successful initial CI. The golden corpus compares the CLI with the exact original stand commit and independent GEOS via Shapely (test-only dependency). See `fixtures/parity-v1.json` and `docs/parity.md`. This is a finite synthetic regression corpus, not proof of arbitrary numerical parity.

## Explicit cartographic grouping
`cargo run --locked -p localzet-geo-cli -- group < fixtures/group-exact.json` compares two cartographic providers in both directions. Only reciprocal unique strong candidates are paired. Unpaired, invalid, excluded and limited objects remain visible. No polygon is unioned, selected as a canonical contour, or assigned a cadastral number. ML/cadastral inputs cannot enter this operation. Both directed evidence lists are preserved.

## WASM and TypeScript SDK
The `localzet-geo-wasm` crate exports `compare_json`, `group_json`, and `kernel_version`. The TypeScript SDK accepts initialized WASM bindings and exposes the same typed operations; it contains no geometry implementation. CI builds Node and web targets, checks the full synthetic parity corpus against native CLI and runs a real Chromium smoke test. Use a Worker for nontrivial workloads: the module is synchronous and is not a network service. Invalid requests throw, not silent empty reports. Browser input is capped at 32 MiB; WASM also applies the kernel's geometry budgets. Build artifacts are experimental and not published as npm packages.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release -p localzet-geo-wasm --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.105 --locked
wasm-bindgen --target web --out-dir wasm-web --out-name geo_wasm target/wasm32-unknown-unknown/release/localzet_geo_wasm.wasm
npm --prefix sdk/ts ci
npm --prefix sdk/ts run build
```

WASM bootstrap CI 48037587604: 20 native/WASM parity cases and real Chromium passed. Cargo.lock and SDK package-lock.json are captured from this run. The pinned wasm-bindgen-cli 0.2.105 installer reports a yanked transitive build-tool dependency and future-incompatibility warnings in its own dependency tree; these are not claimed resolved. Re-evaluate the CLI pin before public distribution. Native kernel and generated WASM package are separate from that installer.
