// Copyright (C) 2022

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

// -- Use: ----------------------------------------------------------------
//use rand::distributions::Uniform;
//use rand::Rng;

use eframe::{egui, epaint::Color32, App, Frame};

use crate::model::r3dapp;
// ------------------------------------------------------------------------

trait Ui {
    //    fn create_side_panel(&mut self, ctx: &egui::Context, frame: &Frame);
    fn create_central_panel(&mut self, ctx: &egui::Context, frame: &mut Frame);
    fn draw_contents(&mut self, ui: &mut egui::Ui, screenr: egui::Rect);
    // fn process_keys(&mut self, ui: &mut egui::Ui, r: egui::Rect);
}

trait Scalable {
    fn scale_by(&mut self, s: f32);
}

impl Scalable for Vec<f32> {
    fn scale_by(&mut self, s: f32) {
        self[0] *= s;
        self[1] *= s;
        if self.len() == 3 {
            self[2] *= s;
        }
    }
}

impl Ui for r3dapp::R3dApp {
    fn create_central_panel(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            // The central pane region left after adding TopPanel's and SidePanel

            ui.heading("Projection & Rotation: A. Corbí. DLSI. UA.");
            //ui.hyperlink("https://youtu.be/p4Iz0XJY-Qk?si=p2bfB15RIyTz-N8h");
            ui.hyperlink_to("Original idea from D. Shiffman: 3D Rendering with Rotation and Projection",
                            "https://youtu.be/p4Iz0XJY-Qk?si=p2bfB15RIyTz-N8h");

            ui.horizontal(|ui| {
                ui.label("Made with ");
                ui.hyperlink_to("Rust", "https://www.rust-lang.org");
                ui.label(" + ");
                ui.hyperlink_to("Egui", "https://www.egui.rs");
            });
            
            egui::warn_if_debug_build(ui);

            ui.separator();

            
            ui.horizontal(|ui| {
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Quit").clicked() {
                    //#[cfg(not(target_family = "wasm"))]
                    //0.23: frame.close();
                    ctx.send_viewport_cmd(egui::viewport::ViewportCommand::Close)
                }

                ui.separator();

                ui.vertical(|ui| {
                    egui::widgets::global_dark_light_mode_buttons(ui);
                    ui.checkbox(&mut self.dv, "Show vertices");
                    ui.checkbox(&mut self.perspective, "Apply persp.");

                    let mut astep = self.astep;
                    ui.add(
                        egui::Slider::new(&mut astep, 0.001..=0.09)
                            .text("Angle step")
                            .text_color(Color32::GOLD),
                    );
                    // Check if astep has changed
                    if astep != self.astep {
                        // Yes! update self-astep
                        self.astep = astep;
                    }

                    let mut distance = self.distance;
                    ui.add(
                        egui::Slider::new(&mut distance, 0.2..=5.0)
                            .text("Distance")
                            .text_color(Color32::LIGHT_BLUE),
                    );
                    // Check if distance has changed
                    if distance != self.distance {
                        // Yes! update self-distance
                        self.distance = distance;
                    }

                    ui.separator();
                });
            });

            //ui.separator();

