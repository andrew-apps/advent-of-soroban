// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Entrego el contrato tal como quedó en la puerta 8: commit d36ccca "dia 08: anatomia de un contrato"
// Carpeta: contratos/contracts/libro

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
// Wasm File: target/wasm32v1-none/release/libro.wasm (692 bytes)
//     Wasm Hash: 29ac19f4a781cf27063718e42c21c39989214514e9142f56fd7130afb32eaa02
//     Exported Functions: 1 found
// ✅ Build Complete

// $ cd contratos && cargo test
// Compiling libro v0.0.0 (contratos/contracts/libro)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 1m 11s
//      Running unittests src/lib.rs 
//
// running 1 test
// test test::saluda_en_espanol ... ok
//
// test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
