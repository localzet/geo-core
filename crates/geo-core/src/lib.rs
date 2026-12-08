//! Deterministic, network-free comparison of independently sourced building polygons.
#![forbid(unsafe_code)]
mod geometry;
mod grouping;
mod model;
pub use grouping::*;
pub use model::*;

use geometry::{Prepared, measure, prepare};
use rstar::{AABB, RTree, RTreeObject};
use std::collections::{BTreeMap, BTreeSet};

struct Indexed<'a> {
    id: &'a str,
    shape: Prepared<'a>,
}

impl RTreeObject for Indexed<'_> {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_corners(self.shape.bounds.min, self.shape.bounds.max)
    }
}

fn bounded_text(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}

fn validate_dataset(dataset: &Dataset, limit: usize) -> Result<(), String> {
    let s = &dataset.source;
    if !bounded_text(&s.name, 200) || !bounded_text(&s.version, 200) || !bounded_text(&s.provenance, 2_000) {
        return Err("source name, version and provenance are required and bounded".into());
    }
    match (s.kind, &s.observation) {
        (SourceKind::Observed, Some(o))
            if bounded_text(&o.acquired_at, 100)
                && bounded_text(&o.method_version, 200)
                && bounded_text(&o.georeferencing, 2_000) => {}
        (SourceKind::Observed, _) => return Err("observations require acquisition, method version and georeferencing metadata".into()),
        (_, None) => {}
        (_, Some(_)) => return Err("observation metadata belongs only to observed sources".into()),
    }
    if dataset.features.len() > limit {
        return Err("dataset feature limit exceeded".into());
    }
    let mut ids = BTreeSet::new();
    for feature in &dataset.features {
        if !bounded_text(&feature.id, 200) || !ids.insert(feature.id.as_str()) {
            return Err("empty, oversized or duplicate source-local feature ID".into());
        }
    }
    Ok(())
}

fn relevant(c: &Candidate) -> bool {
    c.metrics.iou >= AMBIGUOUS_IOU || c.metrics.coverage_subject >= AMBIGUOUS_SUBJECT_COVERAGE
}

/// Compare exactly two source snapshots. No coordinate edits, source fusion, or legal assignment.
/// Invalid reference geometries suppress strong and definitive negative conclusions.
pub fn compare(request: &Request) -> Result<Report, String> {
    compare_datasets(request.schema, request.mode, &request.subject, &request.reference)
}

