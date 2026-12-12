// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Entrego el contrato tal como quedó en la puerta 9: commit 01e72c1 "dia 09: tu primera funcion publica"
// más la corrección de contar_letras (cuenta caracteres, no bytes) del commit 9d631c8.
// y el test saluda_nombres_con_acentos_y_vacio del commit 7300565.
// Carpeta: contratos/contracts/libro

// contratos/contracts/libro/src/lib.rs
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, vec, Address, Env, String, Symbol, Vec,
};

/// Largo máximo de un mensaje, en bytes.
pub const MAX_MENSAJE: u32 = 140;


#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firma {
    pub autor: Address,
    pub mensaje: String,
}

#[contract]
pub struct Libro;

#[contractimpl]
impl Libro {
    pub fn hola(env: Env, nombre: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Hola"), nombre]
    }

    pub fn version() -> Symbol {
        symbol_short!("v1")
    }

    /// Cuenta caracteres, no bytes: en UTF-8 la "ñ" o la "á" ocupan 2 bytes.
    /// Un carácter empieza en todo byte que NO sea de continuación (10xxxxxx).
    pub fn contar_letras(texto: String) -> u32 {
        let mut letras = 0;
        for byte in texto.to_bytes().iter() {
            if byte & 0b1100_0000 != 0b1000_0000 {
                letras += 1;
            }
        }
        letras
    }

    /// Un mensaje válido tiene de 1 a 140 bytes.
    pub fn es_mensaje_valido(texto: String) -> bool {
        let largo = texto.len();
        largo >= 1 && largo <= MAX_MENSAJE
    }

    pub fn previsualizar(autor: Address, mensaje: String) -> Firma {
        Firma { autor, mensaje }
    }
}

mod test;

// contratos/contracts/libro/src/test.rs
#![cfg(test)]
extern crate std;

use super::*;
use soroban_sdk::{
    symbol_short,
    testutils::Address as _,
    vec, Address, Env, String,
};

fn setup() -> (Env, Address, LibroClient<'static>) {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    (env, id, client)
}

fn texto(env: &Env, s: &str) -> String {
    String::from_str(env, s)
}

// ---------- Día 8 ----------

#[test]
fn saluda_en_espanol() {
    let (env, _, client) = setup();
    let palabras = client.hola(&texto(&env, "Ana"));
    assert_eq!(palabras, vec![&env, texto(&env, "Hola"), texto(&env, "Ana")]);
}

#[test]
fn saluda_nombres_con_acentos_y_vacio() {
    let (env, _, client) = setup();
    // Los acentos y la ñ llegan intactos: el contrato no toca el nombre.
    assert_eq!(
        client.hola(&texto(&env, "Begoña")),
        vec![&env, texto(&env, "Hola"), texto(&env, "Begoña")]
    );
    assert_eq!(
        client.hola(&texto(&env, "José")),
        vec![&env, texto(&env, "Hola"), texto(&env, "José")]
    );
    // Con un nombre vacío igual responde, en dos partes.
    let vacio = client.hola(&texto(&env, ""));
    assert_eq!(vacio.len(), 2);
    assert_eq!(vacio.get(0), Some(texto(&env, "Hola")));
}

// ---------- Día 9 ----------

#[test]
fn funciones_publicas() {
    let (env, _, client) = setup();
    assert_eq!(client.version(), symbol_short!("v1"));
    assert_eq!(client.contar_letras(&texto(&env, "hola")), 4);
}

#[test]
fn contar_letras_cuenta_caracteres_no_bytes() {
    let (env, _, client) = setup();
    // "ñandú" tiene 5 letras pero 7 bytes (ñ y ú ocupan 2 bytes cada una).
    assert_eq!(texto(&env, "ñandú").len(), 7);
    assert_eq!(client.contar_letras(&texto(&env, "ñandú")), 5);
    assert_eq!(client.contar_letras(&texto(&env, "")), 0);
    assert_eq!(client.contar_letras(&texto(&env, "Perú 🇵🇪")), 7);
}

#[test]
fn limites_del_mensaje() {
    let (env, _, client) = setup();
    let de = |n: usize| String::from_str(&env, &"a".repeat(n));
    assert!(!client.es_mensaje_valido(&de(0)));
    assert!(client.es_mensaje_valido(&de(1)));
    assert!(client.es_mensaje_valido(&de(140)));
    assert!(!client.es_mensaje_valido(&de(141)));
}

#[test]
fn previsualiza_la_firma() {
    let (env, _, client) = setup();
    let autor = Address::generate(&env);
    let mensaje = texto(&env, "Saludos desde Lima");
    assert_eq!(
        client.previsualizar(&autor, &mensaje),
        Firma { autor: autor.clone(), mensaje: mensaje.clone() }
    );
}


// contratos/contracts/libro/Cargo.toml
// [package]
// name = "libro"
// version = "0.0.0"
// edition = "2021"
// publish = false
//
// [lib]
// crate-type = ["lib", "cdylib"]
// doctest = false
//
// [dependencies]
// soroban-sdk = { workspace = true }
//
// [dev-dependencies]
// soroban-sdk = { workspace = true, features = ["testutils"] }

// $ cd contratos && stellar contract build
// Wasm File: target/wasm32v1-none/release/libro.wasm (1695 bytes)
//     Wasm Hash: 57d41b3577f260568a3b37217fe7ddff7fbcabcb035e2cfcce2a9936eeac4970
//     Exported Functions: 5 found
// ✅ Build Complete

// $ stellar contract info interface --wasm target/wasm32v1-none/release/libro.wasm
// #[soroban_sdk::contractargs(name = "Args")]
// #[soroban_sdk::contractclient(name = "Client")]
// pub trait Contract {
//     fn hola(
//         env: soroban_sdk::Env,
//         nombre: soroban_sdk::String,
//     ) -> soroban_sdk::Vec<soroban_sdk::String>;
//     fn version(env: soroban_sdk::Env) -> soroban_sdk::Symbol;
//     fn contar_letras(env: soroban_sdk::Env, texto: soroban_sdk::String) -> u32;
//     fn previsualizar(
//         env: soroban_sdk::Env,
//         autor: soroban_sdk::Address,
//         mensaje: soroban_sdk::String,
//     ) -> Firma;
//     fn es_mensaje_valido(env: soroban_sdk::Env, texto: soroban_sdk::String) -> bool;
// }
// #[soroban_sdk::contracttype]
// #[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
// pub struct Firma {
//     pub autor: soroban_sdk::Address,
//     pub mensaje: soroban_sdk::String,
// }

// $ cd contratos && cargo test
// Compiling libro v0.0.0 (contratos/contracts/libro)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.88s
//      Running unittests src/lib.rs 
//
// running 6 tests
// test test::funciones_publicas ... ok
// test test::previsualiza_la_firma ... ok
// test test::contar_letras_cuenta_caracteres_no_bytes ... ok
// test test::limites_del_mensaje ... ok
// test test::saluda_nombres_con_acentos_y_vacio ... ok
// test test::saluda_en_espanol ... ok
//
// test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
