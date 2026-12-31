//! Integrated production tools: material graphs, scene diagnostics, asset library helpers and procedural blockouts.
use crate::{mesh::{Face, Mesh}, scene::{Material, Scene}};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MaterialNodeOp {
    Color([f32; 4]),
    Metallic(f32),
    Roughness(f32),
    Emission(f32),
    Output,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaterialNode { pub id: u32, pub op: MaterialNodeOp }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MaterialGraph { pub nodes: Vec<MaterialNode>, pub links: Vec<(u32,u32)>, pub output: u32 }
impl MaterialGraph {
    pub fn validate(&self) -> Result<(),String> {
        if self.nodes.is_empty() || self.nodes.len()>128 { return Err("A material graph needs 1–128 nodes.".into()); }
        let mut ids=HashSet::new();
        for n in &self.nodes { if !ids.insert(n.id) { return Err("Material graph contains duplicate node IDs.".into()); } }
        if !ids.contains(&self.output) { return Err("Material graph output is missing.".into()); }
        let mut incoming=HashMap::<u32,usize>::new();
        let mut edges=HashMap::<u32,Vec<u32>>::new();
        for (a,b) in &self.links {
            if !ids.contains(a)||!ids.contains(b)||a==b { return Err("Material graph has an invalid connection.".into()); }
            *incoming.entry(*b).or_default()+=1;
            if incoming[b]>1 { return Err("Each material node accepts one input in this version.".into()); }
            edges.entry(*a).or_default().push(*b);
        }
        fn visit(id:u32, edges:&HashMap<u32,Vec<u32>>, active:&mut HashSet<u32>, done:&mut HashSet<u32>)->bool {
            if active.contains(&id){return false} if done.contains(&id){return true}
            active.insert(id);
            if edges.get(&id).is_some_and(|v|v.iter().any(|n|!visit(*n,edges,active,done))){return false}
            active.remove(&id); done.insert(id); true
        }
        let(mut active,mut done)=(HashSet::new(),HashSet::new());
        for id in ids { if !visit(id,&edges,&mut active,&mut done){return Err("Material graph contains a cycle.".into())} }
        Ok(())
    }
    pub fn evaluate(&self, base:&Material)->Result<Material,String>{
        self.validate()?;
        let mut out=base.clone();
        let mut reachable=HashSet::new();
        let mut stack=vec![self.output];
        while let Some(id)=stack.pop(){if reachable.insert(id){for (a,b) in &self.links {if *b==id{stack.push(*a)}}}}
        for n in &self.nodes {
            if !reachable.contains(&n.id){continue}
            match &n.op {
                MaterialNodeOp::Color(c)=>{if c.iter().all(|v|v.is_finite()){out.color=(*c).map(|v|v.clamp(0.0,1.0));}else{return Err("Material color contains a non-finite value.".into())}},
                MaterialNodeOp::Metallic(v)=>{if !v.is_finite(){return Err("Metallic must be finite.".into())}out.metallic=(*v).clamp(0.0,1.0)},
                MaterialNodeOp::Roughness(v)=>{if !v.is_finite(){return Err("Roughness must be finite.".into())}out.roughness=(*v).clamp(0.0,1.0)},
                MaterialNodeOp::Emission(v)=>{if !v.is_finite(){return Err("Emission must be finite.".into())}out.emission=(*v).clamp(0.0,20.0)},
                MaterialNodeOp::Output=>{},
            }
        }
        Ok(out)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialGraphAsset { pub name:String, pub graph:MaterialGraph }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialAsset { pub name:String, pub material:Material }
#[derive(Clone, Debug, PartialEq)]
pub struct SceneDiagnostic { pub object:String, pub severity:&'static str, pub message:String }
pub fn diagnose(scene:&Scene)->Vec<SceneDiagnostic>{
    let mut out=Vec::new();
    let mut names=HashSet::new();
    for o in &scene.objects {
        if !names.insert(o.name.to_lowercase()){out.push(SceneDiagnostic{object:o.name.clone(),severity:"Warning",message:"Object name is duplicated.".into()});}
        if !o.pos.is_finite()||!o.rot.is_finite()||!o.scale.is_finite(){out.push(SceneDiagnostic{object:o.name.clone(),severity:"Error",message:"Transform contains a non-finite value.".into()});}
        if o.scale.abs().min_element()<1.0e-8{out.push(SceneDiagnostic{object:o.name.clone(),severity:"Warning",message:"Object has a near-zero scale axis.".into()});}
        if !o.soft(){
            let d=o.mesh.diagnostics();
            if !d.is_valid(){out.push(SceneDiagnostic{object:o.name.clone(),severity:"Error",message:format!("Mesh topology invalid: {} bad indices, {} degenerate faces, {} non-finite vertices.",d.invalid_face_indices,d.degenerate_faces,d.non_finite_vertices)});}
        }
        for m in &o.mats {
            if !m.metallic.is_finite()||!m.roughness.is_finite()||!m.emission.is_finite()||m.color.iter().any(|v|!v.is_finite()){
                out.push(SceneDiagnostic{object:o.name.clone(),severity:"Error",message:format!("Material '{}' contains non-finite values.",m.name)});
            }
        }
        for md in &o.mods { if let crate::modifiers::Mod::Boolean{target:Some(id),..}=&md.m {if scene.get(*id).is_none(){out.push(SceneDiagnostic{object:o.name.clone(),severity:"Warning",message:"Boolean modifier references a missing object.".into()});}}}
    }
    out
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct PerformanceSnapshot { pub objects:usize,pub vertices:usize,pub faces:usize,pub triangles:usize,pub modifiers:usize,pub materials:usize,pub estimated_mesh_bytes:usize }
pub fn performance(scene:&Scene)->PerformanceSnapshot{
    let mut p=PerformanceSnapshot{objects:scene.objects.len(),..Default::default()};
    for o in &scene.objects {p.vertices+=o.mesh.pos.len();p.faces+=o.mesh.faces.len();p.triangles+=o.mesh.tri_count();p.modifiers+=o.mods.len();p.materials+=o.mats.len();p.estimated_mesh_bytes+=o.mesh.pos.len()*12+o.mesh.faces.iter().map(|f|f.v.len()*8+f.uv.len()*8).sum::<usize>();}
    p
}
/// Create a safe, editable architectural massing blockout from simple cuboids.
pub fn building_blockout(floors:u32, footprint:Vec2)->Result<Mesh,String>{
    if floors==0||floors>80||!footprint.is_finite()||footprint.min_element()<=0.1||footprint.max_element()>500.0{return Err("Choose 1–80 floors and a finite footprint between 0.1 and 500 units.".into())}
    let mut m=Mesh::default();
    let h=3.2f32;
    for floor in 0..floors {
        let z=floor as f32*h;
        let x=footprint.x*0.5;let y=footprint.y*0.5;let b=m.pos.len() as u32;
        m.pos.extend([Vec3::new(-x,-y,z),Vec3::new(x,-y,z),Vec3::new(x,y,z),Vec3::new(-x,y,z),Vec3::new(-x,-y,z+h),Vec3::new(x,-y,z+h),Vec3::new(x,y,z+h),Vec3::new(-x,y,z+h)]);
        for v in [[0,3,2,1],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]] {m.faces.push(Face::new(&v.map(|i|b+i)));}
    }
    Ok(m)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn material_graph_evaluates_and_rejects_cycles(){
  let g=MaterialGraph{nodes:vec![MaterialNode{id:1,op:MaterialNodeOp::Color([0.2,0.4,0.8,1.])},MaterialNode{id:2,op:MaterialNodeOp::Metallic(0.8)},MaterialNode{id:3,op:MaterialNodeOp::Output}],links:vec![(1,2),(2,3)],output:3};
  let m=g.evaluate(&Material::default()).unwrap();assert!((m.metallic-0.8).abs()<1e-6);assert!((m.color[2]-0.8).abs()<1e-6);
  let mut bad=g.clone();bad.links.push((3,1));assert!(bad.validate().is_err());
 }
 #[test] fn building_blockout_is_valid_and_bounded(){let m=building_blockout(5,Vec2::new(12.,18.)).unwrap();assert_eq!(m.faces.len(),30);assert!(m.diagnostics().is_valid());assert!(building_blockout(0,Vec2::ONE).is_err());}
}
