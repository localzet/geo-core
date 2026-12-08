# Roadmap

1. First slice: typed source-separated pair matching, bounded geometry validation and index, JSON CLI, synthetic tests.
2. Freeze cross-language golden fixtures from the cadastre stand; compare against original JS and GEOS/PostGIS, with explicit policy divergences. Add reciprocal unique cartographic grouping as a separate optional operation, never implicit in observed-to-cadastral comparison.
3. Add WASM and typed TS adapter sharing the same core, and benchmarks on real permitted data with latency/RSS. Pin dependencies/lockfile and cross-platform CI before distribution.
4. Only after parity: optional PHP service/CLI integration and PostGIS persistence; explicit manual decisions outside core.
5. Evaluate the roof-detection MVP separately against raw cadastral data, preserve image date and georeferencing, validate roof vs wall footprint semantics.

No integration changes in cadastre-map or the MVP at this stage. The first stand remains RC4; its live NSPD acceptance is independently blocked.
