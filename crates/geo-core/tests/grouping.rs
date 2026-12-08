use localzet_geo_core::*;

fn rect(id: &str, x: f64, width: f64) -> Feature {
    Feature {
        id: id.into(), role: GeometryRole::BuildingFootprint,
        geometry: Geometry::Polygon(vec![vec![[x,47.],[x+width,47.],[x+width,47.001],[x,47.001],[x,47.]]]),
    }
}
fn data(name: &str, features: Vec<Feature>) -> Dataset {
    Dataset { source: Source { kind: SourceKind::Cartographic, name: name.into(),
        version: "fixture-v1".into(), provenance: "synthetic geometry".into(), observation: None }, features }
}
fn request(left: Vec<Feature>, right: Vec<Feature>) -> GroupRequest {
    GroupRequest { schema: 1, left: data("osm",left), right: data("overture",right) }
}
#[test]
fn reciprocal_pair_and_partition_preserve_input() {
    let q = request(vec![rect("a",39.,0.001),rect("unmatched-left",39.004,0.001)],
        vec![rect("b",39.,0.001),rect("unmatched-right",39.006,0.001)]);
    let before = serde_json::to_string(&q).unwrap();
    let r = group_cartographic(&q).unwrap();
    assert_eq!(r.pairs.len(),1);
    assert_eq!((&r.pairs[0].left_id[..],&r.pairs[0].right_id[..]),("a","b"));
    assert!((r.pairs[0].left_to_right.iou-1.).abs()<1e-6);
    assert!((r.pairs[0].right_to_left.iou-1.).abs()<1e-6);
    assert_eq!(r.left_unpaired[0].id,"unmatched-left");
    assert_eq!(r.right_unpaired[0].id,"unmatched-right");
    assert_eq!(before,serde_json::to_string(&q).unwrap());
    assert!(!r.legal_confirmation);
}
#[test]
fn duplicates_and_weak_competing_claims_never_pair() {
    for second in [rect("c",39.,0.001),rect("c",39.0005,0.001)] {
        let r = group_cartographic(&request(vec![rect("a",39.,0.001)],vec![rect("b",39.,0.001),second])).unwrap();
        assert!(r.pairs.is_empty());
        assert_eq!(r.left_unpaired.len(),1);
        assert_eq!(r.right_unpaired.len(),2);
    }
}
#[test]
fn invalid_fragment_and_limit_are_not_dropped() {
    let mut fragment=rect("tile",39.,0.001);fragment.role=GeometryRole::DisplayFragment;
    let mut invalid=rect("bad",39.004,0.001);
    invalid.geometry=Geometry::Polygon(vec![vec![[39.,47.],[39.001,47.],[39.,47.001]]]);
    let r=group_cartographic(&request(vec![rect("a",39.,0.001),fragment,invalid],vec![rect("b",39.,0.001)])).unwrap();
    assert!(r.pairs.is_empty());
    assert_eq!(r.left_unpaired.len(),3);
    assert!(r.left_unpaired.iter().any(|m|m.status==Status::InvalidGeometry));
    assert!(r.left_unpaired.iter().any(|m|m.status==Status::Unsupported));
    let refs=(0..101).map(|i|rect(&format!("b{i}"),39.,0.001)).collect();
    let r=group_cartographic(&request(vec![rect("a",39.,0.001)],refs)).unwrap();
    assert!(r.pairs.is_empty());
    assert_eq!(r.left_unpaired[0].status,Status::Limit);
    assert_eq!(r.right_unpaired.len(),101);
}
#[test]
fn rejects_mixed_sources_and_same_provider() {
    let mut q=request(vec![],vec![]);
    q.right.source.kind=SourceKind::Cadastral;
    assert!(group_cartographic(&q).is_err());
    q.right.source.kind=SourceKind::Observed;
    assert!(group_cartographic(&q).is_err());
    q.right.source.kind=SourceKind::Cartographic;
    q.right.source.name=q.left.source.name.clone();
    q.right.source.version="different-version".into();
    assert!(group_cartographic(&q).is_err());
}
#[test]
fn deterministic_order_and_empty_side() {
    let mut q=request(vec![rect("z",39.003,0.001),rect("a",39.,0.001)],
        vec![rect("y",39.003,0.001),rect("b",39.,0.001)]);
    let first=serde_json::to_string(&group_cartographic(&q).unwrap()).unwrap();
    q.left.features.reverse();q.right.features.reverse();
    assert_eq!(first,serde_json::to_string(&group_cartographic(&q).unwrap()).unwrap());
    q.right.features.clear();
    let r=group_cartographic(&q).unwrap();
    assert!(r.pairs.is_empty());
    assert_eq!(r.left_unpaired.len(),2);
    assert!(r.left_unpaired.iter().all(|m|m.status==Status::NoReferenceLoaded));
}
