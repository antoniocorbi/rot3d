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

// -- Modules: ------------------------------------------------------------
use eframe::{
    NativeOptions,
    egui,
    run_native
};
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
    let app : r3dapp::R3dApp = r3dapp::R3dApp::new(world);

    let native_options = NativeOptions{
        transparent: true,
        resizable: true,
        initial_window_size: Some([640.0, 480.0].into()),
        .. Default::default()
    };
    run_native("Rot32 App", native_options,
               Box::new(
                   |cc| {
                       // This was done previously inApp::setup
                       cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
                       Box::new(app)
                   }));
}
