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

// ---------- Día 10 y 11 ----------

#[test]
fn firmar_y_leer() {
    let (env, _, client) = setup();
    let ana = Address::generate(&env);
    let id = client.firmar(&ana, &texto(&env, "hola"));
    assert_eq!(id, 0);
    assert_eq!(
        client.leer(&0),
        Some(Firma { autor: ana, mensaje: texto(&env, "hola") })
    );
}

#[test]
fn total_despues_de_tres_firmas() {
    let (env, _, client) = setup();
    let ana = Address::generate(&env);
    assert_eq!(client.total(), 0);
    for (i, m) in ["uno", "dos", "tres"].iter().enumerate() {
        assert_eq!(client.firmar(&ana, &texto(&env, m)), i as u32);
    }
    assert_eq!(client.total(), 3);
    assert_eq!(client.leer(&2).map(|f| f.mensaje), Some(texto(&env, "tres")));
}

#[test]
fn leer_id_inexistente_devuelve_none() {
    let (env, _, client) = setup();
    assert_eq!(client.leer(&0), None);
    client.firmar(&Address::generate(&env), &texto(&env, "hola"));
    assert_eq!(client.leer(&1), None);
    assert_eq!(client.leer(&u32::MAX), None);
}

