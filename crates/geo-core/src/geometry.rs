use crate::{Geometry, MAX_VERTICES, Metrics};
use geo::{Area, BooleanOps, Coord, LineString, MultiPolygon, Polygon, Validation};

const METRES_PER_DEGREE: f64 = 111_195.0;
const MAX_SPAN: f64 = 0.1;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Bounds {
    pub fn overlaps(self, other: Self) -> bool {
        self.min[0] < other.max[0]
            && other.min[0] < self.max[0]
            && self.min[1] < other.max[1]
            && other.min[1] < self.max[1]
    }
}

#[derive(Debug)]
pub(crate) struct Prepared<'a> {
    pub geometry: &'a Geometry,
    pub bounds: Bounds,
}

fn project(g: &Geometry, origin: [f64; 2]) -> MultiPolygon<f64> {
    let scale = origin[1].to_radians().cos() * METRES_PER_DEGREE;
    let ring = |r: &Vec<[f64; 2]>| {
        LineString::new(
            r.iter()
                .map(|p| Coord {
                    x: (p[0] - origin[0]) * scale,
                    y: (p[1] - origin[1]) * METRES_PER_DEGREE,
                })
                .collect(),
        )
    };
    MultiPolygon(
        g.polygons()
            .iter()
            .map(|p| Polygon::new(ring(&p[0]), p[1..].iter().map(ring).collect()))
            .collect(),
    )
}

pub(crate) fn prepare(g: &Geometry) -> Result<Prepared<'_>, String> {
    if g.polygons().is_empty() || g.vertex_count() > MAX_VERTICES {
        return Err("empty geometry or vertex limit exceeded".into());
    }
    let mut bounds = Bounds {
        min: [f64::INFINITY; 2],
        max: [f64::NEG_INFINITY; 2],
    };
    for polygon in g.polygons() {
        if polygon.is_empty() {
            return Err("polygon has no exterior ring".into());
        }
        for ring in polygon {
            if ring.len() < 4 || ring.first() != ring.last() {
                return Err("ring must be explicitly closed with at least four positions".into());
            }
            for p in ring {
                if !p.iter().all(|v| v.is_finite()) || p[0].abs() > 180.0 || p[1].abs() > 85.0 {
                    return Err("coordinates outside supported WGS84 bounds".into());
                }
                for (i, value) in p.iter().enumerate() {
                    bounds.min[i] = bounds.min[i].min(*value);
                    bounds.max[i] = bounds.max[i].max(*value);
                }
            }
        }
    }
    for i in 0..2 {
        let span = bounds.max[i] - bounds.min[i];
        if span <= 0.0 || span > MAX_SPAN {
            return Err("degenerate, oversized or antimeridian-crossing geometry".into());
        }
    }
    let local = project(g, bounds.min);
    if !local.is_valid() || !local.unsigned_area().is_finite() || local.unsigned_area() <= 0.0 {
        return Err("invalid polygon topology or nonpositive area".into());
    }
    Ok(Prepared { geometry: g, bounds })
}

pub(crate) fn measure(a: &Prepared<'_>, b: &Prepared<'_>) -> Result<Option<Metrics>, String> {
    if !a.bounds.overlaps(b.bounds) {
        return Ok(None);
    }
    // A shared local affine projection preserves area ratios. Area in square metres is approximate.
    let x = project(a.geometry, a.bounds.min);
    let y = project(b.geometry, a.bounds.min);
    let ax = x.unsigned_area();
    let ay = y.unsigned_area();
    let intersection = x.intersection(&y).unsigned_area();
    if !intersection.is_finite() || !ax.is_finite() || !ay.is_finite() || ax <= 0.0 || ay <= 0.0 {
        return Err("nonfinite overlay result".into());
    }
    if intersection <= 0.0 {
        return Ok(None);
    }
    let smaller = ax.min(ay);
    if intersection > smaller * (1.0 + 1e-6) {
        return Err("overlay area exceeds input area beyond numerical tolerance".into());
    }
    let i = intersection.min(smaller);
    Ok(Some(Metrics {
        iou: i / (ax + ay - i),
        coverage_subject: i / ax,
        coverage_reference: i / ay,
        subject_area_m2_approx: ax,
        reference_area_m2_approx: ay,
        intersection_area_m2_approx: i,
    }))
}
