// Puerta 8 · Ruta Aprendiz: workspace contratos/ con el contrato libro, saludo en español y su test ajustado.

// contratos/contracts/libro/src/lib.rs
#![no_std]
use soroban_sdk::{contract, contractimpl, vec, Env, String, Vec};

#[contract]
pub struct Libro;

#[contractimpl]
impl Libro {
    pub fn hola(env: Env, nombre: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Hola"), nombre]
    }
}

mod test;

// contratos/contracts/libro/src/test.rs
#![cfg(test)]

use super::*;
use soroban_sdk::{vec, Env, String};

#[test]
fn saluda_en_espanol() {
    let env = Env::default();
    let contract_id = env.register(Libro, ());
    let client = LibroClient::new(&env, &contract_id);

    let words = client.hola(&String::from_str(&env, "Ana"));
    assert_eq!(
        words,
        vec![
            &env,
            String::from_str(&env, "Hola"),
            String::from_str(&env, "Ana"),
        ]
    );
}

#[test]
fn saluda_nombres_con_acentos_y_vacio() {
    let env = Env::default();
    let contract_id = env.register(Libro, ());
    let client = LibroClient::new(&env, &contract_id);
    let s = |t: &str| String::from_str(&env, t);

    // Los acentos y la ñ llegan intactos: el contrato no toca el nombre.
    assert_eq!(client.hola(&s("Begoña")), vec![&env, s("Hola"), s("Begoña")]);
    assert_eq!(client.hola(&s("José")), vec![&env, s("Hola"), s("José")]);

    // Con un nombre vacío igual responde, en dos partes.
    let vacio = client.hola(&s(""));
    assert_eq!(vacio.len(), 2);
    assert_eq!(vacio.get(0), Some(s("Hola")));
}

/* Salida real en mi máquina:

$ stellar contract build
    Wasm File: target/wasm32v1-none/release/libro.wasm (692 bytes)
    Exported Functions: 1 found
✅ Build Complete
$ ls -l target/wasm32v1-none/release/libro.wasm
-rw-r--r-- 692 bytes  target/wasm32v1-none/release/libro.wasm

$ cargo test
running 2 tests
test test::saluda_nombres_con_acentos_y_vacio ... ok
test test::saluda_en_espanol ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
*/
