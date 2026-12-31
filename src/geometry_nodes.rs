//! Small, deterministic procedural geometry graph core.
use crate::{mesh::Mesh, modifiers::{catmull_clark, Mod}, ops};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GeometryOp {
    Input,
    Transform { translation: Vec3, rotation: Vec3, scale: Vec3 },
    Subdivide { levels: u32 },
    Smooth { factor: f32, iterations: u32 },
    Array { count: u32, offset: Vec3, relative: bool },
    Mirror { axis: [bool; 3], merge: f32, clip: bool },
    Bevel { width: f32, segments: u32, angle: f32 },
    Displace { strength: f32, scale: f32, seed: u32 },
    Solidify { thickness: f32, offset: f32 },
    Decimate { ratio: f32 },
    Weld { distance: f32 },
    Cast { factor: f32 },
    Triangulate,
    Wireframe { thickness: f32 },
    Join,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeometryNode {
    pub id: u32,
    #[serde(default)]
    pub inputs: Vec<u32>,
    pub op: GeometryOp,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeometryGraph {
    pub nodes: Vec<GeometryNode>,
    pub output: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeometryAsset {
    pub name: String,
    pub graph: GeometryGraph,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphStats {
    pub evaluated_nodes: usize,
    pub output_vertices: usize,
    pub output_faces: usize,
}
impl GeometryGraph {
    pub fn validate(&self) -> Result<(), String> {
        if self.nodes.is_empty() { return Err("Geometry graph is empty".into()); }
        if self.nodes.len() > 512 { return Err("Geometry graph exceeds 512 nodes".into()); }
        let mut ids = HashSet::with_capacity(self.nodes.len());
        for n in &self.nodes {
            if !ids.insert(n.id) { return Err(format!("Duplicate node id {}", n.id)); }
            let expected = match &n.op {
                GeometryOp::Input => 0,
                GeometryOp::Join => if n.inputs.is_empty() { return Err(format!("Join node {} needs inputs", n.id)); } else { n.inputs.len() },
                _ => 1,
            };
            if n.inputs.len() != expected { return Err(format!("Node {} has invalid input count", n.id)); }
        }
        if !ids.contains(&self.output) { return Err("Graph output node does not exist".into()); }
        for n in &self.nodes {
            for input in &n.inputs {
                if !ids.contains(input) { return Err(format!("Node {} references missing input {}", n.id, input)); }
            }
        }
        let by_id: HashMap<u32, &GeometryNode> = self.nodes.iter().map(|n| (n.id, n)).collect();
        fn visit(id: u32, nodes: &HashMap<u32, &GeometryNode>, active: &mut HashSet<u32>, done: &mut HashSet<u32>) -> Result<(), String> {
            if done.contains(&id) { return Ok(()); }
            if !active.insert(id) { return Err(format!("Cycle detected at node {id}")); }
            for input in &nodes[&id].inputs { visit(*input, nodes, active, done)?; }
            active.remove(&id);
            done.insert(id);
            Ok(())
        }
        visit(self.output, &by_id, &mut HashSet::new(), &mut HashSet::new())
    }
    /// Evaluate the graph from an input mesh. The source mesh is never modified.
    pub fn evaluate(&self, source: &Mesh) -> Result<(Mesh, GraphStats), String> {
        self.validate()?;
        let by_id: HashMap<u32, &GeometryNode> = self.nodes.iter().map(|n| (n.id, n)).collect();
        fn run(id: u32, nodes: &HashMap<u32, &GeometryNode>, source: &Mesh, cache: &mut HashMap<u32, Mesh>) -> Result<Mesh, String> {
            if let Some(m) = cache.get(&id) { return Ok(m.clone()); }
            let node = nodes.get(&id).ok_or_else(|| format!("Missing node {id}"))?;
            let inputs: Vec<Mesh> = node.inputs.iter().map(|i| run(*i, nodes, source, cache)).collect::<Result<_,_>>()?;
            let out = match &node.op {
                GeometryOp::Input => source.clone(),
                GeometryOp::Transform { translation, rotation, scale } => {
                    if !translation.is_finite() || !rotation.is_finite() || !scale.is_finite() { return Err(format!("Node {id} has non-finite transform")); }
                    let mut m = inputs[0].clone();
                    let q = Quat::from_euler(glam::EulerRot::XYZ, rotation.x, rotation.y, rotation.z);
                    m.transform(Mat4::from_scale_rotation_translation(*scale, q, *translation));
                    m
                }
                GeometryOp::Subdivide { levels } => {
                    let mut m = inputs[0].clone();
                    for _ in 0..(*levels).min(4) { m = catmull_clark(&m); }
                    m
                }
                GeometryOp::Smooth { factor, iterations } => {
                    if !factor.is_finite() { return Err(format!("Node {id} has non-finite smooth factor")); }
                    let mut m = inputs[0].clone();
                    ops::smooth_verts(&mut m, None, factor.clamp(0.0, 1.0), (*iterations).min(100));
                    m
                }
                GeometryOp::Array { count, offset, relative } => {
                    if !offset.is_finite() { return Err(format!("Node {id} has non-finite array offset")); }
                    Mod::Array { count: (*count).clamp(1, 100), offset: *offset, relative: *relative }.apply(&inputs[0], None)
                }
                GeometryOp::Mirror { axis, merge, clip } => {
                    if !merge.is_finite() || *merge < 0.0 { return Err(format!("Node {id} has invalid mirror merge distance")); }
                    Mod::Mirror { axis: *axis, merge: merge.min(1.0), clip: *clip }.apply(&inputs[0], None)
                }
                GeometryOp::Bevel { width, segments, angle } => {
                    if !width.is_finite() || !angle.is_finite() || *width < 0.0 { return Err(format!("Node {id} has invalid bevel settings")); }
                    Mod::Bevel { width: *width, segs: (*segments).clamp(1, 12), angle: angle.clamp(0.0, 180.0) }.apply(&inputs[0], None)
                }
                GeometryOp::Displace { strength, scale, seed } => {
                    if !strength.is_finite() || !scale.is_finite() || *scale <= 0.0 { return Err(format!("Node {id} has invalid displacement settings")); }
                    Mod::Displace { strength: strength.clamp(-100.0, 100.0), scale: scale.clamp(0.001, 10000.0), seed: *seed }.apply(&inputs[0], None)
                }
                GeometryOp::Solidify { thickness, offset } => {
                    if !thickness.is_finite() || !offset.is_finite() { return Err(format!("Node {id} has non-finite solidify settings")); }
                    Mod::Solidify { thickness: thickness.clamp(-100.0, 100.0), offset: offset.clamp(-1.0, 1.0) }.apply(&inputs[0], None)
                }
                GeometryOp::Decimate { ratio } => {
                    if !ratio.is_finite() || !(0.01..=1.0).contains(ratio) { return Err(format!("Node {id} has invalid decimate ratio")); }
                    Mod::Decimate { ratio: *ratio }.apply(&inputs[0], None)
                }
                GeometryOp::Weld { distance } => {
                    if !distance.is_finite() || *distance < 0.0 { return Err(format!("Node {id} has invalid weld distance")); }
                    Mod::Weld { dist: distance.min(100.0) }.apply(&inputs[0], None)
                }
                GeometryOp::Cast { factor } => {
                    if !factor.is_finite() { return Err(format!("Node {id} has invalid cast factor")); }
                    Mod::Cast { factor: factor.clamp(0.0, 1.0) }.apply(&inputs[0], None)
                }
                GeometryOp::Triangulate => Mod::Triangulate.apply(&inputs[0], None),
                GeometryOp::Wireframe { thickness } => {
                    if !thickness.is_finite() || *thickness <= 0.0 { return Err(format!("Node {id} has invalid wireframe thickness")); }
                    Mod::Wireframe { thickness: thickness.clamp(0.0001, 100.0) }.apply(&inputs[0], None)
                }
                GeometryOp::Join => {
                    let mut m = inputs[0].clone();
                    for next in inputs.iter().skip(1) { m.append(next, 0); }
                    m
                }
            };
            if out.pos.len() > 2_000_000 || out.faces.len() > 2_000_000 {
                return Err(format!("Node {id} exceeds the 2,000,000-element geometry safety limit"));
            }
            cache.insert(id, out.clone());
            Ok(out)
        }
        let mut cache = HashMap::new();
        let output = run(self.output, &by_id, source, &mut cache)?;
        let stats = GraphStats { evaluated_nodes: cache.len(), output_vertices: output.pos.len(), output_faces: output.faces.len() };
        Ok((output, stats))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prims::{build, Prim};
    fn cube() -> Mesh { build(Prim::Cube, &Prim::Cube.defaults()) }
    #[test]
    fn graph_evaluates_non_destructive_subdivision_chain() {
        let graph = GeometryGraph { nodes: vec![
            GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
            GeometryNode { id: 2, inputs: vec![1], op: GeometryOp::Subdivide { levels: 1 } },
            GeometryNode { id: 3, inputs: vec![2], op: GeometryOp::Transform { translation: Vec3::new(2.0,0.0,0.0), rotation: Vec3::ZERO, scale: Vec3::ONE } },
        ], output: 3 };
        let source = cube();
        let before = source.clone();
        let (out, stats) = graph.evaluate(&source).unwrap();
        assert_eq!(source, before);
        assert_eq!(stats.evaluated_nodes, 3);
        assert!(out.faces.len() > source.faces.len());
        assert!(out.pos.iter().all(|p| p.x > 0.9));
    }
    #[test]
    fn graph_rejects_cycles_and_missing_inputs() {
        let cycle = GeometryGraph { nodes: vec![
            GeometryNode { id: 1, inputs: vec![2], op: GeometryOp::Smooth { factor: 0.2, iterations: 1 } },
            GeometryNode { id: 2, inputs: vec![1], op: GeometryOp::Smooth { factor: 0.2, iterations: 1 } },
        ], output: 1 };
        assert!(cycle.validate().unwrap_err().contains("Cycle"));
        let missing = GeometryGraph { nodes: vec![GeometryNode { id: 1, inputs: vec![8], op: GeometryOp::Smooth { factor: 0.2, iterations: 1 } }], output: 1 };
        assert!(missing.validate().unwrap_err().contains("missing input"));
    }
    #[test]
    fn procedural_nodes_array_mirror_and_solidify() {
        let source = cube();
        let graph = GeometryGraph { nodes: vec![
            GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
            GeometryNode { id: 2, inputs: vec![1], op: GeometryOp::Array { count: 3, offset: Vec3::new(2.0,0.0,0.0), relative: false } },
        ], output: 2 };
        let (array, stats) = graph.evaluate(&source).unwrap();
        assert_eq!(stats.output_faces, source.faces.len() * 3);
        assert_eq!(array.pos.len(), source.pos.len() * 3);
        let solid = GeometryGraph { nodes: vec![
            GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
            GeometryNode { id: 2, inputs: vec![1], op: GeometryOp::Solidify { thickness: 0.1, offset: -1.0 } },
        ], output: 2 };
        let (thick, _) = solid.evaluate(&build(Prim::Plane, &Prim::Plane.defaults())).unwrap();
        assert!(thick.diagnostics().is_valid());
    }
    #[test]
    fn graph_rejects_non_finite_parameters() {
        let bad = GeometryGraph { nodes: vec![
            GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
            GeometryNode { id: 2, inputs: vec![1], op: GeometryOp::Displace { strength: f32::NAN, scale: 1.0, seed: 0 } },
        ], output: 2 };
        assert!(bad.evaluate(&cube()).unwrap_err().contains("invalid displacement"));
    }
    #[test]
    fn graph_adds_decimate_weld_cast_triangulate_and_wireframe_nodes() {
        let source = cube();
        let make = |op| GeometryGraph {
            nodes: vec![
                GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
                GeometryNode { id: 2, inputs: vec![1], op },
            ],
            output: 2,
        };
        let (tri, _) = make(GeometryOp::Triangulate).evaluate(&source).unwrap();
        assert!(tri.faces.iter().all(|face| face.v.len() == 3));
        let (dec, _) = make(GeometryOp::Decimate { ratio: 0.65 }).evaluate(&source).unwrap();
        assert!(dec.diagnostics().is_valid());
        let (weld, _) = make(GeometryOp::Weld { distance: 0.0001 }).evaluate(&source).unwrap();
        assert!(weld.diagnostics().is_valid());
        let (cast, _) = make(GeometryOp::Cast { factor: 0.5 }).evaluate(&source).unwrap();
        assert!(cast.diagnostics().is_valid());
        let (wire, _) = make(GeometryOp::Wireframe { thickness: 0.025 }).evaluate(&source).unwrap();
        assert!(wire.diagnostics().is_valid());
    }

    #[test]
    fn graph_rejects_invalid_new_node_parameters() {
        let bad = [
            GeometryOp::Decimate { ratio: f32::NAN },
            GeometryOp::Weld { distance: -1.0 },
            GeometryOp::Cast { factor: f32::INFINITY },
            GeometryOp::Wireframe { thickness: 0.0 },
        ];
        for op in bad {
            let graph = GeometryGraph {
                nodes: vec![
                    GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
                    GeometryNode { id: 2, inputs: vec![1], op },
                ],
                output: 2,
            };
            assert!(graph.evaluate(&cube()).is_err());
        }
    }

    #[test]
    fn graph_join_combines_branches() {
        let graph = GeometryGraph { nodes: vec![
            GeometryNode { id: 1, inputs: vec![], op: GeometryOp::Input },
            GeometryNode { id: 2, inputs: vec![1], op: GeometryOp::Transform { translation: Vec3::X * 3.0, rotation: Vec3::ZERO, scale: Vec3::ONE } },
            GeometryNode { id: 3, inputs: vec![1], op: GeometryOp::Transform { translation: Vec3::NEG_X * 3.0, rotation: Vec3::ZERO, scale: Vec3::ONE } },
            GeometryNode { id: 4, inputs: vec![2,3], op: GeometryOp::Join },
        ], output: 4 };
        let (out, stats) = graph.evaluate(&cube()).unwrap();
        assert_eq!(stats.evaluated_nodes, 4);
        assert_eq!(out.faces.len(), 12);
    }
}
