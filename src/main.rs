// En Windows, que el ejecutable publicado no abra una consola.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gui;
mod logica;

use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result {
    let icono =
        eframe::icon_data::from_png_bytes(include_bytes!("../calculadora_dinero/icono.png"))
            .expect("el icono incluido es un PNG válido");
    let opciones = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(gui::MEDIDAS)
            .with_min_inner_size(gui::MEDIDAS)
            .with_icon(icono),
        ..Default::default()
    };
    eframe::run_native(
        "Calculadora de Dinero COP",
        opciones,
        Box::new(|cc| Ok(Box::new(gui::Calculadora::new(&cc.egui_ctx)))),
    )
}
