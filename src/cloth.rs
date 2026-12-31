//! Deterministic mass-spring cloth draping for open sheet meshes.
//! This is a basic offline drape solver: it does not implement self-collision or tearing.
use crate::mesh::{ek, Mesh};
use glam::Vec3;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
pub struct ClothConfig {
    pub gravity: Vec3,
    pub wind: Vec3,
    pub damping: f32,
    pub stiffness: f32,
    pub iterations: u32,
    pub floor_z: Option<f32>,
}
impl Default for ClothConfig {
    fn default() -> Self {
        Self { gravity: Vec3::new(0.0, 0.0, -9.81), wind: Vec3::new(0.7, 0.0, 0.0), damping: 0.015, stiffness: 0.88, iterations: 10, floor_z: None }
    }
}

#[derive(Clone, Copy)]
struct Constraint { a: usize, b: usize, rest: f32, stiffness: f32 }

/// Simulate an open mesh sheet and return a deformed copy. The pinned slice contains fixed vertex indices.
pub fn simulate(mesh: &Mesh, pinned: &[u32], config: ClothConfig, frames: u32) -> Result<Mesh, String> {
    let diagnostics = mesh.diagnostics();
    if !diagnostics.is_valid() { return Err("Cloth input has invalid mesh topology.".into()); }
    if mesh.faces.is_empty() || diagnostics.boundary_edges == 0 {
        return Err("Cloth draping expects an open sheet mesh with boundary edges.".into());
    }
    if mesh.pos.len() < 4 || mesh.pos.len() > 50_000 || mesh.faces.len() > 100_000 {
        return Err("Cloth input must contain 4–50,000 vertices and at most 100,000 faces.".into());
    }
    if frames == 0 || frames > 600 { return Err("Cloth simulation supports 1–600 frames.".into()); }
    if !config.gravity.is_finite() || !config.wind.is_finite() || !config.damping.is_finite() || !config.stiffness.is_finite() || config.floor_z.is_some_and(|z| !z.is_finite()) {
        return Err("Cloth settings must contain finite values.".into());
    }

    let mut fixed = vec![false; mesh.pos.len()];
    for &v in pinned {
        if v as usize >= fixed.len() { return Err(format!("Pinned vertex {v} does not exist.")); }
        fixed[v as usize] = true;
    }
    if !fixed.iter().any(|x| *x) || fixed.iter().all(|x| *x) {
        return Err("Pin at least one, but not all, cloth vertices.".into());
    }

    let mut constraints = Vec::new();
    let mut seen = HashSet::new();
    let stiffness = config.stiffness.clamp(0.05, 1.0);
    for [a, b] in mesh.edges() {
        if seen.insert(ek(a, b)) {
            let rest = mesh.pos[a as usize].distance(mesh.pos[b as usize]);
            if rest > 1e-8 { constraints.push(Constraint { a: a as usize, b: b as usize, rest, stiffness }); }
        }
    }
    // Quad diagonals provide shear resistance without changing the source topology.
    for face in &mesh.faces {
        if face.v.len() == 4 {
            for (a, b) in [(face.v[0], face.v[2]), (face.v[1], face.v[3])] {
                if seen.insert(ek(a, b)) {
                    let rest = mesh.pos[a as usize].distance(mesh.pos[b as usize]);
                    if rest > 1e-8 { constraints.push(Constraint { a: a as usize, b: b as usize, rest, stiffness: stiffness * 0.55 }); }
                }
            }
        }
    }

    let mut positions = mesh.pos.clone();
    let mut previous = positions.clone();
    let damping = config.damping.clamp(0.0, 0.25);
    let iterations = config.iterations.clamp(1, 32) as usize;
    let dt = 1.0 / 60.0;
    for _ in 0..frames {
        for i in 0..positions.len() {
            if fixed[i] { continue; }
            let current = positions[i];
            let velocity = (current - previous[i]) * (1.0 - damping);
            previous[i] = current;
            positions[i] = current + velocity + (config.gravity + config.wind) * (dt * dt);
            if let Some(floor) = config.floor_z {
                if positions[i].z < floor {
                    positions[i].z = floor;
                    previous[i].z = floor;
                }
            }
        }
        for _ in 0..iterations {
            for c in &constraints {
                let delta = positions[c.b] - positions[c.a];
                let length = delta.length();
                if length < 1e-8 || !length.is_finite() { continue; }
                let wa = if fixed[c.a] { 0.0 } else { 1.0 };
                let wb = if fixed[c.b] { 0.0 } else { 1.0 };
                let sum = wa + wb;
                if sum == 0.0 { continue; }
                let correction = delta * (((length - c.rest) / length) * c.stiffness / sum);
                positions[c.a] += correction * wa;
                positions[c.b] -= correction * wb;
            }
        }
    }
    if positions.iter().any(|p| !p.is_finite()) { return Err("Cloth simulation became numerically unstable; source mesh was not changed.".into()); }
    let mut result = mesh.clone();
    result.pos = positions;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Face;

    fn sheet() -> Mesh {
        let mut m = Mesh::default();
        m.pos = vec![Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 0.0), Vec3::new(-1.0, 2.0, 0.0)];
        m.faces.push(Face::new(&[0, 1, 2, 3]));
        m
    }

    #[test]
    fn pinned_edge_stays_fixed_while_free_edge_drapes() {
        let m = sheet();
        let out = simulate(&m, &[2, 3], ClothConfig { wind: Vec3::ZERO, ..Default::default() }, 48).unwrap();
        assert_eq!(out.pos[2], m.pos[2]);
        assert_eq!(out.pos[3], m.pos[3]);
        assert!(out.pos[0].z < -0.01 || out.pos[1].z < -0.01);
        assert_eq!(m.pos[0].z, 0.0);
    }

    #[test]
    fn rejects_invalid_pin_sets_and_closed_meshes() {
        let m = sheet();
        assert!(simulate(&m, &[], ClothConfig::default(), 4).is_err());
        assert!(simulate(&m, &[0, 1, 2, 3], ClothConfig::default(), 4).is_err());
        let mut closed = m.clone();
        closed.faces.push(Face::new(&[0, 3, 2, 1]));
        assert!(simulate(&closed, &[2], ClothConfig::default(), 4).is_err());
    }
}
