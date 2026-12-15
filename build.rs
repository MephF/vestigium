fn main() {
    // Tema oscuro fijo para que combine con Breeze oscuro.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-dark".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("no se pudo compilar la interfaz de Slint");
}
