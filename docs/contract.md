# Contract v1

The request is a JSON object with `schema: 1`, `mode`, `subject` and `reference`. Each dataset has a source descriptor and features. See fixtures/exact.json. Each geometry follows the coordinate structure of GeoJSON (not a FeatureCollection envelope); longitude, latitude, precisely two coordinates. Feature IDs are unique within each snapshot. Dataset source includes name, kind, version and provenance. Observed data also requires acquisition time, method version and georeferencing description. No implicit CRS or inference from a display tile.

| Mode | Subject | Reference |
|---|---|---|
| cartographic_to_cadastral | building footprint | cadastral building footprint |
| observed_to_cadastral | roof outline or footprint observation | cadastral building footprint |
| cartographic_to_cartographic | building footprint | other cartographic snapshot |

The caller must supply correct object roles; parcel, fragment and building part are excluded. The core cannot authenticate source metadata or prove that a polygon actually represents a building. An ML roof is not necessarily a wall footprint; high IoU is geometric evidence only. No cadastral numbers are assigned.

Output lists all subjects sorted by ID, per-subject ranked candidates with top 10 results, total candidate count, approximate square-metre areas and coverage ratios. Reference source and subject source are separately retained. Invalid reference topology is explicit; strong results are suppressed when evaluation is incomplete. An empty loaded reference or no geometric intersection is never an EGRN registration conclusion.

Coordinates limited to latitude ±85°, longitude ±180°, per-object span ≤0.1° on each axis. Antimeridian-crossing and large objects are rejected, not supported. Max 3,000 vertices per geometry, 2 million vertices per request, 4,000 subjects, 10,000 references, 100 nearby candidates per subject, 100,000 overlay evaluations. CLI reads at most 32 MiB. No global projected area guarantee or arbitrary CRS support.

Policy v1 uses local equirectangular approximation, shared origin for each pair. The ratio is affine-area invariant within that model; square-metre areas are approximate. Geometry clipping uses geo BooleanOps and topology validation, not custom intersection arithmetic. Numerical tolerance tested on synthetic fixtures; independent GEOS parity and real dataset benchmarks remain required.

## Group request v1
`{schema:1,left:Dataset,right:Dataset}`; both source kinds must be cartographic and names must differ. Each side is bounded by the subject limit (4,000 features); the total vertex limit and per-direction overlay budget apply in each direction. A pair requires a unique strong claim in both directions after ambiguity and competing-claim checks. Output partitions all IDs of each source into pairs or unpaired entries, keeps both directional scores and evidence, and never produces fused geometry. Source-local IDs refer to the unchanged original inputs. Even a pair is not proof of identity. Observed-to-cadastral comparison remains a separate operation.

### WASM transport
The same request/report schemas are used as the native CLI. `compare_json` and `group_json` return serialized JSON or throw a JavaScript Error. `kernel_version` returns the crate version. The SDK provides compile-time source-kind constraints, not external metadata authentication. WASM is a synchronous bounded operation: use a dedicated Worker to avoid blocking UI; terminating the Worker is the cancellation mechanism. The wrapper does not retain data across calls and does not provide legal conclusions.
