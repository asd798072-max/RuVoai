//! Production mesh diagnostics. This module is read-only: it never changes user geometry.
use crate::mesh::Mesh;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeshDiagnostics {
    pub vertices: usize,
    pub edges: usize,
    pub faces: usize,
    pub triangles: usize,
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub degenerate_faces: usize,
    pub invalid_face_indices: usize,
    pub mismatched_uv_faces: usize,
    pub isolated_vertices: usize,
    pub non_finite_vertices: usize,
}
impl MeshDiagnostics {
    pub fn is_valid(&self) -> bool {
        self.invalid_face_indices == 0 && self.mismatched_uv_faces == 0
            && self.degenerate_faces == 0 && self.non_finite_vertices == 0
    }
    pub fn is_closed_manifold(&self) -> bool {
        self.is_valid() && self.boundary_edges == 0 && self.non_manifold_edges == 0
    }
}
impl Mesh {
    /// Inspect topology and geometry without mutating the mesh.
    pub fn diagnostics(&self) -> MeshDiagnostics {
        let mut d = MeshDiagnostics {
            vertices: self.pos.len(),
            faces: self.faces.len(),
            non_finite_vertices: self.pos.iter().filter(|p| !p.is_finite()).count(),
            ..Default::default()
        };
        let mut used = vec![false; self.pos.len()];
        let mut triangles = 0usize;
        for f in &self.faces {
            if f.v.len() < 3 { d.degenerate_faces += 1; }
            if f.uv.len() != f.v.len() { d.mismatched_uv_faces += 1; }
            if f.v.iter().any(|v| *v as usize >= self.pos.len()) {
                d.invalid_face_indices += 1;
                continue;
            }
            for v in &f.v { used[*v as usize] = true; }
            triangles += f.v.len().saturating_sub(2);
            let mut area2 = glam::Vec3::ZERO;
            if let Some(first) = f.v.first() {
                let origin = self.pos[*first as usize];
                for i in 1..f.v.len().saturating_sub(1) {
                    let a = self.pos[f.v[i] as usize] - origin;
                    let b = self.pos[f.v[i + 1] as usize] - origin;
                    area2 += a.cross(b);
                }
            }
            if !area2.is_finite() || area2.length_squared() <= 1.0e-16 {
                d.degenerate_faces += 1;
            }
        }
        d.triangles = triangles;
        d.isolated_vertices = used.iter().filter(|v| !**v).count();
        let edge_faces = self.edge_faces();
        d.edges = edge_faces.len() + self.loose.iter().filter(|e| !edge_faces.contains_key(&crate::mesh::ek(e[0], e[1]))).count();
        for linked in edge_faces.values() {
            match linked.len() {
                0 => {},
                1 => d.boundary_edges += 1,
                2 => {},
                _ => d.non_manifold_edges += 1,
            }
        }
        d
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh::Face, prims::{build, Prim}};
    #[test]
    fn closed_cube_reports_clean_manifold() {
        let m = build(Prim::Cube, &Prim::Cube.defaults());
        let d = m.diagnostics();
        assert_eq!(d.vertices, 8);
        assert_eq!(d.faces, 6);
        assert_eq!(d.boundary_edges, 0);
        assert_eq!(d.non_manifold_edges, 0);
        assert!(d.is_closed_manifold(), "{d:?}");
    }
    #[test]
    fn open_plane_reports_boundary_edges() {
        let m = build(Prim::Plane, &Prim::Plane.defaults());
        let d = m.diagnostics();
        assert_eq!(d.boundary_edges, 4);
        assert!(!d.is_closed_manifold());
    }
    #[test]
    fn malformed_face_is_reported_without_panicking() {
        let mut m = Mesh::default();
        m.pos.push(glam::Vec3::ZERO);
        m.faces.push(Face::new(&[0, 9, 0]));
        let d = m.diagnostics();
        assert_eq!(d.invalid_face_indices, 1);
        assert!(!d.is_valid());
    }
}
