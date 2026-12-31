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


/// Result of deterministic, non-overlapping UV island packing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UvPackReport {
    pub islands: usize,
    pub faces: usize,
}

/// Pack connected UV islands into a unit square. Face-to-face continuity is
/// detected from matching UVs along shared mesh edges. Island shape and
/// relative texel scale are preserved; only translation and uniform scale
/// are applied. A regular grid makes the result deterministic and guarantees
/// that separate islands cannot overlap.
pub fn pack_uv_islands(mesh: &mut Mesh, margin: f32) -> Result<UvPackReport, String> {
    use glam::Vec2;
    use std::collections::HashMap;

    if !margin.is_finite() || !(0.0..0.25).contains(&margin) {
        return Err("UV pack margin must be finite and between 0 and 0.25.".into());
    }
    if mesh.faces.iter().any(|f| f.uv.len() != f.v.len() || f.uv.len() < 3
        || f.uv.iter().any(|uv| !uv.is_finite())) {
        return Err("Every face must have at least three finite UV corners before packing.".into());
    }
    if mesh.faces.is_empty() {
        return Err("The selected mesh has no faces to pack.".into());
    }

    // Record each face's UV coordinates at both ends of every shared edge.
    let mut edge_users: HashMap<[u32; 2], Vec<(usize, Vec2, Vec2)>> = HashMap::new();
    for (face_id, face) in mesh.faces.iter().enumerate() {
        for i in 0..face.v.len() {
            let a = face.v[i];
            let b = face.v[(i + 1) % face.v.len()];
            let ua = face.uv[i];
            let ub = face.uv[(i + 1) % face.v.len()];
            let key = crate::mesh::ek(a, b);
            let (first, second) = if a <= b { (ua, ub) } else { (ub, ua) };
            edge_users.entry(key).or_default().push((face_id, first, second));
        }
    }

    let mut links = vec![Vec::<usize>::new(); mesh.faces.len()];
    for users in edge_users.values() {
        for i in 0..users.len() {
            for j in (i + 1)..users.len() {
                let (fa, a0, a1) = users[i];
                let (fb, b0, b1) = users[j];
                if (a0.distance(b0) <= 1.0e-5 && a1.distance(b1) <= 1.0e-5)
                    || (a0.distance(b1) <= 1.0e-5 && a1.distance(b0) <= 1.0e-5) {
                    links[fa].push(fb);
                    links[fb].push(fa);
                }
            }
        }
    }

    let mut visited = vec![false; mesh.faces.len()];
    let mut islands = Vec::<Vec<usize>>::new();
    for start in 0..mesh.faces.len() {
        if visited[start] { continue; }
        visited[start] = true;
        let mut stack = vec![start];
        let mut island = Vec::new();
        while let Some(face) = stack.pop() {
            island.push(face);
            for &next in &links[face] {
                if !visited[next] {
                    visited[next] = true;
                    stack.push(next);
                }
            }
        }
        islands.push(island);
    }

    // Stable sort by descending UV height, then width, to make layout repeatable.
    let mut bounds = Vec::with_capacity(islands.len());
    for island in &islands {
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for &face_id in island {
            for uv in &mesh.faces[face_id].uv {
                lo = lo.min(*uv);
                hi = hi.max(*uv);
            }
        }
        bounds.push((lo, hi));
    }
    let mut order: Vec<usize> = (0..islands.len()).collect();
    order.sort_by(|&a, &b| {
        let sa = bounds[a].1 - bounds[a].0;
        let sb = bounds[b].1 - bounds[b].0;
        sb.y.total_cmp(&sa.y).then_with(|| sb.x.total_cmp(&sa.x)).then(a.cmp(&b))
    });

    let grid = (islands.len() as f32).sqrt().ceil() as usize;
    let cell = 1.0 / grid as f32;
    let inset = margin * cell;
    let available = (cell - 2.0 * inset).max(1.0e-6);
    for (slot, island_id) in order.into_iter().enumerate() {
        let col = slot % grid;
        let row = slot / grid;
        let (lo, hi) = bounds[island_id];
        let size = hi - lo;
        let safe_size = size.max(Vec2::splat(1.0e-6));
        let scale = (available / safe_size.x).min(available / safe_size.y);
        let center = Vec2::new(
            col as f32 * cell + cell * 0.5,
            row as f32 * cell + cell * 0.5,
        );
        let source_center = (lo + hi) * 0.5;
        for &face_id in &islands[island_id] {
            for uv in &mut mesh.faces[face_id].uv {
                *uv = (*uv - source_center) * scale + center;
            }
        }
    }

    Ok(UvPackReport { islands: islands.len(), faces: mesh.faces.len() })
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
    fn uv_packing_is_deterministic_bounded_and_non_overlapping_by_island_cells() {
        let mut mesh = cube();
        let before = mesh.clone();
        let report = pack_uv_islands(&mut mesh, 0.08).unwrap();
        assert!(report.islands > 0);
        assert_eq!(report.faces, mesh.faces.len());
        assert_ne!(mesh, before);
        for face in &mesh.faces {
            assert!(face.uv.iter().all(|uv| uv.is_finite()
                && uv.x >= -1.0e-5 && uv.x <= 1.0 + 1.0e-5
                && uv.y >= -1.0e-5 && uv.y <= 1.0 + 1.0e-5));
        }
        let mut again = before;
        assert_eq!(pack_uv_islands(&mut again, 0.08).unwrap(), report);
        assert_eq!(again, mesh);
    }

    #[test]
    fn uv_packing_rejects_invalid_input_without_mutating_it() {
        let mut mesh = cube();
        let before = mesh.clone();
        assert!(pack_uv_islands(&mut mesh, f32::NAN).is_err());
        assert_eq!(mesh, before);
        assert!(pack_uv_islands(&mut mesh, 0.25).is_err());
        assert_eq!(mesh, before);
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
