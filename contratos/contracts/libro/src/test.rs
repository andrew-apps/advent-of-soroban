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

// ---------- Día 9 ----------

#[test]
fn funciones_publicas() {
    let (env, _, client) = setup();
    assert_eq!(client.version(), symbol_short!("v1"));
    assert_eq!(client.contar_letras(&texto(&env, "hola")), 4);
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

