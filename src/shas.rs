pub fn code() -> String {
    String::from(r##"
step(#{op:"add",shape:"Cube",name:"Shas chassis",position:[0.0,0.0,0.72],size:[1.85,4.75,0.28],color:"#252B30",metallic:0.65,roughness:0.48});
step(#{op:"add",shape:"Cube",name:"Shas lower body",position:[0.0,0.0,1.02],size:[2.12,5.05,0.55],color:"#657D55",metallic:0.22,roughness:0.62});
step(#{op:"add",shape:"Cube",name:"Front hood",position:[0.0,-1.78,1.39],size:[2.08,1.32,0.24],color:"#718B5B",roughness:0.5});
step(#{op:"add",shape:"Cube",name:"Cabin shell",position:[0.0,-0.66,1.91],size:[1.98,2.05,1.28],color:"#718B5B",roughness:0.55});
step(#{op:"add",shape:"Cube",name:"Cabin roof",position:[0.0,-0.66,2.59],size:[2.02,2.12,0.16],color:"#596F49",roughness:0.55});
step(#{op:"add",shape:"Cube",name:"Windshield",position:[0.0,-1.705,1.99],size:[1.67,0.035,0.76],color:"#263D49",metallic:0.25,roughness:0.22});
step(#{op:"add",shape:"Cube",name:"Rear cabin glass",position:[0.0,0.39,1.99],size:[1.62,0.035,0.68],color:"#263D49",metallic:0.2,roughness:0.24});
step(#{op:"add",shape:"Cube",name:"Left side window",position:[-1.005,-0.66,2.02],size:[0.035,1.0,0.72],color:"#263D49",metallic:0.2,roughness:0.22});
step(#{op:"add",shape:"Cube",name:"Right side window",position:[1.005,-0.66,2.02],size:[0.035,1.0,0.72],color:"#263D49",metallic:0.2,roughness:0.22});
step(#{op:"add",shape:"Cube",name:"Pickup bed floor",position:[0.0,1.54,1.34],size:[1.82,1.72,0.18],color:"#596F49",roughness:0.68});
step(#{op:"add",shape:"Cube",name:"Bed left wall",position:[-0.94,1.55,1.58],size:[0.13,1.78,0.48],color:"#718B5B",roughness:0.6});
step(#{op:"add",shape:"Cube",name:"Bed right wall",position:[0.94,1.55,1.58],size:[0.13,1.78,0.48],color:"#718B5B",roughness:0.6});
step(#{op:"add",shape:"Cube",name:"Tailgate",position:[0.0,2.43,1.57],size:[1.88,0.13,0.48],color:"#718B5B",roughness:0.6});
step(#{op:"add",shape:"Cube",name:"Front bumper",position:[0.0,-2.62,0.91],size:[2.22,0.22,0.24],color:"#30363A",metallic:0.72,roughness:0.4});
step(#{op:"add",shape:"Cube",name:"Rear bumper",position:[0.0,2.58,0.91],size:[2.18,0.2,0.22],color:"#30363A",metallic:0.72,roughness:0.4});
step(#{op:"add",shape:"Cube",name:"Front grille",position:[0.0,-2.56,1.35],size:[0.82,0.055,0.34],color:"#171C20",metallic:0.5,roughness:0.4});
step(#{op:"add",shape:"Cube",name:"Grille bar",position:[0.0,-2.595,1.35],size:[0.72,0.025,0.045],color:"#AEB6B8",metallic:0.8,roughness:0.28});
step(#{op:"add",shape:"Cube",name:"Left headlight",position:[-0.78,-2.57,1.42],size:[0.38,0.07,0.32],color:"#E9E6C8",metallic:0.15,roughness:0.22});
step(#{op:"add",shape:"Cube",name:"Right headlight",position:[0.78,-2.57,1.42],size:[0.38,0.07,0.32],color:"#E9E6C8",metallic:0.15,roughness:0.22});
step(#{op:"add",shape:"Cube",name:"Left tail light",position:[-0.82,2.52,1.39],size:[0.22,0.06,0.34],color:"#B52F2B",roughness:0.28});
step(#{op:"add",shape:"Cube",name:"Right tail light",position:[0.82,2.52,1.39],size:[0.22,0.06,0.34],color:"#B52F2B",roughness:0.28});
step(#{op:"add",shape:"Cube",name:"Left side step",position:[-1.13,-0.18,0.72],size:[0.18,1.42,0.12],color:"#30363A",metallic:0.65,roughness:0.5});
step(#{op:"add",shape:"Cube",name:"Right side step",position:[1.13,-0.18,0.72],size:[0.18,1.42,0.12],color:"#30363A",metallic:0.65,roughness:0.5});
step(#{op:"add",shape:"Cube",name:"Left mirror",position:[-1.27,-1.37,1.86],size:[0.13,0.2,0.22],color:"#20282D",metallic:0.55,roughness:0.3});
step(#{op:"add",shape:"Cube",name:"Right mirror",position:[1.27,-1.37,1.86],size:[0.13,0.2,0.22],color:"#20282D",metallic:0.55,roughness:0.3});
step(#{op:"add",shape:"Cube",name:"Left front fender",position:[-1.02,-1.62,1.26],size:[0.22,1.18,0.24],color:"#596F49",roughness:0.62});
step(#{op:"add",shape:"Cube",name:"Right front fender",position:[1.02,-1.62,1.26],size:[0.22,1.18,0.24],color:"#596F49",roughness:0.62});
step(#{op:"add",shape:"Cube",name:"Left rear fender",position:[-1.02,1.62,1.26],size:[0.22,1.18,0.24],color:"#596F49",roughness:0.62});
step(#{op:"add",shape:"Cube",name:"Right rear fender",position:[1.02,1.62,1.26],size:[0.22,1.18,0.24],color:"#596F49",roughness:0.62});
step(#{op:"add",shape:"Cylinder",name:"Front left tire",position:[-1.16,-1.68,0.58],size:[0.78,0.78,0.38],rotation:[0.0,90.0,0.0],color:"#17191A",roughness:0.94,segments:40});
step(#{op:"add",shape:"Cylinder",name:"Front right tire",position:[1.16,-1.68,0.58],size:[0.78,0.78,0.38],rotation:[0.0,90.0,0.0],color:"#17191A",roughness:0.94,segments:40});
step(#{op:"add",shape:"Cylinder",name:"Rear left tire",position:[-1.16,1.62,0.58],size:[0.78,0.78,0.38],rotation:[0.0,90.0,0.0],color:"#17191A",roughness:0.94,segments:40});
step(#{op:"add",shape:"Cylinder",name:"Rear right tire",position:[1.16,1.62,0.58],size:[0.78,0.78,0.38],rotation:[0.0,90.0,0.0],color:"#17191A",roughness:0.94,segments:40});
step(#{op:"add",shape:"Cylinder",name:"Front left hub",position:[-1.37,-1.68,0.58],size:[0.34,0.34,0.04],rotation:[0.0,90.0,0.0],color:"#AEB6B8",metallic:0.82,roughness:0.3,segments:32});
step(#{op:"add",shape:"Cylinder",name:"Front right hub",position:[1.37,-1.68,0.58],size:[0.34,0.34,0.04],rotation:[0.0,90.0,0.0],color:"#AEB6B8",metallic:0.82,roughness:0.3,segments:32});
step(#{op:"add",shape:"Cylinder",name:"Rear left hub",position:[-1.37,1.62,0.58],size:[0.34,0.34,0.04],rotation:[0.0,90.0,0.0],color:"#AEB6B8",metallic:0.82,roughness:0.3,segments:32});
step(#{op:"add",shape:"Cylinder",name:"Rear right hub",position:[1.37,1.62,0.58],size:[0.34,0.34,0.04],rotation:[0.0,90.0,0.0],color:"#AEB6B8",metallic:0.82,roughness:0.3,segments:32});
step(#{op:"add",shape:"Cylinder",name:"Rear spare tire",position:[0.0,2.78,1.38],size:[0.72,0.72,0.34],rotation:[90.0,0.0,0.0],color:"#17191A",roughness:0.94,segments:40});
"##)
    #[test]
    fn shas_script_executes_in_the_native_build_engine() {
        let mut editor = crate::editor::Editor::new(crate::scene::Scene::default());
        let result = crate::agent::run(
            &mut editor,
            "script",
            &serde_json::json!({"code": code()}),
        ).unwrap();
        match result {
            crate::agent::Out::Text(report) => assert!(report.contains("39 step")),
            _ => panic!("expected a build report"),
        }
        assert_eq!(editor.scene.objects.len(), 39);
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shas_is_a_complete_editable_pickup() {
        let s = code();
        assert!(s.matches("step(#{").count() >= 35);
        assert!(s.contains("Pickup bed floor"));
        assert!(s.contains("Rear spare tire"));
    }
}