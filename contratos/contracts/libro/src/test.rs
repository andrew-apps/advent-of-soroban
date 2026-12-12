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
