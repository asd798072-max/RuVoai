//! RuVoai's studio ribbon, adapted from the compact five-workspace workflow.
use super::*;

enum Item { Cmd(C, &'static str), Sep }
use Item::{Cmd, Sep};

const TABS: [&str; 5] = ["Building", "Animate", "Texturix", "Importing", "Organizing"];

impl App {
    pub(crate) fn ribbon(&mut self, ctx: &Context, act: &mut Option<C>) {
        let flat = |x: i8| egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(x, 0));
        let short = ctx.screen_rect().height() < 480.0;
        let width = ctx.screen_rect().width();
        let compact = width < 720.0;
        let id = Id::new("ribbon tab");
        let saved = ctx.data(|d| d.get_temp::<usize>(id)).unwrap_or(0).min(4);
        let tab = if self.ed.anim { 1 } else { saved };

        TopBottomPanel::top("menus").exact_height(if short { 32.0 } else { 36.0 }).frame(flat(8)).show_separator_line(false).show(ctx, |ui| ui.horizontal_centered(|ui| {
            let (r, s) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
            screens::logo(ui.painter(), self.logo.id(), r.expand(2.0), 1.0, 0.0, Color32::WHITE);
            if s.on_hover_text("RuVoai Studio").clicked() { *act = Some(C::Menu); }
            { let w = &mut ui.visuals_mut().widgets; for w in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] { w.bg_stroke = Stroke::NONE; } w.inactive.weak_bg_fill = Color32::TRANSPARENT; }
            for m in ["File", "Edit", "Add", "View"] { ui.menu_button(m, |ui| self.menu_items(ui, m, act)); }
            if width >= 580.0 {
                ui.menu_button("Window", |ui| {
                    if ui.button("Explorer and Properties").clicked() { *act = Some(C::Panel); ui.close_menu(); }
                    if ui.button("UV editor").clicked() { *act = Some(C::UvWin); ui.close_menu(); }
                    if ui.button("Sculpt tools").clicked() { *act = Some(C::Sculpt); ui.close_menu(); }
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("Keyboard shortcuts").clicked() { *act = Some(C::Keys); ui.close_menu(); }
                    if ui.button("Terms and copyright").clicked() { about::open(ui.ctx()); ui.close_menu(); }
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = self.ed.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or("Untitled".into());
                ui.add(Label::new(RichText::new(name).color(DIM)).truncate());
            });
        }));

        TopBottomPanel::top("tabs row").exact_height(if short { 34.0 } else { 40.0 }).frame(flat(8)).show_separator_line(false).show(ctx, |ui| ui.horizontal_centered(|ui| {
            for (g, c, t) in [(ph::ARROW_U_UP_LEFT, C::Undo, "Undo"), (ph::ARROW_U_UP_RIGHT, C::Redo, "Redo")] {
                if icon(ui, g, false, 30.0, t).clicked() { *act = Some(c); }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primary(ui, "Export").clicked() { *act = Some(C::Export); }
                if icon(ui, ph::PLUGS_CONNECTED, false, 30.0, "Connect an AI").clicked() { *act = Some(C::Link); }
                if icon(ui, ph::SUN_HORIZON, false, 30.0, "Lighting").clicked() { *act = Some(C::Lighting); }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ScrollArea::horizontal().id_salt("tabs scroll").scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (i, n) in TABS.iter().enumerate() {
                            let w = if compact { 78.0 } else { 98.0 };
                            let (r, s) = ui.allocate_exact_size(vec2(w, if short { 30.0 } else { 36.0 }), Sense::click());
                            let on = i == tab;
                            if s.hovered() { ui.painter().rect_filled(r, 4.0, HOVER); }
                            if on {
                                ui.painter().rect_filled(r, 4.0, PICK);
                                ui.painter().hline(r.x_range(), r.bottom() - 1.0, Stroke::new(3.0, RED));
                            }
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, n, font(13.0), if on || s.hovered() { Color32::WHITE } else { DIM });
                            s.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, *n));
                            if s.clicked() { self.pick_tab(i); ctx.data_mut(|d| d.insert_temp(id, i)); }
                        }
                    }));
                });
            });
        }));

        let items: Vec<Item> = match tab {
            1 => vec![Cmd(C::AddKey, "Key"), Cmd(C::Attach, "Attach"), Cmd(C::Detach, "Detach"), Cmd(C::Record, "Record"), Sep, Cmd(C::Sfx, "Audio"), Cmd(C::FrameSel, "Focus")],
            2 => vec![Cmd(C::ShadeM, "Material"), Cmd(C::Panel, "Properties"), Cmd(C::UvWin, "UV layout"), Cmd(C::Checker, "Checker"), Sep, Cmd(C::UvSmart, "Unwrap"), Cmd(C::UvBox, "Box UV"), Cmd(C::UvCyl, "Cylinder"), Cmd(C::UvSphere, "Sphere"), Cmd(C::UvView, "Project")],
            3 => vec![Cmd(C::Import, "Import"), Cmd(C::AddRef, "Reference"), Cmd(C::Open, "Open"), Cmd(C::Save, "Save"), Cmd(C::SaveAs, "Save as"), Sep, Cmd(C::Export, "Export")],
            4 => vec![Cmd(C::Panel, "Panels"), Cmd(C::All, "Select all"), Cmd(C::None, "Clear"), Cmd(C::Invert, "Invert"), Cmd(C::Hide, "Hide"), Cmd(C::Unhide, "Reveal"), Sep, Cmd(C::Join, "Join"), Cmd(C::SepLoose, "Separate"), Cmd(C::Dup, "Duplicate"), Cmd(C::Delete, "Delete"), Cmd(C::FrameAll, "Frame all")],
            _ => match self.ed.mode {
                Mode::Object => vec![Cmd(C::AddMenu, "Add"), Cmd(C::Dup, "Duplicate"), Cmd(C::Delete, "Delete"), Sep, Cmd(C::Move, "Move"), Cmd(C::Rotate, "Rotate"), Cmd(C::Scale, "Scale"), Cmd(C::Join, "Join"), Cmd(C::SepLoose, "Separate"), Cmd(C::Apply, "Apply"), Sep, Cmd(C::Vfx, "VFX"), Cmd(C::FrameAll, "Frame all")],
                Mode::Edit => vec![Cmd(C::SV, "Points"), Cmd(C::SE, "Edges"), Cmd(C::SF, "Faces"), Sep, Cmd(C::Extrude, "Extrude"), Cmd(C::Inset, "Inset"), Cmd(C::Bevel, "Bevel"), Cmd(C::Loop, "Loop cut"), Cmd(C::Knife, "Knife"), Cmd(C::Subdivide, "Divide"), Cmd(C::Bridge, "Bridge"), Cmd(C::Fill, "Fill"), Cmd(C::MergeC, "Merge"), Cmd(C::FlipN, "Flip")],
                Mode::Sculpt => vec![Cmd(C::Remesh, "Remesh"), Cmd(C::Smooth, "Smooth"), Cmd(C::Flat, "Flat"), Cmd(C::Fatten, "Inflate"), Cmd(C::FrameSel, "Focus")],
            },
        };

        let h = if short { 36.0 } else { 42.0 };
        TopBottomPanel::top("ribbon").exact_height(h + 8.0).frame(egui::Frame::new().fill(RAISED).inner_margin(Margin::symmetric(8, 3))).show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let mode = match self.ed.mode { Mode::Object => "Object Mode", Mode::Edit => "Edit Mode", Mode::Sculpt => "Sculpt Mode" };
                ui.menu_button(RichText::new(mode).font(bold(12.5)).color(TEXT), |ui| {
                    for (label, command, active) in [
                        ("Object Mode", C::ObjMode, self.ed.mode == Mode::Object),
                        ("Edit Mode", C::Tab, self.ed.mode == Mode::Edit),
                        ("Sculpt Mode", C::Sculpt, self.ed.mode == Mode::Sculpt),
                    ] {
                        if ui.selectable_label(active, label).clicked() {
                            if !active { *act = Some(command); }
                            ui.close_menu();
                        }
                    }
                });
                ui.separator();
                ScrollArea::horizontal().id_salt("ribbon scroll").scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for item in items {
                        let (c, name) = match item {
                            Sep => { ui.add(Separator::default().vertical().spacing(10.0)); continue; }
                            Cmd(c, name) => (c, name),
                        };
                        let glyph_ = cmds::table().iter().find(|x| x.c == c).map_or(ph::DOT_OUTLINE, |x| x.icon);
                        let on = !matches!(c, C::Panel) && self.live(c);
                        let w = 34.0 + ui.painter().layout_no_wrap(name.into(), font(12.0), TEXT).size().x;
                        let (r, s) = ui.allocate_exact_size(vec2(w.max(58.0), h), Sense::click());
                        let fill = if s.is_pointer_button_down_on() { PICK } else if on { Color32::from_rgb(164, 18, 36) } else if s.hovered() { HOVER } else { BG };
                        ui.painter().rect_filled(r.shrink(1.0), 5.0, fill);
                        glyph(ui.painter(), r.left_center() + vec2(13.0, 0.0), glyph_, 17.0, if on { TEXT } else { RED });
                        ui.painter().text(r.left_center() + vec2(25.0, 0.0), Align2::LEFT_CENTER, name, font(12.0), TEXT);
                        s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
                        if s.clicked() { *act = Some(c); }
                    }
                }));
            });
        });
    }

    fn pick_tab(&mut self, i: usize) {
        let ed = &mut self.ed;
        if i == 1 {
            ed.leave_vfx();
            ed.enter_anim();
        } else {
            ed.leave_anim();
            ed.leave_vfx();
            if i == 0 || i == 2 || i == 3 || i == 4 { ed.set_mode(Mode::Object); }
        }
    }
}

fn cmd_icon(c: C) -> &'static str { cmds::table().iter().find(|x| x.c == c).map_or(ph::DOT_OUTLINE, |x| x.icon) }
