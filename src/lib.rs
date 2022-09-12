mod model;
mod ui;

//#[cfg(target_arch = "wasm32")]
use crate::model::r3dapp;

// ----------------------------------------------------------------------------
// When compiling for web:

#[cfg(target_arch = "wasm32")]
use eframe::wasm_bindgen::{self, prelude::*};

// This is the entry-point for all the web-assembly.
// This is called once from the HTML.
// It loads the app, installs some callbacks, then returns.
// You can add more callbacks like this if you want to call in to your code.
// #[cfg(target_arch = "wasm32")]
// #[wasm_bindgen]
// pub fn start(canvas_id: &str) -> Result<(), eframe::wasm_bindgen::JsValue> {
//     // Make sure panics are logged using `console.error`.
//     console_error_panic_hook::set_once();

//     // Redirect tracing to console.log and friends:
//     tracing_wasm::set_as_global_default();

//     //let app = TemplateApp::default();

//     let world = eframe::egui::Rect::from_min_max([-100.0, -100.0].into(),
//                                                  [100.0, 100.0].into());
//     let app: r3dapp::R3dApp = r3dapp::R3dApp::new(world);

//     // v0.19
//     let web_options = eframe::WebOptions::default();

//     eframe::start_web(canvas_id, web_options, Box::new(|cc| Box::new(app)))
// }