pub(crate) fn compare_datasets(schema: u32, mode: Mode, subject: &Dataset, reference: &Dataset) -> Result<Report, String> {
    if schema != 1 {
        return Err("unsupported request schema".into());
    }
    let (a, b) = mode.kinds();
    if subject.source.kind != a || reference.source.kind != b {
        return Err("source kinds do not match explicit comparison mode".into());
    }
    if subject.source.kind == reference.source.kind
        && subject.source.name == reference.source.name
        && subject.source.version == reference.source.version
    {
        return Err("cannot compare a source snapshot against itself".into());
    }
    validate_dataset(subject, MAX_SUBJECTS)?;
    validate_dataset(reference, MAX_REFERENCES)?;
    let vertices: usize = subject.features.iter().chain(&reference.features)
        .map(|f| f.geometry.vertex_count()).sum();
    if vertices > MAX_TOTAL_VERTICES {
        return Err("total vertex limit exceeded".into());
    }
    let mut entries = Vec::new();
    let mut rejected = Vec::new();
    let mut excluded = 0;
    for f in &reference.features {
        if f.role != GeometryRole::BuildingFootprint {
            excluded += 1;
            continue;
        }
        match prepare(&f.geometry) {
            Ok(shape) => entries.push(Indexed { id: &f.id, shape }),
            Err(reason) => rejected.push(RejectedReference { id: f.id.clone(), reason }),
        }
    }
    rejected.sort_by(|x,y| x.id.cmp(&y.id));
    let eligible = entries.len() + rejected.len();
    let tree = RTree::bulk_load(entries);
    let mut matches = Vec::with_capacity(subject.features.len());
    let mut evaluations = 0;
    let mut subjects: Vec<_> = subject.features.iter().collect();
    subjects.sort_by(|a,b| a.id.cmp(&b.id));
    for f in subjects {
        let mut m = Match {
            subject_id: f.id.clone(), role: f.role, status: Status::Unsupported,
            candidate_count: 0, candidates: Vec::new(), detail: None,
        };
        if !mode.allows_subject(f.role) {
            m.detail = Some("geometry role excluded by policy".into());
            matches.push(m);
            continue;
        }
        let shape = match prepare(&f.geometry) {
            Ok(shape) => shape,
            Err(reason) => {
                m.status = Status::InvalidGeometry;
                m.detail = Some(reason);
                matches.push(m);
                continue;
            }
        };
        if eligible == 0 {
            m.status = Status::NoReferenceLoaded;
            matches.push(m);
            continue;
        }
        let envelope = AABB::from_corners(shape.bounds.min, shape.bounds.max);
        let mut near: Vec<_> = tree.locate_in_envelope_intersecting(&envelope)
            .filter(|entry| shape.bounds.overlaps(entry.shape.bounds))
            .take(MAX_NEAR + 1).collect();
        if near.len() > MAX_NEAR {
            m.status = Status::Limit;
            m.detail = Some("candidate evaluation limit exceeded; no partial ranking".into());
            matches.push(m);
            continue;
        }
        near.sort_by(|x,y| x.id.cmp(y.id));
        evaluations += near.len();
        if evaluations > MAX_EVALUATIONS {
            return Err("total overlay evaluation limit exceeded".into());
        }
        let mut incomplete = !rejected.is_empty();
        for entry in near {
            match measure(&shape, &entry.shape) {
                Ok(Some(metrics)) => m.candidates.push(Candidate { reference_id: entry.id.to_owned(), metrics }),
                Ok(None) => {}
                Err(_) => incomplete = true,
            }
        }
        m.candidates.sort_by(|x,y| y.metrics.iou.total_cmp(&x.metrics.iou).then_with(|| x.reference_id.cmp(&y.reference_id)));
        m.candidate_count = m.candidates.len();
        m.status = if m.candidates.iter().filter(|c| relevant(c)).count() > 1 {
            Status::Ambiguous
        } else if let Some(first) = m.candidates.first() {
            if first.metrics.iou >= STRONG_IOU && !incomplete {
                Status::StrongCandidate
            } else {
                Status::WeakCandidate
            }
        } else if incomplete {
            Status::IncompleteReference
        } else {
            Status::NoOverlap
        };
        if incomplete { m.detail = Some("invalid reference geometry or failed overlay; result is incomplete".into()); }
        matches.push(m);
    }
    // Retain every claim, including relevant non-leading weak candidates.
    // Do not present a strong candidate if any other subject has a relevant claim to that reference.
    let mut claims = BTreeMap::<String, usize>::new();
    for m in &matches {
        for c in m.candidates.iter().filter(|c| relevant(c)) {
            *claims.entry(c.reference_id.clone()).or_default() += 1;
        }
    }
    // An unranked subject (limit) could hide a conflict; suppress strong claims globally.
    let unresolved = matches.iter().any(|m| matches!(m.status, Status::Limit | Status::InvalidGeometry));
    for m in &mut matches {
        if m.status == Status::StrongCandidate {
            if claims.get(&m.candidates[0].reference_id).copied().unwrap_or(0) > 1 {
                m.status = Status::Ambiguous;
                m.detail = Some("another subject has a relevant claim to this reference".into());
            } else if unresolved {
                m.status = Status::WeakCandidate;
                m.detail = Some("unranked subjects prevent unique-claim confirmation".into());
            }
        }
        m.candidates.truncate(MAX_RETURNED);
    }
    Ok(Report {
        schema: 1, algorithm: POLICY.into(), mode,
        subject_source: subject.source.clone(), reference_source: reference.source.clone(),
        legal_confirmation: false, scope: "supplied_snapshots_only".into(),
        eligible_references: eligible, excluded_references: excluded, invalid_references: rejected,
        evaluations, matches,
    })
}
