fn main() {
    // Tema oscuro fijo para que combine con Breeze oscuro.
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        // Los tests de clics buscan los botones por su nombre: necesitan la información de
        // depuración de Slint. Solo en desarrollo, para no engordar el binario de release.
        .with_debug_info(std::env::var("PROFILE").as_deref() == Ok("debug"));
    slint_build::compile_with_config("ui/vestigium.slint", config).expect("no se pudo compilar la interfaz de Slint");
}
