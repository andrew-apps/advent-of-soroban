/// Ruta Aprendiz: saludo en español.
pub fn saludo(nombre: &str) -> String {
    format!("¡Hola, {nombre}!")
}

/// Ruta Builder: saludo en español ("es"), inglés ("en") o portugués ("pt").
pub fn saludo_en(nombre: &str, idioma: &str) -> String {
    match idioma {
        "en" => format!("Hello, {nombre}!"),
        "pt" => format!("Olá, {nombre}!"),
        _ => saludo(nombre),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saluda_por_nombre() {
        assert_eq!(saludo("Ana"), "¡Hola, Ana!");
    }

    #[test]
    fn saluda_en_ingles() {
        assert_eq!(saludo_en("Ana", "en"), "Hello, Ana!");
    }
}
