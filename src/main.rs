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

// Taken from: https://youtu.be/p4Iz0XJY-Qk?si=p2bfB15RIyTz-N8h

// -- Modules: ------------------------------------------------------------
use eframe::egui;
mod model;
mod ui;

use crate::model::r3dapp;
// ------------------------------------------------------------------------

// When compiling natively:
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("Hello, world!");

    #[allow(unused_variables)]
    let world = egui::Rect::from_min_max([-100.0, -100.0].into(),
                                         [100.0, 100.0].into());
    let app: r3dapp::R3dApp = r3dapp::R3dApp::new(world);

    // 0.23
    // let native_options = eframe::NativeOptions {
    //     transparent: true,
    //     resizable: true,
    //     initial_window_size: Some([640.0, 480.0].into()),
    //     ..Default::default()
    // };

    // 0.24
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_transparent(true)
            .with_resizable(true),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Rot32 App",
        native_options,
        Box::new(|cc| {
            // This was done previously inApp::setup
            cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
            Ok(Box::new(app))
        }),
    );
}

// when compiling to web using trunk.
#[cfg(target_arch = "wasm32")]
fn main() {
    // Redirect `log` message to `console.log` and friends:
    //eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    //let mut ad = app::MAvgApp::new("assets/data.csv", "Spain", true);
    let world = egui::Rect::from_min_max([-100.0, -100.0].into(),
                                         [100.0, 100.0].into());
    let app: r3dapp::R3dApp = r3dapp::R3dApp::new(world);
    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        eframe::WebRunner::new()
            .start(
                "rot3d_app_id", // hardcode it
                web_options,
                Box::new(|cc| Ok(Box::new(app))),
            )
            .await
            .expect("failed to start eframe");
    });
}

// fn old_web_main() {
//     // Make sure panics are logged using `console.error`.
//     console_error_panic_hook::set_once();

//     // Redirect tracing to console.log and friends:
//     tracing_wasm::set_as_global_default();

//     #[allow(unused_variables)]
//     let world = egui::Rect::from_min_max([-100.0, -100.0].into(),
//                                          [100.0, 100.0].into());
//     let app: r3dapp::R3dApp = r3dapp::R3dApp::new(world);

//     let web_options = eframe::WebOptions::default();
//     eframe::start_web(
//         "rot3d_app_id", // hardcode it
//         web_options,
//         //Box::new(|cc| Box::new(eframe_template::TemplateApp::new(cc))),
//         Box::new(|cc| {
//             // This was done previously inApp::setup
//             cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
//             Box::new(app)
//         }),
//     )
//     .expect("failed to start eframe");
// }
