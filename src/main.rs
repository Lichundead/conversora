// En Windows, que el ejecutable publicado no abra una consola.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gui;
mod logica;
#[cfg(windows)]
mod tiempos;

use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result {
    #[cfg(windows)]
    tiempos::empezar();
    let icono = eframe::icon_data::from_png_bytes(include_bytes!("../iconos/icono.png"))
        .expect("el icono incluido es un PNG válido");
    let opciones = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(gui::MEDIDAS)
            .with_min_inner_size(gui::MEDIDAS)
            .with_icon(icono),
        ..Default::default()
    };
    #[cfg(windows)]
    let opciones = con_grafica_integrada(opciones);
    eframe::run_native(
        "Calculadora de Dinero COP",
        opciones,
        Box::new(|cc| {
            #[cfg(windows)]
            tiempos::graficas(cc);
            Ok(Box::new(gui::Calculadora::new(&cc.egui_ctx)))
        }),
    )
}

/// eframe pide por defecto la gráfica dedicada: en un portátil hay que
/// despertarla al abrir, y para una calculadora sobra.
#[cfg(windows)]
fn con_grafica_integrada(mut opciones: eframe::NativeOptions) -> eframe::NativeOptions {
    use eframe::{egui_wgpu::WgpuSetup, wgpu::PowerPreference};
    if let WgpuSetup::CreateNew(ajustes) = &mut opciones.wgpu_options.wgpu_setup {
        ajustes.power_preference = PowerPreference::LowPower;
    }
    opciones
}
