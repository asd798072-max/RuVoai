//! Small, deterministic procedural geometry graph core.
use crate::{mesh::Mesh, modifiers::catmull_clark, ops};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GeometryOp {
    Input,
    Transform { translation: Vec3, rotation: Vec3, scale: Vec3 },
    Subdivide { levels: u32 },
    Smooth { factor: f32, iterations: u32 },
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
                GeometryOp::Join => {
                    let mut m = inputs[0].clone();
                    for next in inputs.iter().skip(1) { m.append(next, 0); }
                    m
                }
            };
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
