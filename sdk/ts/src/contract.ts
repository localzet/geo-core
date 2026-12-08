/** Transport contract v1. All geometries use WGS84 [longitude, latitude]. */
export type Position = [number, number];
export type Geometry =
  | { type: "Polygon"; coordinates: Position[][] }
  | { type: "MultiPolygon"; coordinates: Position[][][] };
export type SourceKind = "cadastral" | "cartographic" | "observed";
export type GeometryRole = "building_footprint" | "roof_outline" | "parcel" | "display_fragment" | "building_part";
export type Mode = "cartographic_to_cadastral" | "observed_to_cadastral" | "cartographic_to_cartographic";
export type Status = "unsupported" | "invalid_geometry" | "no_reference_loaded" | "incomplete_reference" | "no_overlap" | "weak_candidate" | "strong_candidate" | "ambiguous" | "limit";
export interface Observation { acquired_at: string; method_version: string; georeferencing: string }
interface SourceBase { name: string; version: string; provenance: string }
export type Source =
  | (SourceBase & {kind: "observed"; observation: Observation})
  | (SourceBase & {kind: "cadastral" | "cartographic"; observation?: never});
export interface Feature { id: string; role: GeometryRole; geometry: Geometry }
export interface Dataset { source: Source; features: Feature[] }
export type DatasetOf<K extends SourceKind> = Omit<Dataset, "source"> & { source: Extract<Source, {kind: K}> extends never ? SourceBase & {kind: K; observation?: never} : Extract<Source, {kind: K}> };
export type CompareRequest =
  | {schema: 1; mode: "cartographic_to_cadastral"; subject: DatasetOf<"cartographic">; reference: DatasetOf<"cadastral">}
  | {schema: 1; mode: "observed_to_cadastral"; subject: DatasetOf<"observed">; reference: DatasetOf<"cadastral">}
  | {schema: 1; mode: "cartographic_to_cartographic"; subject: DatasetOf<"cartographic">; reference: DatasetOf<"cartographic">};
export interface GroupRequest { schema: 1; left: DatasetOf<"cartographic">; right: DatasetOf<"cartographic"> }
export interface Metrics { iou: number; coverage_subject: number; coverage_reference: number; subject_area_m2_approx: number; reference_area_m2_approx: number; intersection_area_m2_approx: number }
export interface Candidate {reference_id: string; metrics: Metrics}
export interface Match {subject_id: string; role: GeometryRole; status: Status; candidate_count: number; candidates: Candidate[]; detail: string | null}
export interface Report {
  schema: 1; algorithm: string; mode: Mode; subject_source: Source; reference_source: Source;
  legal_confirmation: false; scope: "supplied_snapshots_only"; eligible_references: number;
  excluded_references: number; invalid_references: {id: string; reason: string}[]; evaluations: number; matches: Match[];
}
export interface Pair {left_id: string; right_id: string; left_to_right: Metrics; right_to_left: Metrics}
export interface Unpaired {id: string; status: Status; reason: string}
export interface GroupReport {
  schema: 1; algorithm: string; left_source: Source; right_source: Source;
  legal_confirmation: false; scope: "supplied_cartographic_snapshots_only"; pairs: Pair[];
  left_unpaired: Unpaired[]; right_unpaired: Unpaired[]; forward_evidence: Match[]; reverse_evidence: Match[]; evaluations: number;
}
export interface WasmBindings {compare_json(input: string): string; group_json(input: string): string; kernel_version(): string}
