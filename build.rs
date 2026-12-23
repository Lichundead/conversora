// Icono y datos de versión del .exe; la versión sale de Cargo.toml.
fn main() {
    println!("cargo::rerun-if-changed=iconos/icono.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("iconos/icono.ico")
            .set("ProductName", "Calculadora de Dinero COP")
            .set("FileDescription", "Calculadora de Dinero COP")
            .compile()
            .expect("no se pudo incluir el icono en el .exe");
    }
}
