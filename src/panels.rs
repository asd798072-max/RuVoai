//! Side panel: outliner, properties, and the "adjust last operation" card.
use crate::{cmds::*, editor::*, geometry_nodes::{GeometryGraph, GeometryNode, GeometryOp}, modifiers::*, ops, prims::*, scene::*, sculpt::Brush, theme::*};
use egui::{self, *};
use egui_phosphor::regular as ph;
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Tab { #[default] Object, Mods, Mat, Geometry, Sculpt, Scene, Fx }
#[derive(Default)]
pub struct Panels { pub props_hidden: bool, pub explorer_hidden: bool, pub tab: Tab, sculpting: bool, filter: String, rename: Option<(u64, String)>, snap: Option<Snap>, open: bool, mat: usize, drag_from: Option<usize>, layer: usize, was: Option<u64>, graph_object: Option<u64>, graph_ops: Vec<GeometryOp>, graph_positions: Vec<Pos2>, graph_links: Vec<(usize, usize)>, graph_link_from: Option<usize>, graph_output: Option<usize>, graph_notice: Option<String>, graph_preview: Option<String>, /** The explorer has its own panel. */ pub split: bool }

fn label(ui: &mut Ui, s: &str) { ui.allocate_ui_with_layout(vec2(94.0, 26.0), Layout::left_to_right(Align::Center), |ui| { ui.set_min_size(vec2(94.0, 26.0)); ui.add(Label::new(RichText::new(s).color(DIM)).truncate()); }); }
fn row<R>(ui: &mut Ui, s: &str, f: impl FnOnce(&mut Ui) -> R) -> R { ui.allocate_ui_with_layout(vec2(ui.available_width(), 26.0), Layout::left_to_right(Align::Center), |ui| { label(ui, s); f(ui) }).inner }
fn head(ui: &mut Ui, s: &str) {
    // The first heading needs no rule above it.
    if ui.min_rect().height() > 12.0 { ui.add_space(6.0); ui.add(Separator::default().spacing(10.0)); }
    ui.label(RichText::new(s).font(bold(13.5)).color(TEXT));
}
fn slide(ui: &mut Ui, s: &str, v: &mut f32, r: std::ops::RangeInclusive<f32>) -> bool { row(ui, s, |ui| { ui.spacing_mut().slider_width = (ui.available_width() - 62.0).max(40.0); ui.add(Slider::new(v, r).max_decimals(3).clamping(SliderClamping::Edits)).changed() }) }
fn islide(ui: &mut Ui, s: &str, v: &mut u32, r: std::ops::RangeInclusive<u32>) -> bool { row(ui, s, |ui| { ui.spacing_mut().slider_width = (ui.available_width() - 62.0).max(40.0); ui.add(Slider::new(v, r)).changed() }) }
fn num(ui: &mut Ui, s: &str, v: &mut f32, sp: f32) -> bool { row(ui, s, |ui| ui.add_sized([ui.available_width(), 26.0], DragValue::new(v).speed(sp).max_decimals(3)).changed()) }
fn vec3(ui: &mut Ui, s: &str, v: &mut Vec3, sp: f32, suf: &str) -> bool {
    row(ui, s, |ui| {
        let w = ((ui.available_width() - 8.0) / 3.0).max(30.0);
        ui.spacing_mut().item_spacing.x = 4.0;
        let mut ch = false;
        for i in 0..3 {
            let r = ui.add_sized([w, 26.0], DragValue::new(&mut v[i]).speed(sp).max_decimals(3).suffix(suf));
            let c = r.rect;
            ui.painter().line_segment([c.left_top() + vec2(1.5, 7.0), c.left_bottom() + vec2(1.5, -7.0)], Stroke::new(2.0, AXIS[i]));
            ch |= r.changed();
        }
        ch
    })
}
fn axis(ui: &mut Ui, id: &str, a: &mut u8) -> bool { row(ui, "Axis", |ui| if let Some(x) = segments(ui, id, *a, &[(0, "X".into(), ""), (1, "Y".into(), ""), (2, "Z".into(), "")], 26.0) { *a = x; true } else { false }) }

fn choice<T: PartialEq + Copy + std::fmt::Debug>(ui: &mut Ui, id: &str, v: &mut T, l: &[T]) -> bool {
    let old = *v;
    ComboBox::from_id_salt(id).width(ui.available_width()).selected_text(format!("{old:?}")).show_ui(ui, |ui| for x in l { ui.selectable_value(v, *x, format!("{x:?}")); });
    *v != old
}
impl Panels {
    /// Call before any property widgets each frame.
    fn track(&mut self, ui: &Ui, ed: &Editor) {
        let (press, down, keys) = ui.input(|i| (i.pointer.any_pressed(), i.pointer.any_down(), i.events.iter().any(|e| matches!(e, Event::Key { pressed: true, .. } | Event::Text(_)))));
        let typing = ui.ctx().memory(|m| m.focused().is_some());
        if !down && !typing { self.open = false; }
        if (press || (keys && !self.open)) && ed.modal.is_none() { self.snap = Some(ed.snapshot()); if press { self.open = false; } }
    }
    /// Record one undo step for a whole drag or typed edit.
    fn changed(&mut self, ed: &mut Editor, what: &str) {
        if !self.open { let s = self.snap.take().unwrap_or_else(|| ed.snapshot()); ed.commit(what, s); self.open = true; }
        ed.dirty = true;
    }

    pub fn show(&mut self, ui: &mut Ui, ed: &mut Editor, phone: bool) -> Option<C> {
        self.track(ui, ed);
        let mut act = None;
        let h = ui.available_height();
        if !phone && !self.split { ui.horizontal(|ui| {
            ui.label(RichText::new("Scene").font(bold(15.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add(TextEdit::singleline(&mut self.filter).hint_text("Filter").desired_width(120.0).margin(vec2(8.0, 4.0))));
        });
        ScrollArea::vertical().id_salt("outliner").max_height(h * 0.3).min_scrolled_height(h * 0.3).auto_shrink([false, false]).show(ui, |ui| self.outliner(ui, ed));
        ui.add_space(8.0); }
        if ed.mode == Mode::Sculpt { if !matches!(self.tab, Tab::Mat | Tab::Scene) || !self.sculpting { self.tab = Tab::Sculpt; } } else if self.tab == Tab::Sculpt { self.tab = Tab::Object; }
        self.sculpting = ed.mode == Mode::Sculpt;
        // An effect has its own settings in place of modifiers and materials.
        let fx = ed.active().is_some_and(|o| o.fx.is_some());
        let lamp = ed.active().is_some_and(|o| o.lamp.is_some());
        if !self.sculpting {
            let id = ed.sel.last().copied();
            if self.tab == Tab::Fx || fx && matches!(self.tab, Tab::Mods | Tab::Mat) { self.tab = Tab::Object; }
            if lamp && matches!(self.tab, Tab::Mods | Tab::Mat) { self.tab = Tab::Object; }
            self.was = id;
        }
        if !phone && self.split { ui.horizontal(|ui| {glyph_title(ui,ph::SLIDERS_HORIZONTAL,"Properties"); ui.with_layout(Layout::right_to_left(Align::Center),|ui| {if btn(ui,"-").on_hover_text("Minimize Properties").clicked(){self.props_hidden=true;}});}); ui.separator(); ui.add_space(4.0); }
        if !phone && self.tab == Tab::Scene { self.tab = Tab::Object; }
        let mut t = if ed.mode == Mode::Sculpt { vec![(Tab::Sculpt, "Brush")] } else { if fx { vec![(Tab::Object, "Object")] } else if lamp { vec![(Tab::Object, "Light")] } else { vec![(Tab::Object, "Object"), (Tab::Mods, "Modifiers"), (Tab::Geometry, "Geometry")] } };
        if !fx && !lamp { t.push((Tab::Mat, "Material")); }
        if phone { t.insert(0, (Tab::Scene, "Scene")); }
        if let Some(x) = tabs(ui, "tabs", self.tab, &t) { self.tab = x; }
        if self.tab == Tab::Scene { ui.add_space(6.0); ScrollArea::vertical().id_salt("scene").auto_shrink([false, false]).show(ui, |ui| self.outliner(ui, ed)); return act; }
        ui.add_space(4.0);
        ScrollArea::vertical().id_salt("props").auto_shrink([false, false]).show(ui, |ui| {
            if self.tab == Tab::Sculpt { return self.sculpt(ui, ed, &mut act); }
            if fx { ui.small("VFX in progress · AI only"); return; }
            let Some(mut o) = ed.active().cloned() else { ui.add_space(20.0); ui.vertical_centered(|ui| ui.label(RichText::new("Select an object to see its settings").color(DIM))); return; };
            let ch = match self.tab { Tab::Object => self.object(ui, ed, &mut o, &mut act), Tab::Mods => self.mods(ui, ed, &mut o), Tab::Geometry => { self.geometry(ui, ed, &mut o); None }, Tab::Fx => None, _ => self.mats(ui, ed, &mut o) };
            if let Some(w) = ch { self.changed(ed, w); let (id, was) = (o.id, ed.scene.get(o.id).map(crate::anim::Pose::of)); if let Some(x) = ed.scene.get_mut(id) { *x = o; } if let Some(w) = was { ed.moved(id, w); } if ed.anim { ed.pose(); } }
            ui.add_space(20.0);
        });
        act
    }

    /// The list of everything in the scene.
    pub fn explorer(&mut self, ui: &mut Ui, ed: &mut Editor) {
        ui.horizontal(|ui| {glyph_title(ui,ph::FOLDER_OPEN,"Explorer"); ui.with_layout(Layout::right_to_left(Align::Center),|ui| {if btn(ui,"-").on_hover_text("Minimize Explorer").clicked(){self.explorer_hidden=true;}});}); ui.separator();
        ui.add(TextEdit::singleline(&mut self.filter).hint_text("Search parts").desired_width(f32::INFINITY).margin(vec2(8.0, 4.0)));
        ui.add_space(4.0);
        ScrollArea::vertical().id_salt("explorer list").auto_shrink([false, false]).show(ui, |ui| self.outliner(ui, ed));
    }

    fn outliner(&mut self, ui: &mut Ui, ed: &mut Editor) {
        ui.spacing_mut().item_spacing.y = 1.0;
        let phone = crate::is_phone(ui.ctx());
        let q = self.filter.to_lowercase();
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            let c = r.center(); let p = ui.painter();
            glyph(p,c,ph::STACK,18.,RED);
            ui.label(RichText::new("Scene").font(bold(12.0)));
        });
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 20.0), Sense::hover());
            let p = ui.painter(); let c = r.center(); let gold = RED;
            p.rect_filled(Rect::from_min_size(c+vec2(-8.0,-7.0),vec2(7.0,5.0)),2.0,gold);
            p.rect_filled(Rect::from_min_size(c+vec2(-8.0,-4.0),vec2(17.0,12.0)),2.0,gold);
            ui.label(RichText::new(format!("Objects ({})",ed.scene.objects.len())).color(DIM));
        });
        let rows: Vec<(usize, u64, String, bool, bool, Option<Prim>, bool, u8)> = ed.scene.objects.iter().enumerate().filter(|o| q.is_empty() || o.1.name.to_lowercase().contains(&q)).map(|(i, o)| (i, o.id, o.name.clone(), o.visible, o.locked, o.prim, !o.mods.is_empty(), if o.fx.is_some() { 1 } else if o.lamp.is_some() { 2 } else if o.bone.is_some() { 3 } else { 0 })).collect();
        if rows.is_empty() { ui.add_space(14.0); ui.vertical_centered(|ui| ui.label(RichText::new(if q.is_empty() { "The scene is empty. Use Add to place a shape." } else { "Nothing matches" }).color(DIM))); }
        for (i, id, name, vis, lock, prim, mods, fx) in rows {
            let (r, s) = ui.allocate_exact_size(vec2(ui.available_width(), if phone { 40.0 } else { 28.0 }), Sense::click_and_drag());
            if !ui.is_rect_visible(r) { continue; }
            let sel = ed.sel.contains(&id);
            let act = ed.sel.last() == Some(&id);
            let hov = ui.rect_contains_pointer(r);
            if hov { ui.painter().rect_filled(r, 7.0, RAISED); }
            if sel { hilite(ui.painter(), r, 1.0); ui.painter().vline(r.left()+1.,r.shrink(3.).y_range(),Stroke::new(2.,RED)); }
            let c = if !vis { fade(DIM, 0.6) } else if act { Color32::WHITE } else { TEXT };
            let g = if fx == 1 { ph::SPARKLE } else if fx == 2 { ph::LIGHTBULB } else if fx == 3 { ph::BONE } else { prim.map(prim_icon).unwrap_or(ph::POLYGON) };
            glyph(ui.painter(), r.left_center() + vec2(16.0, 0.0), g, 16.0, fade(if sel {TEXT} else {RED}, if vis { 1.0 } else { 0.5 }));
            if self.rename.as_ref().is_some_and(|x| x.0 == id) {
                let t = &mut self.rename.as_mut().unwrap().1;
                let e = ui.put(Rect::from_min_max(r.min + vec2(30.0, 2.0), r.max - vec2(60.0, 2.0)), TextEdit::singleline(t).margin(vec2(5.0, 2.0)));
                e.request_focus();
                if ui.input(|i| i.key_pressed(Key::Enter)) || e.clicked_elsewhere() { let (_, n) = self.rename.take().unwrap(); if !n.trim().is_empty() && n != name { ed.push("Rename"); if let Some(o) = ed.scene.get_mut(id) { o.name = n.trim().into(); } } } else if ui.input(|i| i.key_pressed(Key::Escape)) { self.rename = None; }
                continue;
            }
            ui.painter().with_clip_rect(Rect::from_min_max(r.min, r.max - vec2(58.0, 0.0))).text(r.left_center() + vec2(31.0, 0.0), Align2::LEFT_CENTER, &name, font(13.5), c);
            if mods { glyph(ui.painter(), r.right_center() - vec2(64.0, 0.0), ph::WRENCH, 13.0, DIM); }
            let side = |k: f32, g: &str, show: bool, tip: &str| { let q = Rect::from_center_size(r.right_center() - vec2(k, 0.0), vec2(24.0, 24.0)); let s = ui.interact(q, ui.id().with((id, k as i32)), Sense::click()).on_hover_text(tip); if show || hov { glyph(ui.painter(), q.center(), g, 14.5, if s.hovered() { Color32::WHITE } else { DIM }); } s.clicked() };
            let (v, l) = (side(16.0, if vis { ph::EYE } else { ph::EYE_SLASH }, !vis, "Show or hide"), side(41.0, if lock { ph::LOCK_SIMPLE } else { ph::LOCK_SIMPLE_OPEN }, lock, "Lock or unlock"));
            if v { ed.push("Visibility"); ed.scene.get_mut(id).unwrap().visible = !vis; } else if l { ed.push("Lock"); ed.scene.get_mut(id).unwrap().locked = !lock; } else if s.double_clicked() { self.rename = Some((id, name)); } else if s.clicked() { ed.select(id, ui.input(|i| i.modifiers.command || i.modifiers.shift)); }
            // Drag to reorder
            if s.drag_started() { self.drag_from = Some(i); }
            if let Some(f) = self.drag_from { if hov && f != i { ui.painter().line_segment([r.left_top(), r.right_top()], Stroke::new(2.0, Color32::WHITE)); if ui.input(|i| i.pointer.any_released()) && q.is_empty() { ed.push("Reorder"); let o = ed.scene.objects.remove(f); ed.scene.objects.insert(i.min(ed.scene.objects.len()), o); self.drag_from = None; break; } } }
        }
        if ui.input(|i| i.pointer.any_released()) { self.drag_from = None; }
    }

    fn presets(ui: &mut Ui, act: &mut Option<C>) {
        ui.add_space(4.0);
        ui.label(RichText::new("Pick an effect to start from").color(DIM));
        ui.add_space(4.0);
        for x in table().iter().filter(|x| x.menu == "Effects") {
            let (r, s) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
            if s.hovered() { hilite(ui.painter(), r, 1.0); }
            glyph(ui.painter(), r.left_center() + vec2(16.0, 0.0), x.icon, 17.0, DIM);
            ui.painter().text(r.left_center() + vec2(34.0, 0.0), Align2::LEFT_CENTER, &x.name, font(13.5), if s.hovered() { Color32::WHITE } else { TEXT });
            s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &x.name));
            if s.clicked() { *act = Some(x.c); }
        }
    }
    /// The VFX studio: a stack of particle layers and the settings of one of them.
    fn effect(&mut self, ui: &mut Ui, o: &mut Object) -> Option<&'static str> {
        use crate::vfx::*;
        let mut ch = None;
        let mut e = (**o.fx.as_ref()?).clone();
        head(ui, "Layers");
        let (mut del, mut dup) = (None, None);
        self.layer = self.layer.min(e.layers.len().saturating_sub(1));
        for (i, l) in e.layers.iter_mut().enumerate() {
            let (r, s) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            s.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, i == self.layer, &l.name));
            if i == self.layer { hilite(ui.painter(), r, 1.0); }
            ui.painter().text(r.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, &l.name, font(13.5), if !l.on { fade(DIM, 0.6) } else if i == self.layer { Color32::WHITE } else { TEXT });
            let side = |k: f32, g: &str, tip: &str| { let q = Rect::from_center_size(r.right_center() - vec2(k, 0.0), vec2(28.0, 28.0)); let s = ui.interact(q, ui.id().with(("layer", i, k as i32)), Sense::click()); glyph(ui.painter(), q.center(), g, 15.0, if s.hovered() { Color32::WHITE } else { DIM }); s.on_hover_text(tip).clicked() };
            if side(16.0, ph::TRASH, "Delete layer") { del = Some(i); }
            if side(46.0, ph::COPY, "Copy layer") { dup = Some(i); }
            if side(76.0, if l.on { ph::EYE } else { ph::EYE_SLASH }, "Show or hide") { l.on = !l.on; ch = Some("Show Layer"); }
            if s.clicked() { self.layer = i; }
        }
        if let Some(i) = del { e.layers.remove(i); ch = Some("Delete Layer"); }
        if e.layers.len() < MAX_LAYERS {
            if let Some(i) = dup { let l = e.layers[i].clone(); e.layers.insert(i + 1, l); self.layer = i + 1; ch = Some("Copy Layer"); }
            if btn(ui, "Add layer").clicked() { e.layers.push(Layer::default()); self.layer = e.layers.len() - 1; ch = Some("Add Layer"); }
        }
        if slide(ui, "Loop length", &mut e.length, 0.2..=10.0) { ch = Some("Effect"); }
        if let Some(l) = e.layers.get_mut(self.layer) {
            let mut c = false;
            let pair = |ui: &mut Ui, s: &str, v: &mut [f32; 2], sp: f32, suf: &str| row(ui, s, |ui| { let w = (ui.available_width() - 4.0) / 2.0; ui.spacing_mut().item_spacing.x = 4.0; let mut c = false; for x in v.iter_mut() { c |= ui.add_sized([w, 26.0], DragValue::new(x).speed(sp).max_decimals(2).range(0.0..=500.0).suffix(suf)).changed(); } c });
            let three = |ui: &mut Ui, s: &str, v: &mut [f32; 3], sp: f32, hi: f32| row(ui, s, |ui| { let w = (ui.available_width() - 8.0) / 3.0; ui.spacing_mut().item_spacing.x = 4.0; let mut c = false; for x in v.iter_mut() { c |= ui.add_sized([w, 26.0], DragValue::new(x).speed(sp).max_decimals(2).range(0.0..=hi)).changed(); } c });
            head(ui, "Look");
            c |= row(ui, "Name", |ui| ui.add(TextEdit::singleline(&mut l.name).char_limit(40).desired_width(f32::INFINITY).margin(vec2(8.0, 4.0))).changed());
            c |= row(ui, "Particle", |ui| choice(ui, "look", &mut l.look, &Look::ALL));
            row(ui, "", |ui| { let w = (ui.available_width() - 8.0) / 3.0; ui.spacing_mut().item_spacing.x = 4.0; for s in ["Start", "Middle", "End"] { ui.add_sized([w, 18.0], Label::new(RichText::new(s).color(DIM).small())); } });
            c |= row(ui, "Color", |ui| { let w = (ui.available_width() - 8.0) / 3.0; ui.spacing_mut().item_spacing.x = 4.0; ui.spacing_mut().interact_size.x = w; let mut c = false; for x in &mut l.colors { c |= ui.color_edit_button_rgb(x).changed(); } c });
            c |= three(ui, "Size", &mut l.size, 0.01, 100.0);
            c |= three(ui, "Opacity", &mut l.opacity, 0.01, 1.0);
            c |= slide(ui, "Glow", &mut l.glow, 0.0..=1.0);
            c |= slide(ui, "Color variety", &mut l.vary, 0.0..=1.0);
            head(ui, "Emission");
            c |= slide(ui, "Per second", &mut l.rate, 0.0..=500.0);
            c |= islide(ui, "Burst", &mut l.burst, 0..=500);
            if l.burst > 0 { c |= slide(ui, "Burst delay", &mut l.delay, 0.0..=10.0); }
            c |= pair(ui, "Lifetime", &mut l.life, 0.02, " s");
            c |= row(ui, "Start from", |ui| choice(ui, "source", &mut l.source, &Source::ALL));
            if l.source != Source::Point { c |= vec3(ui, "Area", &mut l.area, 0.02, ""); }
            head(ui, "Motion");
            c |= pair(ui, "Speed", &mut l.speed, 0.05, "");
            c |= slide(ui, "Spread", &mut l.spread, 0.0..=180.0);
            c |= slide(ui, "Gravity", &mut l.gravity, -30.0..=30.0);
            c |= slide(ui, "Drag", &mut l.drag, 0.0..=10.0);
            c |= slide(ui, "Swirl", &mut l.swirl, 0.0..=10.0);
            c |= slide(ui, "Spin", &mut l.spin, -720.0..=720.0);
            c |= slide(ui, "Stretch", &mut l.stretch, 0.0..=5.0);
            if c { ch = Some("Effect"); }
        }
        if ch.is_some() { e.limit(); o.fx = Some(std::sync::Arc::new(e)); }
        ch
    }

    fn object(&mut self, ui: &mut Ui, ed: &mut Editor, o: &mut Object, act: &mut Option<C>) -> Option<&'static str> {
        let mut ch = None;
        head(ui, "Transform");
        if vec3(ui, "Position", &mut o.pos, 0.02, "") { ch = Some("Move"); }
        let mut d = o.rot * (180.0 / std::f32::consts::PI);
        if vec3(ui, "Rotation", &mut d, 0.5, "°") { o.rot = d / (180.0 / std::f32::consts::PI); ch = Some("Rotate"); }
        if vec3(ui, "Scale", &mut o.scale, 0.01, "") { for i in 0..3 { if o.scale[i] == 0.0 { o.scale[i] = 0.001; } } ch = Some("Scale"); }
        if let Some(l) = &mut o.lamp {
            use crate::light::Bulb;
            head(ui, "Light");
            let mut c = row(ui, "Kind", |ui| choice(ui, "bulb", &mut l.kind, &[Bulb::Point, Bulb::Spot]));
            c |= row(ui, "Color", |ui| ui.color_edit_button_rgb(&mut l.color).changed());
            c |= slide(ui, "Brightness", &mut l.power, 0.0..=20.0);
            c |= num(ui, "Reach", &mut l.range, 0.1);
            if l.kind == Bulb::Spot { c |= slide(ui, "Cone", &mut l.angle, 1.0..=170.0); }
            if c { l.limit(); ch = Some("Light"); }
        }
        if !o.soft() {
        let (a, b) = o.mesh.bounds();
        let base = b - a;
        let mut size = base * o.scale.abs();
        if vec3(ui, "Size", &mut size, 0.02, "") { for i in 0..3 { if base[i] > 1e-6 { o.scale[i] = (size[i].max(0.001) / base[i]) * o.scale[i].signum(); } } ch = Some("Resize"); }
        }
        head(ui, "Animation");
        let on = |i: Option<u64>| i.and_then(|i| ed.scene.get(i)).map_or("Nothing".to_string(), |x| x.name.clone());
        let mut at = o.attach;
        row(ui, "Attached to", |ui| ComboBox::from_id_salt("attach").width(ui.available_width()).selected_text(on(at)).show_ui(ui, |ui| {
            ui.selectable_value(&mut at, None, "Nothing");
            for x in ed.scene.objects.iter().filter(|x| !ed.scene.under(x.id, o.id)) { ui.selectable_value(&mut at, Some(x.id), &x.name); }
        }));
        if at != o.attach { o.attach = at; ch = Some("Attach"); }
        if vec3(ui, "Joint", &mut o.joint, 0.02, "") { ch = Some("Joint"); }
        ui.horizontal(|ui| {
            if btn(ui, "Joint to cursor").on_hover_text("Turn this part around the 3D cursor").clicked() { let q = o.quat().inverse() * (ed.cursor - o.pos); for i in 0..3 { o.joint[i] = if o.scale[i].abs() > 1e-6 { q[i] / o.scale[i] } else { 0.0 }; } ch = Some("Joint"); }
            if !o.keys.is_empty() && btn(ui, "Clear keyframes").clicked() { o.keys.clear(); ch = Some("Clear Keyframes"); }
        });
        if o.soft() { return ch; }
        head(ui, "Surface");
        ui.horizontal(|ui| { if btn(ui, "Shade smooth").clicked() { *act = Some(C::Smooth); } if btn(ui, "Shade flat").clicked() { *act = Some(C::Flat); } });
        if slide(ui, "Smooth angle", &mut o.smooth_angle, 0.0..=180.0) { ch = Some("Smooth Angle"); }
        head(ui, "Rig & Skin");
        if let Some(skin) = &o.skin {
            let weighted = skin.weights.iter().filter(|(_, w)| w.iter().any(|v| *v > 0.0)).count();
            ui.label(RichText::new(format!("{} bones · {} weighted vertices", skin.bones.len(), weighted)).color(DIM).small());
            for (i, bone) in skin.bones.iter().enumerate() {
                let name = ed.scene.get(bone.id).map(|x| x.name.as_str()).unwrap_or("Missing bone");
                let parent = bone.up.map(|p| format!(" · parent {}", skin.bones.get(p as usize).and_then(|b| ed.scene.get(b.id)).map(|x| x.name.as_str()).unwrap_or("Unknown")));
                ui.label(RichText::new(format!("{}  {}", name, parent.unwrap_or_default())).small().color(TEXT));
                if i >= 23 {
                    ui.label(RichText::new(format!("… and {} more", skin.bones.len() - i - 1)).color(DIM).small());
                    break;
                }
            }
            if btn(ui, "Recalculate Skin Weights").on_hover_text("Rebuild vertex influences from the current mesh and bone layout").clicked() {
                if let Some(skin) = o.skin.as_mut() {
                    let skin = std::sync::Arc::make_mut(skin);
                    skin.weights.clear();
                    skin.weights = skin.weigh(&o.mesh);
                    ch = Some("Recalculate Skin Weights");
                }
            }
        } else {
            ui.add(Label::new(RichText::new("No skeleton on this mesh. Use the AI Rig tool to create a bone hierarchy and bind the skin.").color(DIM).small()).wrap());
        }
        head(ui, "UV Mapping");
        let uv_faces = o.mesh.faces.len();
        let uv_ready = o.mesh.faces.iter().filter(|f| f.uv.len() == f.v.len()).count();
        ui.label(RichText::new(format!("{uv_ready} / {uv_faces} faces have UV coordinates")).color(DIM).small());
        ui.horizontal_wrapped(|ui| {
            if btn(ui, "Smart UV").on_hover_text("Automatically unwrap the mesh into UV islands").clicked() {
                let mesh = std::sync::Arc::make_mut(&mut o.mesh);
                let faces: Vec<usize> = (0..mesh.faces.len()).collect();
                ops::uv_smart(mesh, &faces, 66.0, 0.02);
                ch = Some("Smart UV Unwrap");
            }
            if btn(ui, "Box UV").on_hover_text("Project UVs from the six sides of a box").clicked() {
                ops::uv_box(std::sync::Arc::make_mut(&mut o.mesh), None, 1.0);
                ch = Some("Box UV Unwrap");
            }
            if btn(ui, "Round UV").on_hover_text("Project UVs around the mesh surface").clicked() {
                let mesh = std::sync::Arc::make_mut(&mut o.mesh);
                let faces: Vec<usize> = (0..mesh.faces.len()).collect();
                ops::uv_round(mesh, &faces, false);
                ch = Some("Round UV Unwrap");
            }
        });
        head(ui, "Origin");
        ui.horizontal(|ui| { if btn(ui, "To center").clicked() { *act = Some(C::OriginCenter); } if btn(ui, "To cursor").clicked() { *act = Some(C::OriginCursor); } if btn(ui, "Apply all").on_hover_text("Bake rotation and scale into the mesh").clicked() { *act = Some(C::Apply); } });
        head(ui, "Roblox");
        row(ui, "Mesh ID", |ui| if ui.add(TextEdit::singleline(&mut o.mesh_id).hint_text("Optional").desired_width(f32::INFINITY).margin(vec2(8.0, 4.0))).on_hover_text("Already uploaded this mesh to Roblox? Paste its asset ID and .rbxm export uses one MeshPart instead of building the shape from parts.").changed() { ch = Some("Mesh ID"); });
        let native = o.mesh_id.is_empty() && matches!(o.prim, Some(Prim::Cube | Prim::UvSphere | Prim::IcoSphere | Prim::Cylinder | Prim::Wedge | Prim::CornerWedge)) && o.mods.iter().all(|m| !m.on);
        ui.add(Label::new(RichText::new(if !o.mesh_id.is_empty() { "Exports as a MeshPart" } else if native { "Exports as a native part" } else { "RBXM builds this from wedges. For a clean mesh, export GLB and use Studio's 3D importer." }).color(DIM).small()).wrap());
        if !o.credit.is_empty() { head(ui, "Credit"); ui.add(Label::new(RichText::new(&o.credit).color(DIM).small()).wrap().selectable(true)); }
        let _ = ed;
        ch
    }

    /// Mesh diagnostics and a compact, chain-based procedural geometry editor.
    fn geometry(&mut self, ui: &mut Ui, ed: &mut Editor, o: &mut Object) {
        if self.graph_object != Some(o.id) {
            self.graph_object = Some(o.id);
            self.graph_ops.clear();
            self.graph_positions.clear();
            self.graph_links.clear();
            self.graph_link_from = None;
            self.graph_output = None;
            self.graph_notice = None;
            self.graph_preview = None;
        }
        head(ui, "Mesh Intelligence");
        let evaluated = ed.scene.eval(o);
        let enabled_modifiers=o.mods.iter().filter(|m|m.on).count();
        head(ui, "Non-Destructive Evaluation");
        row(ui,"Modifier stack",|ui|ui.label(RichText::new(format!("{} total · {} enabled",o.mods.len(),enabled_modifiers)).monospace().color(TEXT)));
        row(ui,"Base mesh",|ui|ui.label(RichText::new(format!("{} verts · {} faces",o.mesh.pos.len(),o.mesh.faces.len())).monospace().color(TEXT)));
        row(ui,"Evaluated mesh",|ui|ui.label(RichText::new(format!("{} verts · {} faces",evaluated.pos.len(),evaluated.faces.len())).monospace().color(TEXT)));
        ui.label(RichText::new("Modifier and geometry evaluation leaves the source mesh editable until you explicitly apply it.").small().color(DIM));
        let d = evaluated.diagnostics();
        ui.label(RichText::new(if d.is_valid() { "Mesh data checks passed" } else { "Mesh data issues detected" }).color(if d.is_valid() { Color32::from_rgb(95, 190, 130) } else { Color32::from_rgb(235, 145, 85) }));
        for (name, value) in [
            ("Vertices", d.vertices), ("Edges", d.edges), ("Faces", d.faces), ("Triangles", d.triangles),
            ("Boundary edges", d.boundary_edges), ("Non-manifold edges", d.non_manifold_edges),
            ("Degenerate faces", d.degenerate_faces), ("Invalid face indices", d.invalid_face_indices),
            ("UV mismatches", d.mismatched_uv_faces), ("Isolated vertices", d.isolated_vertices),
            ("Non-finite vertices", d.non_finite_vertices),
        ] {
            row(ui, name, |ui| { ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(value.to_string()).monospace().color(if value == 0 { TEXT } else { Color32::from_rgb(235, 145, 85) }))); });
        }
        ui.label(RichText::new(if d.is_closed_manifold() { "Closed manifold" } else { "Open or non-manifold surface" }).color(DIM).small());
        let production = crate::production::analyze(&evaluated);
        head(ui, "Scene Doctor");
        let diagnostics = crate::studio::diagnose(&ed.scene);
        let errors = diagnostics.iter().filter(|d| d.severity == "Error").count();
        let warnings = diagnostics.iter().filter(|d| d.severity == "Warning").count();
        ui.label(RichText::new(format!("{} errors · {} warnings", errors, warnings)).color(if errors > 0 { Color32::from_rgb(235, 145, 85) } else { TEXT }));
        if btn(ui, "Run Scene Doctor").clicked() {
            if diagnostics.is_empty() { ed.say("Scene Doctor: no transform, topology, material or reference issues found."); }
            else { ed.say(format!("Scene Doctor found {errors} errors and {warnings} warnings. See the report below.")); }
        }
        for d in diagnostics.iter().take(8) {
            ui.label(RichText::new(format!("{} · {} · {}", d.severity, d.object, d.message)).small().color(if d.severity=="Error" { Color32::from_rgb(235,145,85) } else { DIM }));
        }
        if diagnostics.len()>8 { ui.label(RichText::new(format!("… {} additional findings",diagnostics.len()-8)).small().color(DIM)); }
        head(ui, "Performance Monitor");
        let perf = crate::studio::performance(&ed.scene);
        for (name,value) in [
            ("Scene objects",perf.objects),("Vertices",perf.vertices),("Faces",perf.faces),
            ("Triangles",perf.triangles),("Modifiers",perf.modifiers),("Materials",perf.materials),
            ("Estimated mesh memory",perf.estimated_mesh_bytes),
        ] { row(ui,name,|ui|ui.with_layout(Layout::right_to_left(Align::Center),|ui|ui.label(RichText::new(if name=="Estimated mesh memory" {format!("{:.1} KiB",value as f64/1024.0)} else {value.to_string()}).monospace().color(TEXT)))); }
        head(ui, "Procedural Architecture");
        ui.label(RichText::new("Generate a clean editable architectural massing blockout.").small().color(DIM));
        if btn(ui, "Generate 6-floor building blockout").clicked() {
            match ed.atomic("Generate Building Blockout", |ed| {
                let mesh=crate::studio::building_blockout(6,Vec2::new(12.0,18.0))?;
                let name=ed.scene.unique_name("Procedural Building");
                let mut object=Object::new(&name,mesh);
                object.pos=o.pos+Vec3::new(16.0,0.0,0.0);
                ed.scene.objects.push(object);
                Ok(format!("Generated {name}: 6 floors, 12 × 18 footprint."))
            }) { Ok(message)=>ed.say(message), Err(error)=>ed.err(error) }
        }
        head(ui, "Production Pipeline");
        for (name, value) in [
            ("Surface area", format!("{:.3}", production.surface_area)),
            ("Volume", format!("{:.3}", production.signed_volume.abs())),
            ("Connected islands", production.connected_components.to_string()),
            ("UV coverage", format!("{:.0}%", production.uv_coverage * 100.0)),
            ("UV area · tile units", format!("{:.3}", production.uv_area)),
            ("UV degenerate faces", production.uv_degenerate_faces.to_string()),
            ("UV out-of-bounds faces", production.uv_out_of_bounds.to_string()),
            ("Edge length · min / avg / max", format!("{:.3} / {:.3} / {:.3}", production.shortest_edge, production.average_edge, production.longest_edge)),
        ] {
            row(ui, name, |ui| ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(value).monospace().color(TEXT))));
        }
        ui.horizontal_wrapped(|ui| {
            if btn(ui, "Pack UV Islands").on_hover_text("Pack connected UV islands into the 0–1 texture tile without stretching them").clicked() {
                let id = o.id;
                match ed.atomic("Pack UV Islands", |ed| {
                    let source = ed.scene.get(id).cloned().ok_or("The selected object no longer exists.")?;
                    if source.soft() { return Err::<String, String>("Choose an editable mesh object.".to_owned()); }
                    let mut packed = ed.scene.eval(&source);
                    let report = crate::production::pack_uv_islands(&mut packed, 0.04)?;
                    let target = ed.scene.get_mut(id).ok_or("The selected object no longer exists.")?;
                    target.mesh = std::sync::Arc::new(packed);
                    target.mods.clear();
                    target.prim = None;
                    Ok(format!("Packed {} UV islands across {} faces. Island shapes were preserved.", report.islands, report.faces))
                }) {
                    Ok(message) => ed.say(message),
                    Err(error) => ed.err(error),
                }
            }
            if btn(ui, "Generate 3 LOD meshes").on_hover_text("Create three simplified, separate mesh objects without changing the source").clicked() {
                let id = o.id;
                match ed.atomic("Generate LOD Meshes", |ed| {
                    let source = ed.scene.get(id).cloned().ok_or("The selected object no longer exists.")?;
                    if source.soft() { return Err("Choose an editable mesh object.".into()); }
                    let base = ed.scene.eval(&source);
                    let lods = crate::production::generate_lods(&base, &[0.75, 0.5, 0.25])?;
                    let count = lods.len();
                    for (index, mesh) in lods.into_iter().enumerate() {
                        let mut copy = source.clone();
                        copy.id = crate::scene::new_id();
                        copy.name = format!("{} - LOD {}", source.name, index + 1);
                        copy.mesh = std::sync::Arc::new(mesh);
                        copy.mods.clear();
                        copy.prim = None;
                        copy.skin = None;
                        copy.keys.clear();
                        copy.attach = None;
                        copy.rest = None;
                        ed.scene.objects.push(copy);
                    }
                    Ok(format!("Created {count} simplified LOD meshes. The original object is unchanged."))
                }) {
                    Ok(message) => ed.say(message),
                    Err(error) => ed.err(error),
                }
            }
            if btn(ui, "Cloth drape · 48 frames").on_hover_text("Create a separate static drape from an open sheet mesh; no self-collision").clicked() {
                let id = o.id;
                match ed.atomic("Cloth Drape", |ed| {
                    let source = ed.scene.get(id).cloned().ok_or("The selected object no longer exists.")?;
                    if source.soft() { return Err::<String, String>("Choose an editable open sheet mesh.".to_owned()); }
                    let base = ed.scene.eval(&source);
                    let (lo, hi) = base.bounds();
                    let y_span = (hi.y - lo.y).max(1e-5);
                    let mut pins: Vec<u32> = base.pos.iter().enumerate().filter(|(_, p)| p.y >= hi.y - y_span * 0.025).map(|(i, _)| i as u32).collect();
                    if pins.len() >= base.pos.len() {
                        let x_span = (hi.x - lo.x).max(1e-5);
                        pins = base.pos.iter().enumerate().filter(|(_, p)| p.x >= hi.x - x_span * 0.025).map(|(i, _)| i as u32).collect();
                    }
                    let floor = lo.z - (hi - lo).max_element().max(1.0) * 3.0;
                    let settings = crate::cloth::ClothConfig { floor_z: Some(floor), ..Default::default() };
                    let draped = crate::cloth::simulate(&base, &pins, settings, 48)?;
                    let mut copy = source.clone();
                    copy.id = crate::scene::new_id();
                    copy.name = format!("{} - Cloth Drape", source.name);
                    copy.mesh = std::sync::Arc::new(draped);
                    copy.mods.clear();
                    copy.prim = None;
                    copy.skin = None;
                    copy.keys.clear();
                    copy.attach = None;
                    copy.rest = None;
                    ed.scene.objects.push(copy);
                    Ok("Created a 48-frame mass-spring cloth drape as a separate mesh. Self-collision and tearing are not implemented.".into())
                }) {
                    Ok(message) => ed.say(message),
                    Err(error) => ed.err(error),
                }
            }
        });
        head(ui, "Geometry Nodes");
        ui.add(Label::new(RichText::new("Build a procedural chain, then apply its evaluated result to the selected mesh. The original scene state remains undoable.").color(DIM)).wrap());
        let graph_count_before = self.graph_ops.len();
        ui.horizontal_wrapped(|ui| {
            if btn(ui, "＋ Subdivide").clicked() { self.graph_ops.push(GeometryOp::Subdivide { levels: 1 }); }
            if btn(ui, "＋ Smooth").clicked() { self.graph_ops.push(GeometryOp::Smooth { factor: 0.25, iterations: 1 }); }
            if btn(ui, "＋ Transform").clicked() { self.graph_ops.push(GeometryOp::Transform { translation: Vec3::ZERO, rotation: Vec3::ZERO, scale: Vec3::ONE }); }
            if btn(ui, "＋ Array").clicked() { self.graph_ops.push(GeometryOp::Array { count: 3, offset: Vec3::new(1.5,0.0,0.0), relative: false }); }
            if btn(ui, "＋ Mirror").clicked() { self.graph_ops.push(GeometryOp::Mirror { axis: [true,false,false], merge: 0.001, clip: true }); }
            if btn(ui, "＋ Bevel").clicked() { self.graph_ops.push(GeometryOp::Bevel { width: 0.05, segments: 3, angle: 30.0 }); }
            if btn(ui, "＋ Displace").clicked() { self.graph_ops.push(GeometryOp::Displace { strength: 0.1, scale: 1.0, seed: 1 }); }
            if btn(ui, "＋ Solidify").clicked() { self.graph_ops.push(GeometryOp::Solidify { thickness: 0.1, offset: -1.0 }); }
            if btn(ui, "＋ Decimate").clicked() { self.graph_ops.push(GeometryOp::Decimate { ratio: 0.5 }); }
            if btn(ui, "＋ Weld").clicked() { self.graph_ops.push(GeometryOp::Weld { distance: 0.001 }); }
            if btn(ui, "＋ Cast").clicked() { self.graph_ops.push(GeometryOp::Cast { factor: 0.5 }); }
            if btn(ui, "＋ Triangulate").clicked() { self.graph_ops.push(GeometryOp::Triangulate); }
            if btn(ui, "＋ Wireframe").clicked() { self.graph_ops.push(GeometryOp::Wireframe { thickness: 0.025 }); }
            if btn(ui, "＋ Join").clicked() { self.graph_ops.push(GeometryOp::Join); }
        });
        if self.graph_ops.len() > graph_count_before {
            for index in graph_count_before..self.graph_ops.len() {
                if index > 0 && !self.graph_links.iter().any(|(_, to)| *to == index) {
                    self.graph_links.push((index - 1, index));
                }
            }
        }
        // A draggable visual graph canvas. The visible links mirror the current
        // execution chain; detailed node parameters remain editable below.
        if !self.graph_ops.is_empty() {
            if self.graph_positions.len() != self.graph_ops.len() {
                self.graph_positions = (0..self.graph_ops.len())
                    .map(|i| pos2(12.0 + i as f32 * 150.0, 34.0))
                    .collect();
            }
            head(ui, "Node Graph · Visual Layout");
            ui.label(RichText::new("Drag nodes to arrange the graph. Ports and wires show the current evaluation flow.").color(DIM).small());
            let content_width = (self.graph_ops.len() as f32 * 150.0 + 24.0).max(ui.available_width());
            ScrollArea::horizontal().id_salt("geometry_graph_canvas_scroll").show(ui, |ui| {
                ui.set_min_width(content_width);
                let (canvas, _) = ui.allocate_exact_size(vec2(content_width, 142.0), Sense::hover());
                let painter = ui.painter_at(canvas);
                painter.rect_filled(canvas, 8.0, BG);
                for (from, to) in &self.graph_links {
                    if *from >= self.graph_positions.len() || *to >= self.graph_positions.len() { continue; }
                    let a = self.graph_positions[*from].to_vec2() + vec2(112.0, 28.0);
                    let b = self.graph_positions[*to].to_vec2() + vec2(0.0, 28.0);
                    let bend = (b.x - a.x).abs().max(18.0) * 0.5;
                    let p1 = a + vec2(bend, 0.0);
                    let p2 = b - vec2(bend, 0.0);
                    let mut previous = a;
                    for step in 1..=16 {
                        let t = step as f32 / 16.0;
                        let u = 1.0 - t;
                        let point = a * (u*u*u) + p1 * (3.0*u*u*t) + p2 * (3.0*u*t*t) + b * (t*t*t);
                        painter.line_segment([canvas.min + previous, canvas.min + point], Stroke::new(2.0, Color32::from_rgb(80, 170, 220)));
                        previous = point;
                    }
                }
                for i in 0..self.graph_ops.len() {
                    let pos = canvas.min + self.graph_positions[i].to_vec2();
                    let card = Rect::from_min_size(pos, vec2(112.0, 56.0));
                    let response = ui.interact(card, ui.id().with(("geometry_graph_node", i)), Sense::drag());
                    if response.dragged() {
                        self.graph_positions[i] += response.drag_delta();
                    }
                    painter.rect_filled(card, 7.0, RAISED);
                    painter.line_segment([card.left_top(), card.right_top()], Stroke::new(2.0, RED));
                    let name = match &self.graph_ops[i] {
                        GeometryOp::Subdivide { .. } => "Subdivision",
                        GeometryOp::Smooth { .. } => "Smooth",
                        GeometryOp::Transform { .. } => "Transform",
                        GeometryOp::Array { .. } => "Array",
                        GeometryOp::Mirror { .. } => "Mirror",
                        GeometryOp::Bevel { .. } => "Bevel",
                        GeometryOp::Displace { .. } => "Displace",
                        GeometryOp::Solidify { .. } => "Solidify",
                        GeometryOp::Decimate { .. } => "Decimate",
                        GeometryOp::Weld { .. } => "Weld",
                        GeometryOp::Cast { .. } => "Cast",
                        GeometryOp::Triangulate => "Triangulate",
                        GeometryOp::Wireframe { .. } => "Wireframe",
                        GeometryOp::Join => "Join",
                        GeometryOp::Input => "Group Input",
                    };
                    painter.text(card.center(), Align2::CENTER_CENTER, name, FontId::proportional(12.0), TEXT);
                    let input_rect = Rect::from_center_size(pos + vec2(0.0, 28.0), vec2(18.0, 18.0));
                    let output_rect = Rect::from_center_size(pos + vec2(112.0, 28.0), vec2(18.0, 18.0));
                    let input = ui.interact(input_rect, ui.id().with(("geometry_graph_input", i)), Sense::click()).on_hover_text("Connect from selected output");
                    let output = ui.interact(output_rect, ui.id().with(("geometry_graph_output", i)), Sense::click()).on_hover_text("Select this output");
                    painter.circle_filled(input_rect.center(), 5.0, if input.hovered() { Color32::WHITE } else { Color32::from_rgb(80, 170, 220) });
                    painter.circle_filled(output_rect.center(), 5.0, if output.hovered() || self.graph_link_from == Some(i) { Color32::WHITE } else { Color32::from_rgb(95, 190, 130) });
                    if output.clicked() { self.graph_link_from = Some(i); self.graph_notice = None; }
                    if input.clicked() {
                        if let Some(from) = self.graph_link_from.take() {
                            let target_is_join = matches!(self.graph_ops.get(i), Some(GeometryOp::Join));
                            let target_is_input = matches!(self.graph_ops.get(i), Some(GeometryOp::Input));
                            let has_input = self.graph_links.iter().any(|(_, to)| *to == i);
                            if from >= i {
                                self.graph_notice = Some("Connect from an earlier node to a later node to keep the graph acyclic.".into());
                            } else if target_is_input {
                                self.graph_notice = Some("Group Input cannot receive a connection.".into());
                            } else if !target_is_join && has_input {
                                self.graph_notice = Some("This node accepts one input. Use Join to combine branches.".into());
                            } else if !self.graph_links.contains(&(from, i)) {
                                self.graph_links.push((from, i));
                                self.graph_notice = Some(format!("Connected Node {} → Node {}.", from + 1, i + 1));
                            }
                        }
                    }
                    if response.hovered() { painter.rect_stroke(card, 7.0, Stroke::new(1.0, Color32::WHITE), StrokeKind::Inside); }
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if let Some(from) = self.graph_link_from {
                    ui.label(RichText::new(format!("Output selected: Node {}", from + 1)).color(Color32::from_rgb(95, 190, 130)).small());
                    if btn(ui, "Cancel link").clicked() { self.graph_link_from = None; }
                } else {
                    ui.label(RichText::new("Click an output, then another node's input to connect them.").color(DIM).small());
                }
            });
            if let Some(message) = &self.graph_notice {
                let good = message.starts_with("Connected");
                ui.label(RichText::new(message).color(if good { Color32::from_rgb(95, 190, 130) } else { Color32::from_rgb(235, 145, 85) }).small());
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Graph Output:").color(DIM));
                for i in 0..self.graph_ops.len() {
                    let selected = self.graph_output.unwrap_or(self.graph_ops.len().saturating_sub(1)) == i;
                    if ui.selectable_label(selected, format!("Node {}", i + 1)).clicked() { self.graph_output = Some(i); }
                }
            });
            if !self.graph_links.is_empty() {
                ui.label(RichText::new("Connections").font(bold(11.5)).color(TEXT));
                let mut unlink = None;
                for (link_index, (from, to)) in self.graph_links.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Node {} → Node {}", from + 1, to + 1)).color(DIM).small());
                        if icon(ui, ph::X, false, 20.0, "Disconnect nodes").clicked() { unlink = Some(link_index); }
                    });
                }
                if let Some(index) = unlink { self.graph_links.remove(index); }
            }
        }
        let mut remove = None;
        let mut move_node = None;
        let graph_len = self.graph_ops.len();
        for (i, op) in self.graph_ops.iter_mut().enumerate() {
            ui.push_id(("geometry_node", i), |ui| {
                egui::Frame::new().fill(BG).stroke(Stroke::new(1.0, LINE)).inner_margin(8).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Node {}", i + 1)).font(bold(12.5)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon(ui, ph::TRASH, false, 24.0, "Remove node").clicked() { remove = Some(i); }
                            if i > 0 && icon(ui, ph::CARET_UP, false, 24.0, "Move node earlier").clicked() { move_node = Some((i, i - 1)); }
                            if i + 1 < graph_len && icon(ui, ph::CARET_DOWN, false, 24.0, "Move node later").clicked() { move_node = Some((i, i + 1)); }
                        });
                    });
                    match op {
                        GeometryOp::Subdivide { levels } => { ui.label("Subdivision"); islide(ui, "Levels", levels, 1..=4); }
                        GeometryOp::Smooth { factor, iterations } => { ui.label("Smooth"); slide(ui, "Factor", factor, 0.0..=1.0); islide(ui, "Iterations", iterations, 1..=100); }
                        GeometryOp::Transform { translation, rotation, scale } => {
                            ui.label("Transform");
                            vec3(ui, "Translation", translation, 0.02, "");
                            vec3(ui, "Rotation", rotation, 0.02, " rad");
                            vec3(ui, "Scale", scale, 0.01, "");
                        }
                        GeometryOp::Array { count, offset, relative } => {
                            ui.label("Array");
                            islide(ui, "Count", count, 1..=100);
                            vec3(ui, "Offset", offset, 0.02, "");
                            ui.checkbox(relative, "Offset is in object sizes");
                        }
                        GeometryOp::Mirror { axis, merge, clip } => {
                            ui.label("Mirror");
                            row(ui, "Axis", |ui| { for k in 0..3 { ui.toggle_value(&mut axis[k], ["X","Y","Z"][k]); } });
                            num(ui, "Merge distance", merge, 0.001);
                            ui.checkbox(clip, "Clip at mirror plane");
                        }
                        GeometryOp::Bevel { width, segments, angle } => {
                            ui.label("Bevel");
                            num(ui, "Width", width, 0.003);
                            islide(ui, "Segments", segments, 1..=12);
                            slide(ui, "Angle limit", angle, 0.0..=180.0);
                        }
                        GeometryOp::Displace { strength, scale, seed } => {
                            ui.label("Displace");
                            num(ui, "Strength", strength, 0.005);
                            num(ui, "Noise size", scale, 0.01);
                            islide(ui, "Seed", seed, 0..=100);
                        }
                        GeometryOp::Solidify { thickness, offset } => {
                            ui.label("Solidify");
                            num(ui, "Thickness", thickness, 0.005);
                            slide(ui, "Offset", offset, -1.0..=1.0);
                        }
                        GeometryOp::Decimate { ratio } => {
                            ui.label("Decimate");
                            slide(ui, "Keep ratio", ratio, 0.01..=1.0);
                        }
                        GeometryOp::Weld { distance } => {
                            ui.label("Weld");
                            num(ui, "Merge distance", distance, 0.001);
                        }
                        GeometryOp::Cast { factor } => {
                            ui.label("Cast to sphere");
                            slide(ui, "Factor", factor, 0.0..=1.0);
                        }
                        GeometryOp::Triangulate => { ui.label("Convert faces to triangles"); }
                        GeometryOp::Wireframe { thickness } => {
                            ui.label("Wireframe");
                            num(ui, "Thickness", thickness, 0.005);
                        }
                        GeometryOp::Input | GeometryOp::Join => { ui.label("Input / Join node"); }
                    }
                });
            });
        }
        if let Some(i) = remove {
            self.graph_ops.remove(i);
            self.graph_positions.remove(i);
            self.graph_links.retain(|(from, to)| *from != i && *to != i);
            for (from, to) in &mut self.graph_links { if *from > i { *from -= 1; } if *to > i { *to -= 1; } }
            self.graph_output = self.graph_output.map(|out| if out == i { self.graph_ops.len().saturating_sub(1) } else if out > i { out - 1 } else { out });
            self.graph_link_from = None;
        } else if let Some((a, b)) = move_node {
            self.graph_ops.swap(a, b);
            if self.graph_positions.len() > b { self.graph_positions.swap(a, b); }
            for (from, to) in &mut self.graph_links {
                if *from == a { *from = b; } else if *from == b { *from = a; }
                if *to == a { *to = b; } else if *to == b { *to = a; }
            }
        }
        ui.horizontal(|ui| {
            if btn(ui, "Clear graph").clicked() { self.graph_ops.clear(); self.graph_preview = None; }
            if btn(ui, "Preview graph").on_hover_text("Evaluate a non-destructive snapshot without changing the selected mesh").clicked() {
                let mut nodes = vec![GeometryNode { id: 0, inputs: vec![], op: GeometryOp::Input }];
                for (i, op) in self.graph_ops.iter().cloned().enumerate() {
                    let mut inputs: Vec<u32> = self.graph_links.iter().filter(|(_, to)| *to == i).map(|(from, _)| *from as u32 + 1).collect();
                    if inputs.is_empty() { inputs.push(0); }
                    nodes.push(GeometryNode { id: i as u32 + 1, inputs, op });
                }
                let output = self.graph_output.filter(|i| *i < self.graph_ops.len()).map(|i| i as u32 + 1).unwrap_or(self.graph_ops.len() as u32);
                let graph = GeometryGraph { nodes, output };
                let source = ed.scene.eval(o);
                match graph.evaluate(&source) {
                    Ok((mesh, stats)) => {
                        let report = crate::production::analyze(&mesh);
                        self.graph_preview = Some(format!("Preview snapshot · {} nodes · {} vertices · {} faces · {:.1}% UV coverage. Refresh after changing nodes.", stats.evaluated_nodes, stats.output_vertices, stats.output_faces, report.uv_coverage * 100.0));
                    }
                    Err(error) => self.graph_preview = Some(format!("Preview failed: {error}")),
                }
            }
            if btn(ui, "Apply graph").clicked() {
                let mut nodes = vec![GeometryNode { id: 0, inputs: vec![], op: GeometryOp::Input }];
                for (i, op) in self.graph_ops.iter().cloned().enumerate() {
                    let mut inputs: Vec<u32> = self.graph_links.iter().filter(|(_, to)| *to == i).map(|(from, _)| *from as u32 + 1).collect();
                    if inputs.is_empty() { inputs.push(0); }
                    nodes.push(GeometryNode { id: i as u32 + 1, inputs, op });
                }
                let output = self.graph_output.filter(|i| *i < self.graph_ops.len()).map(|i| i as u32 + 1).unwrap_or(self.graph_ops.len() as u32);
                let graph = GeometryGraph { nodes, output };
                let id = o.id;
                match ed.atomic("Apply Geometry Nodes", |ed| {
                    let source = {
                        let object = ed.scene.get(id).ok_or("The selected object no longer exists.")?;
                        if object.soft() { return Err("Choose an editable mesh object.".into()); }
                        ed.scene.eval(object)
                    };
                    let (mesh, stats) = graph.evaluate(&source)?;
                    let object = ed.scene.get_mut(id).ok_or("The selected object no longer exists.")?;
                    object.mesh = std::sync::Arc::new(mesh);
                    object.mods.clear();
                    object.prim = None;
                    Ok(format!("Applied {} geometry nodes: {} vertices and {} faces.", stats.evaluated_nodes, stats.output_vertices, stats.output_faces))
                }) {
                    Ok(message) => ed.say(message),
                    Err(error) => ed.err(error),
                }
            }
        });
        if let Some(preview) = &self.graph_preview {
            ui.add(Label::new(RichText::new(preview).color(DIM).small()).wrap());
        }
        let mut save_graph = false;
        let mut apply_asset = None;
        let mut delete_asset = None;
        ui.horizontal(|ui| {
            if btn(ui, "Save reusable graph").clicked() { save_graph = true; }
        });
        if !ed.scene.geometry_graphs.is_empty() {
            head(ui, "Saved Geometry Graphs");
            for (index, asset) in ed.scene.geometry_graphs.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&asset.name).color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon(ui, ph::TRASH, false, 24.0, "Delete saved graph").clicked() { delete_asset = Some(index); }
                        if btn(ui, "Apply").clicked() { apply_asset = Some((index, asset.graph.clone())); }
                    });
                });
            }
        }
        if save_graph {
            if self.graph_ops.is_empty() {
                ed.err("Add at least one node before saving a reusable graph.");
            } else {
                let mut nodes = vec![GeometryNode { id: 0, inputs: vec![], op: GeometryOp::Input }];
                for (i, op) in self.graph_ops.iter().cloned().enumerate() {
                    let mut inputs: Vec<u32> = self.graph_links.iter().filter(|(_, to)| *to == i).map(|(from, _)| *from as u32 + 1).collect();
                    if inputs.is_empty() { inputs.push(0); }
                    nodes.push(GeometryNode { id: i as u32 + 1, inputs, op });
                }
                let output = self.graph_output.filter(|i| *i < self.graph_ops.len()).map(|i| i as u32 + 1).unwrap_or(self.graph_ops.len() as u32);
                let graph = GeometryGraph { nodes, output };
                match graph.validate() {
                    Err(error) => ed.err(error),
                    Ok(()) => match ed.atomic("Save Geometry Graph", |ed| {
                        let mut index = 1usize;
                        let name = loop {
                            let candidate = format!("Geometry Graph {index:03}");
                            if !ed.scene.geometry_graphs.iter().any(|asset| asset.name == candidate) { break candidate; }
                            index += 1;
                        };
                        ed.scene.geometry_graphs.push(crate::geometry_nodes::GeometryAsset { name: name.clone(), graph });
                        Ok(format!("Saved {name} to this project."))
                    }) {
                        Ok(message) => ed.say(message),
                        Err(error) => ed.err(error),
                    }
                }
            }
        }
        if let Some((index, graph)) = apply_asset {
            let id = o.id;
            match ed.atomic("Apply Saved Geometry Graph", |ed| {
                let source = {
                    let object = ed.scene.get(id).ok_or("The selected object no longer exists.")?;
                    if object.soft() { return Err("Choose an editable mesh object.".into()); }
                    ed.scene.eval(object)
                };
                let (mesh, stats) = graph.evaluate(&source)?;
                let object = ed.scene.get_mut(id).ok_or("The selected object no longer exists.")?;
                object.mesh = std::sync::Arc::new(mesh);
                object.mods.clear();
                object.prim = None;
                let name = ed.scene.geometry_graphs.get(index).map(|a| a.name.as_str()).unwrap_or("Saved graph");
                Ok(format!("Applied {name}: {} vertices and {} faces.", stats.output_vertices, stats.output_faces))
            }) {
                Ok(message) => ed.say(message),
                Err(error) => ed.err(error),
            }
        }
        if let Some(index) = delete_asset {
            match ed.atomic("Delete Geometry Graph", |ed| {
                if index >= ed.scene.geometry_graphs.len() { return Err("Saved graph no longer exists.".into()); }
                let removed = ed.scene.geometry_graphs.remove(index);
                Ok(format!("Deleted {}.", removed.name))
            }) {
                Ok(message) => ed.say(message),
                Err(error) => ed.err(error),
            }
        }
        if self.graph_ops.is_empty() { ui.label(RichText::new("No procedural operations yet. Add a node above to start.").color(DIM).small()); }
    }

    fn mods(&mut self, ui: &mut Ui, ed: &mut Editor, o: &mut Object) -> Option<&'static str> {
        let mut ch = None;
        ui.menu_button(RichText::new(format!("{}  Add modifier", ph::PLUS)), |ui| { ui.set_min_width(190.0); ui.spacing_mut().item_spacing.y = 0.0; for m in Mod::all() { if pick(ui, mod_icon(&m), m.name()).clicked() { let mut m = m; if let Mod::Bevel { width, .. } = &mut m { let (a, b) = o.mesh.bounds(); *width = (b - a).max_element() * 0.04; } o.mods.push(Modifier { on: true, m }); ch = Some("Add Modifier"); ui.close_menu(); } } });
        if o.mods.is_empty() { ui.add_space(6.0); ui.add(Label::new(RichText::new("Modifiers change the shape without touching the original mesh. You can edit or remove them any time.").color(DIM)).wrap()); }
        let n = o.mods.len();
        let (mut del, mut mv, mut app) = (None, None, None);
        for i in 0..n {
            ui.push_id(i, |ui| egui::Frame::new().fill(BG).stroke(Stroke::new(1.0, LINE)).corner_radius(0).inner_margin(9).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let md = &mut o.mods[i];
                ui.horizontal(|ui| {
                    if icon(ui, if md.on { ph::EYE } else { ph::EYE_SLASH }, false, 24.0, "Turn on or off").clicked() { md.on = !md.on; ch = Some("Toggle Modifier"); }
                    let q = ui.allocate_exact_size(vec2(20.0, 24.0), Sense::hover()).0;
                    glyph(ui.painter(), q.center(), mod_icon(&md.m), 15.0, fade(DIM, if md.on { 1.0 } else { 0.4 }));
                    ui.label(RichText::new(md.m.name()).font(bold(13.5)).color(if md.on { TEXT } else { DIM }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 1.0;
                        if icon(ui, ph::X, false, 24.0, "Remove").clicked() { del = Some(i); }
                        if icon(ui, ph::CHECK, false, 24.0, "Apply to the mesh").clicked() { app = Some(i); }
                        if i + 1 < n && icon(ui, ph::CARET_DOWN, false, 24.0, "Run later").clicked() { mv = Some((i, i + 1)); }
                        if i > 0 && icon(ui, ph::CARET_UP, false, 24.0, "Run earlier").clicked() { mv = Some((i, i - 1)); }
                    });
                });
                let mut hide = None;
                let c = match &mut md.m {
                    Mod::Subsurf { levels } => islide(ui, "Levels", levels, 0..=5),
                    Mod::Mirror { axis, merge, clip } => { let mut c = row(ui, "Axis", |ui| { let mut c = false; for k in 0..3 { c |= ui.toggle_value(&mut axis[k], ["X", "Y", "Z"][k]).changed(); } c }); c |= num(ui, "Merge distance", merge, 0.001); c |= ui.checkbox(clip, "Cut at the mirror line").changed(); c }
                    Mod::Array { count, offset, relative } => islide(ui, "Count", count, 1..=50) | vec3(ui, "Offset", offset, 0.02, "") | ui.checkbox(relative, "Offset is in object sizes").changed(),
                    Mod::RadialArray { count, axis: a, angle } => islide(ui, "Count", count, 1..=64) | axis(ui, "ra", a) | slide(ui, "Angle", angle, -360.0..=360.0),
                    Mod::Solidify { thickness, offset } => num(ui, "Thickness", thickness, 0.005) | slide(ui, "Offset", offset, -1.0..=1.0),
                    Mod::Bevel { width, segs, angle } => num(ui, "Width", width, 0.003) | islide(ui, "Segments", segs, 1..=12) | slide(ui, "Angle limit", angle, 0.0..=180.0),
                    Mod::Boolean { op, target } => {
                        let mut c = false;
                        if let Some(x) = segments(ui, "bool", *op, &[(BoolOp::Difference, "Subtract".into(), ""), (BoolOp::Union, "Union".into(), ""), (BoolOp::Intersect, "Intersect".into(), "")], 28.0) { *op = x; c = true; }
                        row(ui, "Object", |ui| ComboBox::from_id_salt("bt").width(ui.available_width() - 8.0).selected_text(target.and_then(|t| ed.scene.get(t)).map(|o| o.name.as_str()).unwrap_or("Choose…")).show_ui(ui, |ui| for x in ed.scene.objects.iter().filter(|x| x.id != o.id) { if ui.selectable_label(*target == Some(x.id), &x.name).clicked() { *target = Some(x.id); hide = Some(x.id); c = true; } }));
                        c
                    }
                    Mod::Decimate { ratio } => slide(ui, "Keep", ratio, 0.01..=1.0),
                    Mod::Remesh { res } => islide(ui, "Detail", res, 8..=160),
                    Mod::Smooth { factor, iters } => slide(ui, "Strength", factor, 0.0..=1.0) | islide(ui, "Repeat", iters, 1..=50),
                    Mod::SimpleDeform { kind, axis: a, amount } => { let mut c = false; if let Some(k) = segments(ui, "sd", *kind, &[(Deform::Twist, "Twist".into(), ""), (Deform::Bend, "Bend".into(), ""), (Deform::Taper, "Taper".into(), ""), (Deform::Stretch, "Stretch".into(), "")], 28.0) { *kind = k; c = true; } c | axis(ui, "sda", a) | slide(ui, "Amount", amount, -360.0..=360.0) }
                    Mod::Displace { strength, scale, seed } => num(ui, "Strength", strength, 0.005) | num(ui, "Noise size", scale, 0.01) | islide(ui, "Seed", seed, 0..=100),
                    Mod::Cast { factor } => slide(ui, "Amount", factor, -1.0..=2.0),
                    Mod::Wireframe { thickness } => num(ui, "Thickness", thickness, 0.002),
                    Mod::Skin { radius, sides, smooth } => num(ui, "Radius", radius, 0.005) | islide(ui, "Sides", sides, 3..=32) | islide(ui, "Smoothing", smooth, 0..=5),
                    Mod::Screw { angle, steps, height } => slide(ui, "Angle", angle, -1440.0..=1440.0) | islide(ui, "Steps", steps, 2..=128) | num(ui, "Height", height, 0.02),
                    Mod::Triangulate => false,
                    Mod::Weld { dist } => num(ui, "Distance", dist, 0.001),
                };
                if c { ch = Some("Modifier"); }
                if let Some(h) = hide { self.changed(ed, "Boolean"); if let Some(x) = ed.scene.get_mut(h) { x.visible = false; } ed.say("The cutter is hidden. Show it again from the scene list."); }
            }));
        }
        if let Some(i) = del { o.mods.remove(i); ch = Some("Remove Modifier"); }
        if let Some((a, b)) = mv { o.mods.swap(a, b); ch = Some("Reorder Modifiers"); }
        if let Some(i) = app { ed.apply_mod(i); return None; }
        ch
    }

    fn mats(&mut self, ui: &mut Ui, ed: &mut Editor, o: &mut Object) -> Option<&'static str> {
        let mut ch = None;
        self.mat = self.mat.min(o.mats.len().saturating_sub(1));
        for i in 0..o.mats.len() {
            let (r, s) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let on = i == self.mat;
            if s.hovered() { ui.painter().rect_filled(r, 0.0, RAISED); }
            hilite(ui.painter(), r, ui.ctx().animate_bool_with_time(s.id.with("on"), on, 0.16));
            let c = o.mats[i].color;
            ui.painter().circle(r.left_center() + vec2(18.0, 0.0), 8.5, Rgba::from_rgb(c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2)), Stroke::new(1.0, Color32::from_white_alpha(50)));
            ui.painter().text(r.left_center() + vec2(36.0, 0.0), Align2::LEFT_CENTER, &o.mats[i].name, font(13.5), TEXT);
            if s.clicked() { self.mat = i; }
        }
        ui.horizontal(|ui| {
            if btn(ui, format!("{}  New", ph::PLUS)).clicked() { let mut m = o.mats.get(self.mat).cloned().unwrap_or_default(); m.name = format!("Material {}", o.mats.len() + 1); o.mats.push(m); self.mat = o.mats.len() - 1; ch = Some("New Material"); }
            if o.mats.len() > 1 && btn(ui, "Remove").clicked() { let k = self.mat; o.mats.remove(k); std::sync::Arc::make_mut(&mut o.mesh).faces.iter_mut().for_each(|f| if f.mat as usize > k || f.mat as usize == k && k > 0 { f.mat -= 1; }); self.mat = 0; ch = Some("Remove Material"); }
            if ed.mode == Mode::Edit && btn(ui, "Assign to selection").clicked() { let k = self.mat as u16; let f = ed.esel.f.clone(); std::sync::Arc::make_mut(&mut o.mesh).faces.iter_mut().zip(f).for_each(|(f, s)| if s { f.mat = k; }); ch = Some("Assign Material"); }
        });
        if o.mats.is_empty() { return ch; }
        let m = &mut o.mats[self.mat];
        ui.add_space(4.0);
        if row(ui, "Name", |ui| ui.add(TextEdit::singleline(&mut m.name).desired_width(f32::INFINITY).margin(vec2(8.0, 4.0))).changed()) { ch = Some("Rename Material"); }
        row(ui, "Color", |ui| {
            let mut c = [m.color[0], m.color[1], m.color[2]].map(|x| (x * 255.0).round() as u8);
            ui.spacing_mut().interact_size.x = 60.0;
            if ui.color_edit_button_srgb(&mut c).changed() { m.color = [c[0] as f32 / 255., c[1] as f32 / 255., c[2] as f32 / 255., m.color[3]]; ch = Some("Color"); }
            let id = Id::new(("hex", o.id, self.mat));
            let now = format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
            let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or(now.clone());
            let e = ui.add(TextEdit::singleline(&mut t).desired_width(74.0).margin(vec2(8.0, 4.0)));
            if e.has_focus() { ui.data_mut(|d| d.insert_temp(id, t.clone())); } else { ui.data_mut(|d| d.remove::<String>(id)); }
            if e.lost_focus() && t != now { if let Ok(Ok(h)) = u32::from_str_radix(t.trim().trim_start_matches('#'), 16).map(|h| if t.trim().trim_start_matches('#').len() == 6 { Ok(h) } else { Err(()) }) { m.color = [(h >> 16 & 255) as f32 / 255., (h >> 8 & 255) as f32 / 255., (h & 255) as f32 / 255., m.color[3]]; ch = Some("Color"); } }
        });
        if slide(ui, "Metallic", &mut m.metallic, 0.0..=1.0) | slide(ui, "Roughness", &mut m.roughness, 0.0..=1.0) | slide(ui, "Glow", &mut m.emission, 0.0..=3.0) | slide(ui, "Opacity", &mut m.color[3], 0.05..=1.0) { ch = Some("Material"); }
        row(ui, "Texture", |ui| {
            if let Some(t) = &m.tex { ui.add(Label::new(&t.name).truncate()); if btn(ui, "Remove").clicked() { m.tex = None; ch = Some("Remove Texture"); } }
            else {
                if btn(ui, "Load image…").clicked() { crate::files::pick(crate::files::Pick::Image); }
                if let Some(p) = crate::files::take(crate::files::Pick::Image) { match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| image::load_from_memory(&b).map(|_| b).map_err(|e| e.to_string())) { Ok(bytes) => { m.tex = Some(std::sync::Arc::new(Tex { name: p.file_name().unwrap_or_default().to_string_lossy().into(), bytes, id: new_id() })); m.color = [1., 1., 1., m.color[3]]; ch = Some("Texture"); } Err(e) => ed.err(format!("Couldn't load that image: {e}")) } } }
        });
        let mut skin = None;
        row(ui, "Ready-made", |ui| { ComboBox::from_id_salt("skin").width(ui.available_width() - 8.0).selected_text("Pick a texture").show_ui(ui, |ui| for t in crate::tex::PRESETS { if ui.selectable_label(false, t).clicked() { skin = Some(t); } }); });
        head(ui,"Surface finishes");
        ui.horizontal_wrapped(|ui| {
            for (name, rgb, metal, rough) in [
                ("Gold",[1.,0.77,0.34],1.,0.21),("Chrome",[0.89,0.91,0.94],1.,0.07),
                ("Copper",[0.96,0.58,0.39],1.,0.26),("Lacquer",[0.78,0.025,0.055],0.32,0.15),
                ("Porcelain",[0.95,0.94,0.90],0.,0.19),("Graphite",[0.24,0.25,0.27],0.72,0.42)] {
                if btn(ui,name).clicked() {
                    m.color=[rgb[0],rgb[1],rgb[2],1.]; m.metallic=metal; m.roughness=rough; m.emission=0.;
                    ed.shading=crate::render::Shading::Material;
                    ch=Some("Surface finish");
                }
            }
        });
        head(ui, "Material Node Graph");
        ui.label(RichText::new("Build and evaluate a reusable PBR material graph.").small().color(DIM));
        if btn(ui, "Create PBR Node Graph").clicked() {
            let graph=crate::studio::MaterialGraph {
                nodes:vec![
                    crate::studio::MaterialNode{id:1,op:crate::studio::MaterialNodeOp::Color(m.color)},
                    crate::studio::MaterialNode{id:2,op:crate::studio::MaterialNodeOp::Metallic(m.metallic)},
                    crate::studio::MaterialNode{id:3,op:crate::studio::MaterialNodeOp::Roughness(m.roughness)},
                    crate::studio::MaterialNode{id:4,op:crate::studio::MaterialNodeOp::Emission(m.emission)},
                    crate::studio::MaterialNode{id:5,op:crate::studio::MaterialNodeOp::Output},
                ],
                links:vec![(1,2),(2,3),(3,4),(4,5)],output:5
            };
            match ed.atomic("Create PBR Material Graph",|ed|{
                let index=ed.scene.material_graphs.len()+1;
                ed.scene.material_graphs.push(crate::studio::MaterialGraphAsset{name:format!("PBR Graph {index:03}"),graph});
                Ok("Created a connected PBR material node graph.".to_owned())
            }) {Ok(msg)=>ed.say(msg),Err(err)=>ed.err(err)}
        }
        let mut graph_edit=ed.scene.material_graphs.last().map(|a|(a.name.clone(),a.graph.clone()));
        let mut graph_changed=false;
        if let Some((graph_name,graph))=&mut graph_edit {
            ui.label(RichText::new(format!("Active graph: {} · {} nodes · {} links",graph_name,graph.nodes.len(),graph.links.len())).small().color(DIM));
            for node in &mut graph.nodes {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Node {}",node.id)).monospace().small().color(DIM));
                    match &mut node.op {
                        crate::studio::MaterialNodeOp::Color(color)=> {
                            for channel in 0..4 { let response=ui.add_sized([36.0,24.0],DragValue::new(&mut color[channel]).speed(0.01).range(0.0..=1.0).max_decimals(2)); graph_changed|=response.changed(); }
                            ui.label("Color");
                        }
                        crate::studio::MaterialNodeOp::Metallic(value)=>{graph_changed|=num(ui,"",value,0.01);ui.label("Metallic");}
                        crate::studio::MaterialNodeOp::Roughness(value)=>{graph_changed|=num(ui,"",value,0.01);ui.label("Roughness");}
                        crate::studio::MaterialNodeOp::Emission(value)=>{graph_changed|=num(ui,"",value,0.01);ui.label("Emission");}
                        crate::studio::MaterialNodeOp::Output=>{ui.label("Material Output");}
                    }
                });
            }
            ui.label(RichText::new(format!("Connections: {}",graph.links.iter().map(|(a,b)|format!("{a} → {b}")).collect::<Vec<_>>().join(" · "))).small().color(DIM));
            if graph_changed {
                let saved=graph.clone();
                match ed.atomic("Edit Material Node Graph",|ed|{
                    let target=ed.scene.material_graphs.last_mut().ok_or("Material graph was removed.")?;
                    target.graph=saved;
                    Ok("Updated material node graph.".to_owned())
                }) {Ok(_)=>{},Err(error)=>ed.err(error)}
                match graph.evaluate(m){Ok(result)=>{*m=result;ch=Some("Live Material Preview");},Err(error)=>ed.err(error)}
            }
            if btn(ui,"Evaluate PBR Node Graph").clicked() {
                match graph.evaluate(m) { Ok(result)=>{*m=result;ch=Some("Evaluate Material Graph");},Err(error)=>ed.err(error) }
            }
        }
        head(ui, "Asset Browser · Materials");
        if btn(ui,"Save current material to project library").clicked() {
            let material=m.clone();
            match ed.atomic("Save Material Asset",|ed|{
                let index=ed.scene.material_assets.len()+1;
                ed.scene.material_assets.push(crate::studio::MaterialAsset{name:format!("Material Asset {index:03}"),material});
                Ok("Saved material to the project asset library.".to_owned())
            }) {Ok(msg)=>ed.say(msg),Err(err)=>ed.err(err)}
        }
        let mut apply_asset=None;
        for asset in &ed.scene.material_assets {
            if btn(ui,format!("Apply · {}",asset.name)).clicked(){apply_asset=Some(asset.material.clone());}
        }
        if let Some(asset)=apply_asset {*m=asset;ch=Some("Apply Material Asset");}
        head(ui, "Presets");
        ui.horizontal_wrapped(|ui| for (n, me, ro, gl, al) in [("Plastic", 0.0, 0.45, 0.0, 1.0), ("Metal", 1.0, 0.25, 0.0, 1.0), ("Rubber", 0.0, 0.95, 0.0, 1.0), ("Glass", 0.0, 0.05, 0.0, 0.3), ("Neon", 0.0, 0.5, 1.5, 1.0)] { if btn(ui, n).clicked() { (m.metallic, m.roughness, m.emission, m.color[3]) = (me, ro, gl, al); ch = Some("Material Preset"); } });
        if ed.shading != crate::render::Shading::Material { ui.add_space(6.0); if btn(ui, "Switch to Material view").clicked() { ed.shading = crate::render::Shading::Material; } }
        if let Some(t) = skin {
            let l: Vec<_> = ed.sel.iter().filter_map(|i| ed.scene.get(*i)).filter(|o| !o.soft()).map(|o| serde_json::json!({ "op": "texture", "object": o.name, "preset": t })).collect();
            if let Err(e) = crate::agent::run(ed, "build", &serde_json::json!({ "steps": l, "look": false })) { ed.err(e); }
        }
        ch
    }

    fn sculpt(&mut self, ui: &mut Ui, ed: &mut Editor, act: &mut Option<C>) {
        head(ui, "Brush library");
        ui.horizontal_wrapped(|ui| {
            for brush in Brush::ALL {
                let name = match brush {
                    Brush::Draw => "Draw", Brush::Sharp => "Sharp", Brush::Clay => "Clay", Brush::ClayThumb => "Clay Thumb",
                    Brush::Layer => "Layer", Brush::Inflate => "Inflate", Brush::Blob => "Blob", Brush::Crease => "Crease",
                    Brush::Smooth => "Smooth", Brush::Polish => "Polish", Brush::Elastic => "Elastic", Brush::SlideRelax => "Slide Relax", Brush::Flatten => "Flatten",
                    Brush::Scrape => "Scrape", Brush::Pinch => "Pinch", Brush::Grab => "Grab", Brush::Nudge => "Nudge", Brush::Mask => "Mask",
                };
                let tip = match brush {
                    Brush::Draw => "Push the surface along its normals.",
                    Brush::Sharp => "Create narrow, crisp sculptural definition.",
                    Brush::Clay => "Build broad volumes with a clay-like falloff.",
                    Brush::ClayThumb => "Blend and shape raised clay-like forms.",
                    Brush::Layer => "Build a more even layer beneath the brush.",
                    Brush::Inflate => "Expand the surface along its vertex normals.",
                    Brush::Blob => "Build a rounded volume with a soft center.",
                    Brush::Crease => "Press a narrow groove into the surface.",
                    Brush::Smooth => "Relax the surface while protecting open boundaries.",
                    Brush::Polish => "Reduce fine surface noise while preserving the broad form.",
                    Brush::Elastic => "Gently relax vertex spacing while preserving form.",
                    Brush::SlideRelax => "Relax and redistribute surface points while preserving features.",
                    Brush::Flatten => "Flatten the surface toward the brush plane.",
                    Brush::Scrape => "Scrape raised areas toward a plane.",
                    Brush::Pinch => "Pull nearby surface points together.",
                    Brush::Grab => "Move a region while preserving its local shape.",
                    Brush::Nudge => "Slide a surface patch along the stroke direction.",
                    Brush::Mask => "Paint a protected region that other brushes avoid.",
                };
                if ui.selectable_label(ed.brush == brush, name).on_hover_text(tip).clicked() {
                    ed.brush = brush;
                }
            }
        });
        head(ui, match ed.brush { Brush::Draw => "Draw", Brush::Sharp => "Sharp", Brush::Clay => "Clay", Brush::ClayThumb => "Clay Thumb", Brush::Layer => "Layer", Brush::Inflate => "Inflate", Brush::Blob => "Blob", Brush::Crease => "Crease", Brush::Smooth => "Smooth", Brush::Polish => "Polish", Brush::Elastic => "Elastic", Brush::SlideRelax => "Slide Relax", Brush::Flatten => "Flatten", Brush::Scrape => "Scrape", Brush::Pinch => "Pinch", Brush::Grab => "Grab", Brush::Nudge => "Nudge", Brush::Mask => "Mask" });
        slide(ui, "Size", &mut ed.brush_r, 0.02..=3.0);
        slide(ui, "Strength", &mut ed.brush_s, 0.02..=4.0);
        ui.checkbox(&mut ed.sym, "Mirror across X");
        ui.add_space(4.0);
        ui.label(RichText::new("Hold Ctrl to push in, Shift to smooth. Drag outside the model to look around.").color(DIM));
        head(ui, "Mask");
        ui.horizontal(|ui| { if btn(ui, "Clear").clicked() { *act = Some(C::None); } if btn(ui, "Invert").clicked() { *act = Some(C::Invert); } });
        head(ui, "Detail");
        let n = ed.active().map(|o| o.mesh.pos.len()).unwrap_or(0);
        ui.label(RichText::new(format!("{n} vertices")).color(DIM));
        ui.horizontal(|ui| {
            if ui.add_enabled(n < 120_000, Button::new("Subdivide")).clicked() { ed.push("Subdivide"); if let Some(o) = ed.active_mut() { o.mesh = std::sync::Arc::new(catmull_clark(&o.mesh)); o.prim = None; } ed.mask.clear(); }
            if btn(ui, "Remesh").on_hover_text("Rebuild with even quads").clicked() { *act = Some(C::Remesh); }
        });
    }

    /// Settings of the operation that just ran.
    pub fn last_op(&mut self, ctx: &Context, ed: &mut Editor, r: Rect) {
        if ed.modal.is_some() { return; }
        let Some((_, op)) = &ed.last else { return };
        let (mut op, old) = (op.clone(), op.clone());
        let mut close = false;
        let k = ease(since(ctx, Id::new(("op", op.name()))) / 0.2);
        Area::new(Id::new("lastop")).order(Order::Middle).pivot(if r.width() < 700.0 { Align2::LEFT_TOP } else { Align2::LEFT_BOTTOM }).fixed_pos(if r.width() < 700.0 { r.left_top() + vec2(8.0, 38.0) } else { r.left_bottom() + vec2(196.0, -18.0 + (1.0 - k) * 16.0) }).show(ctx, |ui| card(ui, 12, |ui| {
            ui.set_opacity(k);
            ui.set_width(252.0);
            ui.horizontal(|ui| { ui.label(RichText::new(op.name()).font(bold(14.0))); ui.with_layout(Layout::right_to_left(Align::Center), |ui| close = icon(ui, ph::X, false, 22.0, "Close").clicked()); });
            match &mut op {
                Op::Add { prim, o, at } => { let l = prim.labels(); if let Some(s) = l.0 { let r = match prim { Prim::IcoSphere => 1..=6, Prim::Stairs | Prim::Grid => 1..=64, Prim::Path => 2..=64, _ => 3..=128 }; islide(ui, s, &mut o.seg, r); } if let Some(s) = l.1 { islide(ui, s, &mut o.rings, if *prim == Prim::Grid { 1..=64 } else { 2..=64 }); } if let Some(s) = l.2 { slide(ui, s, &mut o.inner, 0.0..=0.98); } if *prim != Prim::Vertex { vec3(ui, "Size", &mut o.size, 0.02, ""); o.size = o.size.max(Vec3::splat(0.001)); } vec3(ui, "Position", at, 0.02, ""); }
                Op::Text { s, size, depth, at } => { row(ui, "Text", |ui| ui.add(TextEdit::singleline(s).desired_width(f32::INFINITY).margin(vec2(8.0, 4.0)))); num(ui, "Height", size, 0.02); num(ui, "Depth", depth, 0.01); *size = size.max(0.01); *depth = depth.max(0.001); vec3(ui, "Position", at, 0.02, ""); }
                Op::Extrude { dist } | Op::ExtrudeEach { dist } => { num(ui, "Distance", dist, 0.01); }
                Op::Inset { w, depth, each } => { num(ui, "Width", w, 0.005); num(ui, "Depth", depth, 0.005); ui.checkbox(each, "Each face on its own"); *w = w.max(0.0); }
                Op::Bevel { w, segs, profile } => { num(ui, "Width", w, 0.005); islide(ui, "Segments", segs, 1..=16); slide(ui, "Roundness", profile, 0.0..=1.0); *w = w.max(0.0); }
                Op::BevelVerts { w } => { num(ui, "Width", w, 0.005); *w = w.max(0.0); }
                Op::LoopCut { cuts, slide: s, .. } => { islide(ui, "Cuts", cuts, 1..=24); slide(ui, "Slide", s, -1.0..=1.0); }
                Op::Subdivide { n, smooth } => { islide(ui, "Cuts", n, 1..=5); slide(ui, "Smoothness", smooth, 0.0..=1.0); }
                Op::Bridge { cuts, twist } => { islide(ui, "Cuts", cuts, 0..=16); row(ui, "Twist", |ui| ui.add(DragValue::new(twist).speed(0.05).range(-64..=64))); }
                Op::MergeDist { d } => { num(ui, "Distance", d, 0.001); *d = d.max(0.0); }
                Op::Poke { off } => { num(ui, "Offset", off, 0.005); }
                Op::Fatten { d } => { num(ui, "Amount", d, 0.005); }
                Op::Smooth { f, n } => { slide(ui, "Strength", f, 0.0..=1.0); islide(ui, "Repeat", n, 1..=50); }
                Op::ToSphere { f } => { slide(ui, "Amount", f, 0.0..=1.0); }
                Op::Random { amt, seed } => { num(ui, "Amount", amt, 0.003); islide(ui, "Seed", seed, 0..=100); }
                Op::Spin { axis: a, angle, steps, height } => { axis(ui, "sp", a); slide(ui, "Angle", angle, -360.0..=360.0); islide(ui, "Steps", steps, 1..=64); num(ui, "Height", height, 0.02); }
                Op::TrisToQuads { angle } | Op::DissolveFlat { angle } => { slide(ui, "Max angle", angle, 0.0..=90.0); }
                Op::Unwrap { angle, margin } => { slide(ui, "Max angle", angle, 10.0..=89.0); slide(ui, "Margin", margin, 0.0..=0.1); }
                Op::Slice { p, n, clear, fill, flip } => {
                    row(ui, "Plane", |ui| for (i, s) in ["X", "Y", "Z"].iter().enumerate() { if ui.selectable_label(*n == Vec3::AXES[i], *s).clicked() { *n = Vec3::AXES[i]; } });
                    vec3(ui, "Position", p, 0.02, "");
                    ui.checkbox(clear, "Remove one side");
                    if *clear { ui.horizontal(|ui| { ui.checkbox(flip, "Other side"); ui.checkbox(fill, "Fill the cut"); }); }
                }
                Op::Remesh { res } => { islide(ui, "Detail", res, 8..=160); }
            }
        }));
        if op != old { ed.adjust(op); }
        if close { ed.last = None; }
    }
}

/// A menu row with an icon.
fn pick(ui: &mut Ui, g: &str, name: &str) -> Response {
    let (r, s) = ui.allocate_exact_size(vec2(ui.available_width().max(190.0), 28.0), Sense::click());
    let h = ui.ctx().animate_bool_with_time(s.id, s.hovered(), 0.09);
    hilite(ui.painter(), r, h);
    glyph(ui.painter(), r.left_center() + vec2(17.0 + h * 3.0, 0.0), g, 19.0 + h * 3.0, Color32::WHITE);
    ui.painter().text(r.left_center() + vec2(35.0 + h * 3.0, 0.0), Align2::LEFT_CENTER, name, font(13.5), mix(TEXT, Color32::WHITE, h));
    s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    s
}

fn glyph_title(ui:&mut Ui, icon:&str, label:&str) {
    let (r,_)=ui.allocate_exact_size(egui::Vec2::splat(22.),Sense::hover());
    glyph(ui.painter(),r.center(),icon,18.,RED);
    ui.label(RichText::new(label).font(bold(14.)).color(TEXT));
}