            egui::Window::new("Plot 3D").show(ctx, |ui| {
                ui.label("Play with the controls in the control panel.");
                ui.label("(c) GPL v3, 2023, Antonio-M. Corbí Bellot. DLSI. UA.\n");

                egui::containers::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                    let size = ui.available_size() - [10.0, 2.0].into();
                    //let size = ui.min_size();
                    //let size = eframe::egui::Vec2::new(ui.available_width() * 0.5, ui.available_height() * 0.5);
                    //let size = eframe::egui::Vec2::new(512.0, 256.0);
                    let (response, _painter) = ui.allocate_painter(size, eframe::egui::Sense::drag());

                    ui.set_clip_rect(response.rect);

                    // let _pointer_pos;
                    // // This block from: https://github.com/emilk/egui/pull/1050
                    // {
                    //     _pointer_pos = ctx.pointer_interact_pos().map_or(
                    //         /* or */ egui::Pos2::from([0.0, 0.0]),
                    //         /* map */ |pos| pos,
                    //     );
                    //     // println!("mx: {}, my: {}", pointer_pos.x, pointer_pos.y);
                    // }

                    //self.draw_contents(ui, response.rect, pointer_pos);
                    self.draw_contents(ui, response.rect);

                    ui.ctx().request_repaint();
                });
            });
            
        });
    }

    fn draw_contents(&mut self, ui: &mut egui::Ui, screenr: egui::Rect) {
        let from_r = self.world(); // Get world coordinates
        let to_r = screenr;
        let to_screen = eframe::egui::emath::RectTransform::from_to(from_r, to_r);
        //        let from_screen = to_screen.inverse();

        static mut ANGLE: f32 = 0.0;

        let a = unsafe { ANGLE };
        let s = 50.0;
        // Draw points.
        let radius = 2.0;

        let rpvec: Vec<egui::Rect> = self
            .points
            .clone()
            .iter()
            .map(|op| {
                // [1] Origin point
                // Rotate in y / x / z axes
                let mut oscrp = self.rotate_y(a, op);
                oscrp = self.rotate_x(a, &oscrp);
                oscrp = self.rotate_z(a, &oscrp);

                // Apply perspective
                let z = if self.perspective {
                    1.0 / (self.distance - oscrp[2])
                } else {
                    1.0 / self.distance
                };
                self.set_projection_value(z);

                // Project rotated point
                oscrp = self.project(&oscrp);

                // Scale point before transforming into screen coords.
                oscrp.scale_by(s);

                // Create rects in world coords. for op + ep
                let oscrp: egui::Pos2 = (oscrp[0], oscrp[1]).into();
                let size: egui::Vec2 = ([radius, radius]).into();
                let or: egui::Rect = egui::Rect::from_min_size(oscrp, size);

                // Transform world coords into screen coords
                // let ors = to_screen.transform_rect(or);
                // ors

                to_screen.transform_rect(or)
            })
            .collect();

        // ----------------------------------------------------------------

        // Rotated + projected points vector
        //let mut rpvec = vec![];

        // Vertices
        // for p in 0..self.points().len() {
        //     let mut op = self.points()[p].clone();

        //     // [1] Origin point
        //     // Rotate in y / x / z axes
        //     let mut oscrp = self.rotate_y(a, &op);
        //     oscrp = self.rotate_x(a, &oscrp);
        //     oscrp = self.rotate_z(a, &oscrp);

        //     // Apply perspective
        //     let d = 2.0;
        //     let z = 1.0 / (d - oscrp[2]);
        //     self.set_projection_value(z);

        //     // Project rotated point
        //     oscrp = self.project(&oscrp);

        //     // Scale point before transforming into screen coords.
        //     oscrp.scale_by(s);

        //     // Create rects in world coords. for op + ep
        //     let oscrp: egui::Pos2 = (oscrp[0], oscrp[1]).into();
        //     let size: egui::Vec2 = ([radius, radius]).into();
        //     let or: egui::Rect = egui::Rect::from_min_size(oscrp, size);

        //     // Transform world coords into screen coords
        //     let ors = to_screen.transform_rect(or);

        //     rpvec.push(ors);
        // }

        // -- [1] Draw vertices -------------------------------------------
        if self.dv {
            rpvec.iter().for_each(|r| {
                ui.painter()
                    .circle_filled(r.min, r.width() / self.distance, egui::Color32::WHITE);
            });
        }

        // -- [2] Draw connections ----------------------------------------
        let strk = egui::Stroke::new(0.0125 * s, Color32::LIGHT_GRAY);
        for i in 0..4 {
            let ls = [rpvec[i].min, rpvec[(i + 1) % 4].min];
            ui.painter().line_segment(ls, strk);

            let ls = [rpvec[i + 4].min, rpvec[((i + 1) % 4) + 4].min];
            ui.painter().line_segment(ls, strk);

            let ls = [rpvec[i].min, rpvec[i + 4].min];
            ui.painter().line_segment(ls, strk);
        }

        unsafe {
            ANGLE += self.astep;
        }
    }
}

// ------------------------------------------------------------------------
impl App for r3dapp::R3dApp {
    /// Called once before the first frame.
    // fn setup(&mut self,
    //          ctx: &eframe::egui::Context,
    //          _frame: &eframe::epi::Frame,
    //          _storage: Option<&dyn eframe::epi::Storage>,) {
    //println!("In setup: ...");
    //     ctx.set_visuals(egui::style::Visuals::dark());
    // }

    fn update(&mut self, ctx: &eframe::egui::Context, frame: &mut eframe::Frame) {
        self.create_central_panel(ctx, frame);
    }

    // fn name(&self) -> &str {
    //     "3D rendering + projection + rotation"
    // }
}
