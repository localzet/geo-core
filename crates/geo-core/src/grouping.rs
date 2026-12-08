//! Explicit reciprocal cartographic association. No merged geometry is constructed.
use crate::{Dataset, MAX_SUBJECTS, Match, Metrics, Mode, POLICY, Source, SourceKind, Status, compare_datasets};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupRequest {
    pub schema: u32,
    pub left: Dataset,
    pub right: Dataset,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pair {
    pub left_id: String,
    pub right_id: String,
    pub left_to_right: Metrics,
    pub right_to_left: Metrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unpaired {
    pub id: String,
    pub status: Status,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupReport {
    pub schema: u32,
    pub algorithm: String,
    pub left_source: Source,
    pub right_source: Source,
    pub legal_confirmation: bool,
    pub scope: String,
    pub pairs: Vec<Pair>,
    pub left_unpaired: Vec<Unpaired>,
    pub right_unpaired: Vec<Unpaired>,
    pub forward_evidence: Vec<Match>,
    pub reverse_evidence: Vec<Match>,
    pub evaluations: usize,
}

fn unique_strong(m: &Match) -> Option<&crate::Candidate> {
    if m.status == Status::StrongCandidate {
        m.candidates.first()
    } else {
        None
    }
}

fn unpaired(matches: &[Match], paired: &BTreeSet<&str>) -> Vec<Unpaired> {
    matches.iter().filter(|m| !paired.contains(m.subject_id.as_str()))
        .map(|m| Unpaired {
            id: m.subject_id.clone(),
            status: m.status,
            reason: if m.status == Status::StrongCandidate {
                "no reciprocal unique strong match".into()
            } else {
                m.detail.clone().unwrap_or_else(|| "not a unique strong candidate".into())
            },
        }).collect()
}

/// Build pair associations between two independent cartographic providers.
/// Every input ID occurs exactly once as a pair member or an unpaired object.
/// Source-local IDs and both directed scores are preserved; no geometry is changed.
pub fn group_cartographic(q: &GroupRequest) -> Result<GroupReport, String> {
    if q.schema != 1 {
        return Err("unsupported request schema".into());
    }
    if q.left.source.kind != SourceKind::Cartographic || q.right.source.kind != SourceKind::Cartographic {
        return Err("grouping requires two cartographic sources; cadastral and observed sources are excluded".into());
    }
    if q.left.source.name == q.right.source.name {
        return Err("grouping requires distinct cartographic providers, not versions of one source".into());
    }
    if q.left.features.len() > MAX_SUBJECTS || q.right.features.len() > MAX_SUBJECTS {
        return Err("reciprocal grouping feature limit exceeded".into());
    }
    let forward = compare_datasets(q.schema, Mode::CartographicToCartographic, &q.left, &q.right)?;
    let reverse = compare_datasets(q.schema, Mode::CartographicToCartographic, &q.right, &q.left)?;
    let by_right: BTreeMap<_,_> = reverse.matches.iter().map(|m| (m.subject_id.as_str(),m)).collect();
    let mut pairs = Vec::new();
    let mut left_ids = BTreeSet::new();
    let mut right_ids = BTreeSet::new();
    for m in &forward.matches {
        let Some(a) = unique_strong(m) else { continue };
        let Some(b) = by_right.get(a.reference_id.as_str()).and_then(|m| unique_strong(m)) else { continue };
        if b.reference_id != m.subject_id {
            continue;
        }
        if !left_ids.insert(m.subject_id.as_str()) || !right_ids.insert(a.reference_id.as_str()) {
            return Err("internal reciprocal uniqueness invariant failed".into());
        }
        pairs.push(Pair {
            left_id: m.subject_id.clone(),
            right_id: a.reference_id.clone(),
            left_to_right: a.metrics,
            right_to_left: b.metrics,
        });
    }
    let left_unpaired = unpaired(&forward.matches, &left_ids);
    let right_unpaired = unpaired(&reverse.matches, &right_ids);
    if pairs.len() + left_unpaired.len() != q.left.features.len()
        || pairs.len() + right_unpaired.len() != q.right.features.len() {
        return Err("internal grouping partition invariant failed".into());
    }
    Ok(GroupReport {
        schema: 1,
        algorithm: format!("{POLICY}/reciprocal-v1"),
        left_source: q.left.source.clone(),
        right_source: q.right.source.clone(),
        legal_confirmation: false,
        scope: "supplied_cartographic_snapshots_only".into(),
        pairs, left_unpaired, right_unpaired,
        evaluations: forward.evaluations + reverse.evaluations,
        forward_evidence: forward.matches,
        reverse_evidence: reverse.matches,
    })
}
