//! Sculpt brushes. Everything works in object space.
use crate::mesh::*;
use glam::Vec3;
use smallvec::SmallVec;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brush { Draw, Clay, Inflate, Crease, Smooth, Flatten, Pinch, Grab, Mask }
impl Brush {
    pub const ALL: [Brush; 9] = [Brush::Draw, Brush::Clay, Brush::Inflate, Brush::Crease, Brush::Smooth, Brush::Flatten, Brush::Pinch, Brush::Grab, Brush::Mask];
}
pub struct Stroke {
    pub nb: Vec<SmallVec<[u32; 6]>>,
    pub nrm: Vec<Vec3>,
    /// Vertices on open or non-manifold edges are protected from smoothing shrinkage.
    pub boundary: Vec<bool>,
    /// Grab: vertices caught at the start, per mirrored side.
    pub grabbed: Vec<(u32, f32, Vec3)>,
    pub start: Vec3,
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
        Stroke { nb: m.neighbors(), nrm: m.vertex_normals(), boundary, grabbed: vec![], start }
    }
}
fn falloff(d: f32) -> f32 { let t = 1.0 - d.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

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
        let hit: Vec<(usize, f32)> = m.pos.iter().enumerate().filter_map(|(i, p)| {
            if !p.is_finite() { return None; }
            let d2 = p.distance_squared(center);
            (d2 < r * r).then(|| (i, falloff(d2.sqrt() / r) * strength))
        }).collect();
        if hit.is_empty() { continue; }

        let normal = hit.iter().filter_map(|(i, w)| st.nrm.get(*i).map(|n| *n * *w))
            .fold(Vec3::ZERO, |a, n| a + n).normalize_or(Vec3::Z);
        let total: f32 = hit.iter().map(|h| h.1).sum();
        if !total.is_finite() || total <= 1e-9 { continue; }
        let plane = hit.iter().map(|(i, w)| m.pos[*i] * *w).fold(Vec3::ZERO, |a, p| a + p) / total;

        let old: Vec<Option<Vec3>> = if b == Brush::Smooth {
            hit.iter().map(|(i, _)| {
                let neighbors = st.nb.get(*i)?;
                if neighbors.is_empty() { return None; }
                // Keep open borders and non-manifold seams stable. Ordinary Laplacian
                // smoothing pulls these vertices inward and visibly shrinks thin shells.
                if st.boundary.get(*i).copied().unwrap_or(false) {
                    return Some(m.pos[*i]);
                }
                let mut sum = Vec3::ZERO;
                let mut count = 0usize;
                for index in neighbors {
                    if let Some(p) = m.pos.get(*index as usize) { sum += *p; count += 1; }
                }
                if count == 0 { return None; }
                // Tangential relaxation smooths uneven vertex spacing while retaining
                // the surface's normal position, avoiding plain Laplacian shrinkage.
                let average = sum / count as f32;
                let normal = st.nrm.get(*i).copied().unwrap_or(Vec3::Z).normalize_or(Vec3::Z);
                let delta = average - m.pos[*i];
                Some(m.pos[*i] + delta - normal * delta.dot(normal))
            }).collect()
        } else { vec![] };

        for (k, (i, influence)) in hit.into_iter().enumerate() {
            let w = influence * if b == Brush::Mask { 1.0 } else { 1.0 - mask[i] };
            if w <= 1e-7 { continue; }
            let p = &mut m.pos[i];
            let k1 = r * 0.12 * w * sg;
            match b {
                Brush::Draw => *p += normal * k1,
                Brush::Clay => {
                    let h = (*p - plane).dot(normal);
                    *p += normal * ((r * 0.12 * sg - h).clamp(-r * 0.2, r * 0.2)) * w * 0.5;
                }
                Brush::Inflate => if let Some(n) = st.nrm.get(i) { *p += *n * k1; },
                Brush::Crease => {
                    let t = center - *p;
                    *p += (t - normal * t.dot(normal)) * w * 0.25 - normal * k1;
                }
                Brush::Smooth => if let Some(Some(target)) = old.get(k) { *p = p.lerp(*target, (w * 1.5).min(1.0)); },
                Brush::Flatten => *p -= normal * (*p - plane).dot(normal) * w * 0.6,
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
}
/// Refresh the geometric frame after a dab without rebuilding the topology cache.
pub fn refresh(m: &Mesh, st: &mut Stroke) {
    st.nrm = m.vertex_normals();
}
