//! Production analysis and level-of-detail generation.
use crate::{mesh::Mesh, mesh_analysis::MeshDiagnostics, modifiers};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProductionReport {
    pub topology: MeshDiagnostics,
    pub surface_area: f64,
    pub signed_volume: f64,
    pub connected_components: usize,
    pub uv_coverage: f32,
    pub uv_area: f64,
    pub uv_degenerate_faces: usize,
    pub uv_out_of_bounds: usize,
    pub shortest_edge: f32,
    pub average_edge: f32,
    pub longest_edge: f32,
}

/// Read-only quality analysis. Damaged topology is reported without indexing through it.
pub fn analyze(mesh: &Mesh) -> ProductionReport {
    let topology = mesh.diagnostics();
    let uv_coverage = if mesh.faces.is_empty() { 0.0 } else {
        mesh.faces.iter().filter(|f| f.uv.len() == f.v.len() && f.uv.iter().all(|uv| uv.is_finite())).count() as f32 / mesh.faces.len() as f32
    };
    let mut report = ProductionReport { topology: topology.clone(), uv_coverage, ..Default::default() };
    for face in &mesh.faces {
        if face.uv.len() != face.v.len() || face.uv.len() < 3 || face.uv.iter().any(|uv| !uv.is_finite()) { continue; }
        if face.uv.iter().any(|uv| uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
            report.uv_out_of_bounds += 1;
        }
        let mut twice_area = 0.0f64;
        for i in 0..face.uv.len() {
            let a = face.uv[i];
            let b = face.uv[(i + 1) % face.uv.len()];
            twice_area += (a.x as f64) * (b.y as f64) - (b.x as f64) * (a.y as f64);
        }
        let area = twice_area.abs() * 0.5;
        report.uv_area += area;
        if area <= 1.0e-10 { report.uv_degenerate_faces += 1; }
    }
    if !topology.is_valid() { return report; }

    let (labels, components) = mesh.islands();
    let _ = labels;
    report.connected_components = components;
    report.signed_volume = mesh.volume() as f64;

    let tri = mesh.triangulated();
    report.surface_area = tri.faces.iter().filter(|f| f.v.len() == 3).map(|f| {
        let a = tri.pos[f.v[0] as usize];
        let b = tri.pos[f.v[1] as usize];
        let c = tri.pos[f.v[2] as usize];
        (b - a).cross(c - a).length() as f64 * 0.5
    }).sum();

    let lengths: Vec<f32> = mesh.edges().into_iter().map(|e| mesh.pos[e[0] as usize].distance(mesh.pos[e[1] as usize])).filter(|x| x.is_finite()).collect();
    if !lengths.is_empty() {
        report.shortest_edge = lengths.iter().copied().fold(f32::INFINITY, f32::min);
        report.longest_edge = lengths.iter().copied().fold(0.0, f32::max);
        report.average_edge = lengths.iter().sum::<f32>() / lengths.len() as f32;
    }
    report
}

/// Build up to four progressively lighter meshes. Source mesh is never modified.
pub fn generate_lods(mesh: &Mesh, ratios: &[f32]) -> Result<Vec<Mesh>, String> {
    if !mesh.diagnostics().is_valid() {
        return Err("Cannot generate LODs from a mesh with invalid topology.".into());
    }
    if ratios.is_empty() || ratios.len() > 4 {
        return Err("Choose between one and four LOD ratios.".into());
    }
    let mut previous = 1.0f32;
    let mut out = Vec::with_capacity(ratios.len());
    for ratio in ratios {
        if !ratio.is_finite() || !(0.05..1.0).contains(ratio) || *ratio >= previous {
            return Err("LOD ratios must be finite, descending values between 0.05 and 1.0.".into());
        }
        let lod = modifiers::decimate(mesh, *ratio);
        if !lod.diagnostics().is_valid() {
            return Err("LOD simplification produced invalid topology; no LODs were returned.".into());
        }
        out.push(lod);
        previous = *ratio;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims::{build, Prim};

    fn cube() -> Mesh { build(Prim::Cube, &Prim::Cube.defaults()) }

    #[test]
    fn production_report_measures_mesh_and_uv_readiness() {
        let m = cube();
        let report = analyze(&m);
        assert!(report.topology.is_closed_manifold());
        assert!((report.surface_area - 24.0).abs() < 0.01);
        assert!((report.signed_volume.abs() - 8.0).abs() < 0.01);
        assert_eq!(report.connected_components, 1);
        assert_eq!(report.uv_coverage, 1.0);
        assert_eq!(report.uv_degenerate_faces, 0);
        assert_eq!(report.uv_out_of_bounds, 0);
        assert!(report.uv_area > 0.0);
        assert!(report.shortest_edge > 0.0 && report.longest_edge >= report.shortest_edge);
    }

    #[test]
    fn lod_generation_is_non_destructive_and_validated() {
        let m = cube();
        let before = m.clone();
        let lods = generate_lods(&m, &[0.75, 0.5, 0.25]).unwrap();
        assert_eq!(m, before);
        assert_eq!(lods.len(), 3);
        assert!(lods.iter().all(|lod| lod.diagnostics().is_valid()));
        assert!(generate_lods(&m, &[0.5, 0.75]).is_err());
        assert!(generate_lods(&m, &[f32::NAN]).is_err());
    }
}
