use serde::{Deserialize, Serialize};

pub const POLICY: &str = "local-footprint-v1";
pub const MAX_VERTICES: usize = 3_000;
pub const MAX_SUBJECTS: usize = 4_000;
pub const MAX_REFERENCES: usize = 10_000;
pub const MAX_TOTAL_VERTICES: usize = 2_000_000;
pub const MAX_NEAR: usize = 100;
pub const MAX_EVALUATIONS: usize = 100_000;
pub const MAX_RETURNED: usize = 10;
pub const STRONG_IOU: f64 = 0.75;
pub const AMBIGUOUS_IOU: f64 = 0.2;
pub const AMBIGUOUS_SUBJECT_COVERAGE: f64 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Cadastral,
    Cartographic,
    Observed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryRole {
    BuildingFootprint,
    RoofOutline,
    Parcel,
    DisplayFragment,
    BuildingPart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    CartographicToCadastral,
    ObservedToCadastral,
    CartographicToCartographic,
}

impl Mode {
    pub fn kinds(self) -> (SourceKind, SourceKind) {
        match self {
            Self::CartographicToCadastral => (SourceKind::Cartographic, SourceKind::Cadastral),
            Self::ObservedToCadastral => (SourceKind::Observed, SourceKind::Cadastral),
            Self::CartographicToCartographic => (SourceKind::Cartographic, SourceKind::Cartographic),
        }
    }

    pub fn allows_subject(self, role: GeometryRole) -> bool {
        role == GeometryRole::BuildingFootprint
            || self == Self::ObservedToCadastral && role == GeometryRole::RoofOutline
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub acquired_at: String,
    pub method_version: String,
    pub georeferencing: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub kind: SourceKind,
    pub name: String,
    pub version: String,
    pub provenance: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "coordinates", deny_unknown_fields)]
pub enum Geometry {
    Polygon(Vec<Vec<[f64; 2]>>),
    MultiPolygon(Vec<Vec<Vec<[f64; 2]>>>),
}

impl Geometry {
    pub fn polygons(&self) -> &[Vec<Vec<[f64; 2]>>] {
        match self {
            Self::Polygon(p) => std::slice::from_ref(p),
            Self::MultiPolygon(p) => p,
        }
    }

    pub fn vertex_count(&self) -> usize {
        self.polygons().iter().flatten().map(Vec::len).sum()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feature {
    pub id: String,
    pub role: GeometryRole,
    pub geometry: Geometry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub source: Source,
    pub features: Vec<Feature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: u32,
    pub mode: Mode,
    pub subject: Dataset,
    pub reference: Dataset,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Metrics {
    pub iou: f64,
    pub coverage_subject: f64,
    pub coverage_reference: f64,
    pub subject_area_m2_approx: f64,
    pub reference_area_m2_approx: f64,
    pub intersection_area_m2_approx: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub reference_id: String,
    pub metrics: Metrics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Unsupported,
    InvalidGeometry,
    NoReferenceLoaded,
    IncompleteReference,
    NoOverlap,
    WeakCandidate,
    StrongCandidate,
    Ambiguous,
    Limit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Match {
    pub subject_id: String,
    pub role: GeometryRole,
    pub status: Status,
    pub candidate_count: usize,
    pub candidates: Vec<Candidate>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectedReference {
    pub id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub schema: u32,
    pub algorithm: String,
    pub mode: Mode,
    pub subject_source: Source,
    pub reference_source: Source,
    pub legal_confirmation: bool,
    pub scope: String,
    pub eligible_references: usize,
    pub excluded_references: usize,
    pub invalid_references: Vec<RejectedReference>,
    pub evaluations: usize,
    pub matches: Vec<Match>,
}
