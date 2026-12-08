use localzet_geo_core::*;

fn ring(x: f64, y: f64, w: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[x,y],[x+w,y],[x+w,y+h],[x,y+h],[x,y]]
}
fn footprint(id: &str, rings: Vec<Vec<[f64;2]>>) -> Feature {
    Feature { id:id.into(),role:GeometryRole::BuildingFootprint,geometry:Geometry::Polygon(rings) }
}
fn rect(id: &str, x: f64, w:f64) -> Feature {
    footprint(id,vec![ring(x,47.0,w,0.001)])
}
fn source(kind: SourceKind, name: &str) -> Source {
    Source {kind,name:name.into(),version:"fixture-v1".into(),provenance:"controlled synthetic geometry".into(),observation:None}
}
fn request(subject: Vec<Feature>, reference: Vec<Feature>) -> Request {
    Request {schema:1,mode:Mode::CartographicToCadastral,
        subject:Dataset{source:source(SourceKind::Cartographic,"osm"),features:subject},
        reference:Dataset{source:source(SourceKind::Cadastral,"cadastre"),features:reference}}
}
fn near(a:f64,b:f64){assert!((a-b).abs()<1e-6,"{a} != {b}")}
#[test]
fn exact_half_and_boundary() {
    let a=rect("a",39.,0.001);
    let exact=compare(&request(vec![a.clone()],vec![rect("b",39.,0.001)])).unwrap();
    assert_eq!(exact.matches[0].status,Status::StrongCandidate);
    near(exact.matches[0].candidates[0].metrics.iou,1.);
    assert!(!exact.legal_confirmation);
    let half=compare(&request(vec![a.clone()],vec![rect("b",39.0005,0.001)])).unwrap();
    assert_eq!(half.matches[0].status,Status::WeakCandidate);
    near(half.matches[0].candidates[0].metrics.iou,1./3.);
    near(half.matches[0].candidates[0].metrics.coverage_subject,0.5);
    let touching=compare(&request(vec![a],vec![rect("b",39.001,0.001)])).unwrap();
    assert_eq!(touching.matches[0].status,Status::NoOverlap);
}
#[test]
fn holes_multipolygon_and_invalid_topology() {
    let donut=footprint("a",vec![ring(39.,47.,0.001,0.001),ring(39.00025,47.00025,0.0005,0.0005)]);
    let inside=footprint("b",vec![ring(39.0003,47.0003,0.0002,0.0002)]);
    assert_eq!(compare(&request(vec![donut],vec![inside])).unwrap().matches[0].status,Status::NoOverlap);
    let mut multi=rect("b",39.,0.001);
    multi.geometry=Geometry::MultiPolygon(vec![vec![ring(39.,47.,0.001,0.001)],vec![ring(39.002,47.,0.001,0.001)]]);
    let report=compare(&request(vec![rect("a",39.,0.001)],vec![multi])).unwrap();
    near(report.matches[0].candidates[0].metrics.iou,0.5);
    let bow=footprint("invalid",vec![vec![[39.,47.],[39.001,47.001],[39.,47.001],[39.001,47.],[39.,47.]]]);
    let report=compare(&request(vec![rect("a",39.,0.001)],vec![bow])).unwrap();
    assert_eq!(report.matches[0].status,Status::IncompleteReference);
    assert_eq!(report.invalid_references.len(),1);
}
#[test]
fn exclusions_and_empty_reference_are_not_registration_status() {
    let mut parcel=rect("parcel",39.,0.001);parcel.role=GeometryRole::Parcel;
    let mut fragment=rect("fragment",39.,0.001);fragment.role=GeometryRole::DisplayFragment;
    let report=compare(&request(vec![rect("a",39.,0.001),fragment.clone()],vec![parcel,fragment])).unwrap();
    assert_eq!(report.excluded_references,2);
    assert_eq!(report.matches[0].status,Status::NoReferenceLoaded);
    assert_eq!(report.matches[1].status,Status::Unsupported);
}
#[test]
fn ambiguity_and_weak_competing_claim() {
    let a=rect("a",39.,0.001);
    let report=compare(&request(vec![a.clone()],vec![rect("b",39.,0.001),rect("c",39.0005,0.0005)])).unwrap();
    assert_eq!(report.matches[0].status,Status::Ambiguous);
    let report=compare(&request(vec![a,rect("weak",39.0005,0.001)],vec![rect("b",39.,0.001)])).unwrap();
    assert_eq!(report.matches[0].status,Status::Ambiguous);
    assert_eq!(report.matches[1].status,Status::WeakCandidate);
}
#[test]
fn observation_is_independent_and_requires_provenance() {
    let mut q=request(vec![rect("roof",39.,0.001)],vec![rect("cad",39.,0.001)]);
    q.mode=Mode::ObservedToCadastral;q.subject.source.kind=SourceKind::Observed;
    q.subject.features[0].role=GeometryRole::RoofOutline;
    assert!(compare(&q).is_err());
    q.subject.source.observation=Some(Observation{acquired_at:"2026-01-01".into(),method_version:"detector-v1".into(),georeferencing:"test affine transform".into()});
    let report=compare(&q).unwrap();
    assert_eq!(report.matches[0].status,Status::StrongCandidate);
    assert_eq!(report.matches[0].role,GeometryRole::RoofOutline);
    q.reference.source.kind=SourceKind::Cartographic;
    assert!(compare(&q).is_err());
}
#[test]
fn bounded_and_deterministic() {
    let mut q=request(vec![rect("z",39.002,0.001),rect("a",39.,0.001)],vec![rect("b",39.,0.001),rect("c",39.,0.001)]);
    let first=serde_json::to_string(&compare(&q).unwrap()).unwrap();
    q.subject.features.reverse();q.reference.features.reverse();
    assert_eq!(first,serde_json::to_string(&compare(&q).unwrap()).unwrap());
    q.reference.features.push(q.reference.features[0].clone());
    assert!(compare(&q).is_err());
    let refs=(0..101).map(|i|rect(&format!("b{i}"),39.,0.001)).collect();
    let report=compare(&request(vec![rect("a",39.,0.001)],refs)).unwrap();
    assert_eq!(report.matches[0].status,Status::Limit);
    assert!(report.matches[0].candidates.is_empty());
}
#[test]
fn closed_rings_and_dateline_are_required() {
    let mut unclosed=ring(39.,47.,0.001,0.001);unclosed.pop();
    let dateline=vec![[179.999,0.],[-179.999,0.],[-179.999,0.001],[179.999,0.001],[179.999,0.]];
    let report=compare(&request(vec![footprint("a",vec![unclosed]),footprint("b",vec![dateline])],vec![])).unwrap();
    assert!(report.matches.iter().all(|m|m.status==Status::InvalidGeometry));
}
