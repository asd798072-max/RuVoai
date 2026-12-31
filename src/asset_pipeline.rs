//! Unified asset preparation pipeline.
//! Combines topology diagnostics, conservative cleanup, UV packing and LOD generation.
//! It is deterministic, non-destructive and suitable for running before export.
use crate::{mesh::{Face, Mesh}, mesh_analysis::MeshDiagnostics, production::{self, ProductionReport, UvPackReport}};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrepareOptions {
    pub pack_uvs: bool,
    pub uv_margin: f32,
    pub lod_ratios: [f32; 3],
}
impl Default for PrepareOptions {
    fn default() -> Self {
        Self { pack_uvs: true, uv_margin: 0.04, lod_ratios: [0.65, 0.35, 0.15] }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepairReport {
    pub removed_faces: usize,
    pub removed_loose_edges: usize,
    pub removed_vertices: usize,
    pub fixed_uv_faces: usize,
    pub removed_crease_edges: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetQuality {
    pub score: u8,
    pub topology: MeshDiagnostics,
    pub uv_coverage: f32,
    pub uv_degenerate_faces: usize,
    pub uv_out_of_bounds: usize,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedAsset {
    pub mesh: Mesh,
    pub repair: RepairReport,
    pub uv: Option<UvPackReport>,
    pub lods: Vec<Mesh>,
    pub quality: AssetQuality,
    pub production: ProductionReport,
}

/// Inspect without changing geometry. The score is a practical readiness indicator, not a certification.
pub fn inspect(mesh: &Mesh) -> AssetQuality {
    let report = production::analyze(mesh);
    let d = &report.topology;
    let mut score = 100i32;
    let mut notes = Vec::new();
    let penalty = |count: usize, weight: i32| (count as i32 * weight).min(45);
    score -= penalty(d.invalid_face_indices, 20);
    score -= penalty(d.degenerate_faces, 12);
    score -= penalty(d.non_finite_vertices, 20);
    score -= penalty(d.mismatched_uv_faces, 8);
    score -= penalty(d.non_manifold_edges, 5);
    score -= penalty(d.boundary_edges, 1);
    score -= penalty(report.uv_degenerate_faces, 4);
    score -= penalty(report.uv_out_of_bounds, 3);
    if d.isolated_vertices > 0 { notes.push(format!("{} isolated vertices", d.isolated_vertices)); }
    if d.boundary_edges > 0 { notes.push(format!("{} boundary edges", d.boundary_edges)); }
    if d.non_manifold_edges > 0 { notes.push(format!("{} non-manifold edges", d.non_manifold_edges)); }
    if d.degenerate_faces > 0 { notes.push(format!("{} degenerate faces", d.degenerate_faces)); }
    if d.invalid_face_indices > 0 { notes.push(format!("{} faces reference missing vertices", d.invalid_face_indices)); }
    if report.uv_degenerate_faces > 0 { notes.push(format!("{} UV-degenerate faces", report.uv_degenerate_faces)); }
    if report.uv_out_of_bounds > 0 { notes.push(format!("{} UV faces outside 0..1", report.uv_out_of_bounds)); }
    if notes.is_empty() { notes.push("No critical mesh or UV issues detected".into()); }
    AssetQuality {
        score: score.clamp(0, 100) as u8,
        topology: d.clone(),
        uv_coverage: report.uv_coverage,
        uv_degenerate_faces: report.uv_degenerate_faces,
        uv_out_of_bounds: report.uv_out_of_bounds,
        notes,
    }
}

/// Conservative cleanup. Keeps face materials, smoothing flags and valid corner UVs.
/// It never fills holes or guesses surface shape.
pub fn repair(mesh: &Mesh) -> (Mesh, RepairReport) {
    let mut out = mesh.clone();
    let mut report = RepairReport::default();
    let mut faces = Vec::with_capacity(out.faces.len());
    for face in &out.faces {
        let mut vertices = Vec::with_capacity(face.v.len());
        let mut uvs = Vec::with_capacity(face.v.len());
        for (i, &v) in face.v.iter().enumerate() {
            if v as usize >= out.pos.len() { continue; }
            if vertices.last().copied() == Some(v) { continue; }
            vertices.push(v);
            uvs.push(face.uv.get(i).copied().unwrap_or(glam::Vec2::ZERO));
        }
        if vertices.len() > 1 && vertices.first() == vertices.last() {
            vertices.pop();
            uvs.pop();
        }
        let valid = vertices.len() >= 3
            && vertices.iter().all(|v| out.pos[*v as usize].is_finite())
            && {
                let origin = out.pos[vertices[0] as usize];
                let mut area = glam::Vec3::ZERO;
                for i in 1..vertices.len()-1 {
                    area += (out.pos[vertices[i] as usize] - origin)
                        .cross(out.pos[vertices[i+1] as usize] - origin);
                }
                area.is_finite() && area.length_squared() > 1.0e-16
            };
        if !valid { report.removed_faces += 1; continue; }
        let mut fixed = Face::like(&vertices, face);
        if uvs.len() != vertices.len() || face.uv.len() != face.v.len() {
            report.fixed_uv_faces += 1;
        }
        fixed.uv = uvs.into_iter().collect();
        faces.push(fixed);
    }
    out.faces = faces;

    let mut loose = Vec::with_capacity(out.loose.len());
    for edge in &out.loose {
        if edge[0] as usize >= out.pos.len() || edge[1] as usize >= out.pos.len()
            || edge[0] == edge[1]
            || !out.pos[edge[0] as usize].is_finite()
            || !out.pos[edge[1] as usize].is_finite() {
            report.removed_loose_edges += 1;
        } else {
            loose.push(*edge);
        }
    }
    out.loose = loose;

    let mut used = vec![false; out.pos.len()];
    for face in &out.faces { for &v in &face.v { used[v as usize] = true; } }
    for edge in &out.loose { used[edge[0] as usize] = true; used[edge[1] as usize] = true; }
    let mut remap = vec![u32::MAX; out.pos.len()];
    let mut positions = Vec::with_capacity(out.pos.len());
    for (i, p) in out.pos.iter().enumerate() {
        if used[i] && p.is_finite() {
            remap[i] = positions.len() as u32;
            positions.push(*p);
        }
    }
    for face in &mut out.faces { for v in &mut face.v { *v = remap[*v as usize]; } }
    for edge in &mut out.loose { edge[0] = remap[edge[0] as usize]; edge[1] = remap[edge[1] as usize]; }
    let before = out.crease.len();
    out.crease = out.crease.iter().filter_map(|(edge, weight)| {
        let a = remap.get(edge[0] as usize).copied().unwrap_or(u32::MAX);
        let b = remap.get(edge[1] as usize).copied().unwrap_or(u32::MAX);
        if a == u32::MAX || b == u32::MAX || a == b || !weight.is_finite() || *weight < 0.0 {
            None
        } else { Some((crate::mesh::ek(a, b), *weight)) }
    }).collect();
    report.removed_crease_edges = before - out.crease.len();
    report.removed_vertices = out.pos.len() - positions.len();
    out.pos = positions;
    (out, report)
}

/// Full deterministic preparation. Source mesh is never modified; any failed stage returns an error.
pub fn prepare(mesh: &Mesh, options: PrepareOptions) -> Result<PreparedAsset, String> {
    if !options.uv_margin.is_finite() || !(0.0..0.25).contains(&options.uv_margin) {
        return Err("UV margin must be between 0 and 0.25.".into());
    }
    let (mut cleaned, repair_report) = repair(mesh);
    if cleaned.faces.is_empty() {
        return Err("Asset has no valid faces after cleanup.".into());
    }
    let uv = if options.pack_uvs {
        Some(production::pack_uv_islands(&mut cleaned, options.uv_margin)?)
    } else { None };
    let lods = production::generate_lods(&cleaned, &options.lod_ratios)?;
    let quality = inspect(&cleaned);
    let production = production::analyze(&cleaned);
    Ok(PreparedAsset { mesh: cleaned, repair: repair_report, uv, lods, quality, production })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims::{build, Prim};

    fn cube() -> Mesh { build(Prim::Cube, &Prim::Cube.defaults()) }

    #[test]
    fn inspection_scores_clean_cube_high() {
        let report = inspect(&cube());
        assert!(report.score >= 95, "{report:?}");
        assert!(report.topology.is_closed_manifold());
    }

    #[test]
    fn repair_removes_invalid_and_isolated_geometry_without_touching_source() {
        let mut source = cube();
        source.pos.push(glam::Vec3::splat(f32::NAN));
        source.pos.push(glam::Vec3::splat(99.0));
        source.faces.push(Face::new(&[0, 999, 1]));
        let before_positions = source.pos.len();
        let before_faces = source.faces.len();
        let before_nan = source.pos[8].x.is_nan();
        let (fixed, report) = repair(&source);
        // Vec3 contains NaN, so structural PartialEq is false even when the source is unchanged.
        assert_eq!(source.pos.len(), before_positions);
        assert_eq!(source.faces.len(), before_faces);
        assert_eq!(source.pos[8].x.is_nan(), before_nan);
        assert_eq!(report.removed_faces, 1);
        assert!(fixed.pos.iter().all(|p| p.is_finite()));
        assert_eq!(fixed.pos.len(), 8);
        assert!(fixed.diagnostics().is_valid());
    }

    #[test]
    fn repair_preserves_materials_smoothing_and_uv_corner_count() {
        let mut source = cube();
        source.faces[0].mat = 3;
        source.faces[0].smooth = true;
        source.faces[0].uv.clear();
        let (fixed, report) = repair(&source);
        assert_eq!(report.fixed_uv_faces, 1);
        assert_eq!(fixed.faces[0].mat, 3);
        assert!(fixed.faces[0].smooth);
        assert_eq!(fixed.faces[0].uv.len(), fixed.faces[0].v.len());
    }

    #[test]
    fn preparation_returns_clean_mesh_and_progressive_lods() {
        let source = cube();
        let prepared = prepare(&source, PrepareOptions::default()).unwrap();
        assert_eq!(source, cube());
        assert_eq!(prepared.lods.len(), 3);
        assert!(prepared.lods.iter().all(|m| m.diagnostics().is_valid()));
        assert!(prepared.quality.score >= 95);
    }

    #[test]
    fn preparation_rejects_bad_settings_without_mutation() {
        let source = cube();
        assert!(prepare(&source, PrepareOptions { uv_margin: f32::NAN, ..Default::default() }).is_err());
        assert_eq!(source, cube());
    }
}
