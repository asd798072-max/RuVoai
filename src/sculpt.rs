//! Sculpt brushes. Everything works in object space.
use crate::mesh::*;
use glam::Vec3;
use smallvec::SmallVec;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brush { Draw, Sharp, Clay, ClayThumb, Layer, Inflate, Blob, Crease, Smooth, Polish, Elastic, SlideRelax, Flatten, Scrape, Pinch, Grab, Nudge, Mask }
impl Brush {
    pub const ALL: [Brush; 18] = [Brush::Draw, Brush::Sharp, Brush::Clay, Brush::ClayThumb, Brush::Layer, Brush::Inflate, Brush::Blob, Brush::Crease, Brush::Smooth, Brush::Polish, Brush::Elastic, Brush::SlideRelax, Brush::Flatten, Brush::Scrape, Brush::Pinch, Brush::Grab, Brush::Nudge, Brush::Mask];
}
pub struct Stroke {
    pub nb: Vec<SmallVec<[u32; 6]>>,
    pub nrm: Vec<Vec3>,
    /// Vertices on open or non-manifold edges are protected from smoothing shrinkage.
    pub boundary: Vec<bool>,
    /// Grab: vertices caught at the start, per mirrored side.
    pub grabbed: Vec<(u32, f32, Vec3)>,
    /// Reused per-dab buffers to avoid repeated allocations during dense strokes.
    pub hit: Vec<(usize, f32)>,
    pub old: Vec<Option<Vec3>>,
    pub start: Vec3,
    /// Last brush sample, used to fill gaps when the pointer moves quickly.
    pub last: Vec3,
}
impl Stroke {
    pub fn new(m: &Mesh, start: Vec3) -> Self {
        let mut boundary = vec![false; m.pos.len()];
        for (edge, faces) in m.edge_faces() {
            if faces.len() != 2 {
                boundary[edge[0] as usize] = true;
                boundary[edge[1] as usize] = true;
            }
        }
        Stroke { nb: m.neighbors(), nrm: m.vertex_normals(), boundary, grabbed: vec![], hit: Vec::new(), old: Vec::new(), start, last: start }
    }
}
fn falloff(d: f32) -> f32 {
    let t = 1.0 - d.clamp(0.0, 1.0);
    // Quintic smootherstep: zero slope and curvature at the brush edge.
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// One dab at `c`. Invalid input is ignored so a bad pointer sample cannot corrupt a mesh.
pub fn dab(m: &mut Mesh, st: &mut Stroke, mask: &mut Vec<f32>, b: Brush, c: Vec3, r: f32, strength: f32, invert: bool, sym: bool) {
    if m.pos.is_empty() || !c.is_finite() || !st.start.is_finite() || !r.is_finite() || r <= 1e-6 || !strength.is_finite() {
        return;
    }
    mask.resize(m.pos.len(), 0.0);
    for value in mask.iter_mut() {
        *value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    }
    let sides: &[f32] = if sym { &[1.0, -1.0] } else { &[1.0] };
    let strength = strength.clamp(0.0, 4.0);
    if strength <= 1e-6 { return; }
    let sg = if invert { -1.0 } else { 1.0 };

    if b == Brush::Grab {
        let d = c - st.start;
        if st.grabbed.is_empty() {
            for s in sides {
                let c0 = st.start * Vec3::new(*s, 1.0, 1.0);
                for (i, p) in m.pos.iter().enumerate() {
                    let q = p.distance(c0) / r;
                    if q < 1.0 { st.grabbed.push((i as u32, falloff(q) * *s, *p)); }
                }
            }
        }
        // Accumulate mirrored contributions as offsets from the original position.
        // This avoids adding the original position twice for vertices on the mirror plane.
        let mut moved: std::collections::HashMap<u32, (Vec3, Vec3)> = Default::default();
        for (i, w, original) in &st.grabbed {
            let index = *i as usize;
            if index >= m.pos.len() { continue; }
            let influence = w.abs() * strength * (1.0 - mask[index]);
            let delta = d * Vec3::new(w.signum(), 1.0, 1.0) * influence;
            let entry = moved.entry(*i).or_insert((*original, Vec3::ZERO));
            entry.1 += delta;
        }
        for (i, (original, delta)) in moved { m.pos[i as usize] = original + delta; }
        return;
    }

    for s in sides {
        let center = c * Vec3::new(*s, 1.0, 1.0);
        st.hit.clear();
        for (i, p) in m.pos.iter().enumerate() {
            if !p.is_finite() { continue; }
            let d2 = p.distance_squared(center);
            if d2 < r * r { st.hit.push((i, falloff(d2.sqrt() / r) * strength)); }
        }
        if st.hit.is_empty() { continue; }

        let normal = st.hit.iter().filter_map(|(i, w)| st.nrm.get(*i).map(|n| *n * *w))
            .fold(Vec3::ZERO, |a, n| a + n).normalize_or(Vec3::Z);
        let total: f32 = st.hit.iter().map(|h| h.1).sum();
        if !total.is_finite() || total <= 1e-9 { continue; }
        let plane = st.hit.iter().map(|(i, w)| m.pos[*i] * *w).fold(Vec3::ZERO, |a, p| a + p) / total;

        st.old.clear();
        if matches!(b, Brush::Smooth | Brush::Polish | Brush::Elastic | Brush::SlideRelax) {
            for (i, _) in &st.hit {
                let target = (|| {
                    let neighbors = st.nb.get(*i)?;
                    if neighbors.is_empty() { return None; }
                    if st.boundary.get(*i).copied().unwrap_or(false) { return Some(m.pos[*i]); }
                    let mut sum = Vec3::ZERO;
                    let mut total_weight = 0.0f32;
                    let origin = m.pos[*i];
                    let source_normal = st.nrm.get(*i).copied().unwrap_or(Vec3::Z).normalize_or(Vec3::Z);
                    for index in neighbors {
                        if let Some(p) = m.pos.get(*index as usize) {
                            let edge = p.distance(origin).max(1e-5);
                            let neighbor_normal = st.nrm.get(*index as usize).copied().unwrap_or(source_normal).normalize_or(source_normal);
                            // Bilateral weighting relaxes noisy surfaces while resisting silhouette and crease loss.
                            let normal_agreement = source_normal.dot(neighbor_normal).clamp(0.0, 1.0);
                            let feature_weight = normal_agreement.powi(4).max(0.015);
                            let weight = feature_weight / edge;
                            sum += *p * weight;
                            total_weight += weight;
                        }
                    }
                    if total_weight <= 1e-8 { return None; }
                    let average = sum / total_weight;
                    let n = st.nrm.get(*i).copied().unwrap_or(Vec3::Z).normalize_or(Vec3::Z);
                    let delta = average - m.pos[*i];
                    Some(m.pos[*i] + delta - n * delta.dot(n))
                })();
                st.old.push(target);
            }
        }

        for k in 0..st.hit.len() {
            let (i, influence) = st.hit[k];
            let w = influence * if b == Brush::Mask { 1.0 } else { 1.0 - mask[i] };
            if w <= 1e-7 { continue; }
            let p = &mut m.pos[i];
            let k1 = r * 0.12 * w * sg;
            match b {
                Brush::Draw => *p += normal * k1,
                // A tighter falloff keeps small creases and hard-surface transitions crisp.
                Brush::Sharp => *p += normal * (k1 * w),
                Brush::Layer => {
                    let h = (*p - plane).dot(normal);
                    let target = r * 0.10 * sg;
                    *p += normal * (target - h).clamp(-r * 0.08, r * 0.08) * w * 0.65;
                }
                Brush::Clay => {
                    let h = (*p - plane).dot(normal);
                    *p += normal * ((r * 0.12 * sg - h).clamp(-r * 0.2, r * 0.2)) * w * 0.5;
                }
                Brush::ClayThumb => {
                    let h = (*p - plane).dot(normal);
                    let target = (r * 0.085 * sg - h).clamp(-r * 0.12, r * 0.12);
                    *p += normal * target * w * 0.42;
                }
                Brush::Blob => *p += normal * (k1 * w * 1.35),
                Brush::Inflate => if let Some(n) = st.nrm.get(i) { *p += *n * k1; },
                Brush::Crease => {
                    let t = center - *p;
                    *p += (t - normal * t.dot(normal)) * w * 0.25 - normal * k1;
                }
                Brush::Smooth => if let Some(Some(target)) = st.old.get(k) { *p = p.lerp(*target, (w * 1.8).min(1.0)); },
                // Polish removes small surface noise while retaining the broad form more gently than Smooth.
                Brush::Polish => if let Some(Some(target)) = st.old.get(k) { *p = p.lerp(*target, (w * 0.72).min(0.72)); },
                // Elastic relaxes vertex spacing more gently and keeps the original surface normal.
                Brush::Elastic => if let Some(Some(target)) = st.old.get(k) { *p = p.lerp(*target, (w * 0.45).min(0.45)); },
                Brush::SlideRelax => if let Some(Some(target)) = st.old.get(k) { *p = p.lerp(*target, (w * 0.62).min(0.62)); },
                Brush::Nudge => {
                    let tangent = c - st.last;
                    let tangent = tangent - normal * tangent.dot(normal);
                    *p += tangent * (w * 0.35);
                }
                Brush::Flatten => *p -= normal * (*p - plane).dot(normal) * w * 0.6,
                Brush::Scrape => {
                    let h = (*p - plane).dot(normal);
                    let excess = if sg > 0.0 { h.max(0.0) } else { h.min(0.0) };
                    *p -= normal * excess * w * 0.85;
                },
                Brush::Pinch => {
                    let t = center - *p;
                    *p += (t - normal * t.dot(normal)) * w * 0.3 * sg;
                }
                Brush::Mask => mask[i] = (mask[i] + w * 0.5 * sg).clamp(0.0, 1.0),
                Brush::Grab => {}
            }
            if !p.is_finite() { *p = plane; }
        }
    }
    st.last = c;
}
/// Refresh the geometric frame after a dab without rebuilding the topology cache.
pub fn refresh(m: &Mesh, st: &mut Stroke) {
    st.nrm = m.vertex_normals();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane() -> Mesh {
        let mut m = Mesh::default();
        m.pos = vec![
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new( 1.0, -1.0, 0.0),
            Vec3::new( 1.0,  1.0, 0.0),
            Vec3::new(-1.0,  1.0, 0.0),
        ];
        m.face(&[0, 1, 2, 3]);
        m
    }

    #[test]
    fn brush_falloff_is_smooth_and_bounded() {
        assert!((falloff(0.0) - 1.0).abs() < 1e-6);
        assert!(falloff(0.25) > falloff(0.5));
        assert!(falloff(0.5) > falloff(0.75));
        assert!(falloff(1.0).abs() < 1e-6);
        for i in 0..=100 {
            let value = falloff(i as f32 / 100.0);
            assert!(value.is_finite() && (0.0..=1.0).contains(&value));
        }
    }

    #[test]
    fn every_sculpt_brush_keeps_mesh_finite() {
        assert_eq!(Brush::ALL.len(), 18);
        for brush in Brush::ALL {
            let mut mesh = plane();
            let mut mask = vec![0.0; mesh.pos.len()];
            let mut stroke = Stroke::new(&mesh, Vec3::ZERO);
            dab(&mut mesh, &mut stroke, &mut mask, brush, Vec3::ZERO, 3.0, 0.5, false, true);
            refresh(&mesh, &mut stroke);
            assert!(mesh.pos.iter().all(|p| p.is_finite()), "brush {brush:?} made a non-finite vertex");
            assert!(mask.iter().all(|m| m.is_finite() && (0.0..=1.0).contains(m)), "brush {brush:?} made an invalid mask");
        }
    }

    #[test]
    fn nudge_moves_surface_along_the_stroke_path() {
        let mut mesh = plane();
        let before = mesh.pos.clone();
        let mut mask = vec![0.0; mesh.pos.len()];
        let mut stroke = Stroke::new(&mesh, Vec3::ZERO);
        dab(&mut mesh, &mut stroke, &mut mask, Brush::Nudge, Vec3::ZERO, 3.0, 1.0, false, false);
        dab(&mut mesh, &mut stroke, &mut mask, Brush::Nudge, Vec3::new(0.5, 0.0, 0.0), 3.0, 1.0, false, false);
        assert!(mesh.pos.iter().zip(before.iter()).any(|(a, b)| a.distance(*b) > 1e-5));
    }

    #[test]
    fn smoothing_preserves_open_mesh_boundaries() {
        let mut mesh = plane();
        let before = mesh.pos.clone();
        let mut mask = vec![0.0; mesh.pos.len()];
        let mut stroke = Stroke::new(&mesh, Vec3::ZERO);
        dab(&mut mesh, &mut stroke, &mut mask, Brush::Smooth, Vec3::ZERO, 3.0, 1.0, false, false);
        assert_eq!(mesh.pos, before, "open boundary vertices must not shrink during smoothing");
    }

    #[test]
    fn full_mask_protects_surface_from_later_brushes() {
        let mut mesh = plane();
        let mut mask = vec![0.0; mesh.pos.len()];
        let mut stroke = Stroke::new(&mesh, Vec3::ZERO);
        dab(&mut mesh, &mut stroke, &mut mask, Brush::Mask, Vec3::ZERO, 3.0, 4.0, false, false);
        assert!(mask.iter().all(|v| *v >= 1.0 - 1e-6), "strong mask stroke should fully protect this test patch");
        let before = mesh.pos.clone();
        dab(&mut mesh, &mut stroke, &mut mask, Brush::Draw, Vec3::ZERO, 3.0, 1.0, false, false);
        assert_eq!(mesh.pos, before, "a fully masked patch must not move");
    }

    #[test]
    fn invalid_brush_input_does_not_change_mesh() {
        let mut mesh = plane();
        let before = mesh.clone();
        let mut mask = vec![0.0; mesh.pos.len()];
        let mut stroke = Stroke::new(&mesh, Vec3::ZERO);
        dab(&mut mesh, &mut stroke, &mut mask, Brush::Draw, Vec3::splat(f32::NAN), 1.0, 0.5, false, true);
        assert_eq!(mesh, before);
    }
}
