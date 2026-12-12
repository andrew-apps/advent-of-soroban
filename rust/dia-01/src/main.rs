//! Ruta Legendaria: `cargo run -- Ana` imprime "¡Hola, Ana!".
use dia_01::saludo;

fn main() {
    match std::env::args().nth(1) {
        Some(nombre) => println!("{}", saludo(&nombre)),
        None => {
            eprintln!("Uso: cargo run -- <nombre>");
            std::process::exit(1);
        }
    }
}
