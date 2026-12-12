// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Commit de la puerta: https://github.com/andrew-apps/advent-of-soroban/commit/59f72a9  "dia 01: hola rust"
// Carpeta: rust/dia-01
// $ git log --oneline -- rust/dia-01
// 59f72a9 dia 01: hola rust
//
// rust/dia-01/src/lib.rs
/// Ruta Aprendiz: saludo en español.
pub fn saludo(nombre: &str) -> String {
    format!("¡Hola, {nombre}!")
}

/// Ruta Builder: saludo en español ("es"), inglés ("en") o portugués ("pt").
/// Cualquier otro idioma cae en español.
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
    fn saluda_en_espanol() {
        assert_eq!(saludo_en("Ana", "es"), "¡Hola, Ana!");
    }

    #[test]
    fn saluda_en_ingles() {
        assert_eq!(saludo_en("Ana", "en"), "Hello, Ana!");
    }

    #[test]
    fn saluda_en_portugues() {
        assert_eq!(saludo_en("Ana", "pt"), "Olá, Ana!");
    }

    #[test]
    fn idioma_desconocido_usa_espanol() {
        assert_eq!(saludo_en("Ana", "fr"), "¡Hola, Ana!");
    }
}

// rust/dia-01/Cargo.toml
// [package]
// name = "dia-01"
// version = "0.1.0"
// edition = "2024"
//
// [dependencies]

// $ cd rust/dia-01 && cargo test
// Compiling dia-01 v0.1.0 (rust/dia-01)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s
//      Running unittests src/lib.rs 
//
// running 5 tests
// test tests::idioma_desconocido_usa_espanol ... ok
// test tests::saluda_en_portugues ... ok
// test tests::saluda_en_espanol ... ok
// test tests::saluda_en_ingles ... ok
// test tests::saluda_por_nombre ... ok
//
// test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
//
// $ git status
// On branch main
// nothing to commit, working tree clean
// $ git remote -v
// origin	https://github.com/andrew-apps/advent-of-soroban (push)
