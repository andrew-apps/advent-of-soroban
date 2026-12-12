// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Entrego el contrato tal como quedó en la puerta 10: commit 823e77e "dia 10: guardar estado"
// más la corrección de contar_letras (cuenta caracteres, no bytes) del commit 9d631c8.
// y el test total_despues_de_tres_firmas ampliado (lee cada id) del commit 9b53a9c.
// y el test saluda_nombres_con_acentos_y_vacio del commit 7300565.
// Carpeta: contratos/contracts/libro

// contratos/contracts/libro/src/lib.rs
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, vec, Address, Env, String,
    Symbol, Vec,
};

/// Largo máximo de un mensaje, en bytes.
pub const MAX_MENSAJE: u32 = 140;

/// 1 día ≈ 17 280 ledgers de 5 s.
pub const DIA_EN_LEDGERS: u32 = 17_280;
/// Si al TTL le quedan menos de 7 días...
pub const TTL_UMBRAL: u32 = 7 * DIA_EN_LEDGERS;
/// ...lo extendemos hasta 30 días.
pub const TTL_EXTENDER_A: u32 = 30 * DIA_EN_LEDGERS;

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firma {
    pub autor: Address,
    pub mensaje: String,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Total,
    Firma(u32),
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

    /// Guarda una firma y devuelve su id (0, 1, 2...).
    pub fn firmar(env: Env, autor: Address, mensaje: String) -> u32 {
        if !Self::es_mensaje_valido(mensaje.clone()) {
            panic!("mensaje invalido: debe tener de 1 a 140 bytes");
        }

        let id: u32 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);

        let clave = DataKey::Firma(id);
        env.storage().persistent().set(
            &clave,
            &Firma { autor, mensaje },
        );
        env.storage()
            .persistent()
            .extend_ttl(&clave, TTL_UMBRAL, TTL_EXTENDER_A);

        env.storage().instance().set(&DataKey::Total, &(id + 1));
        env.storage().instance().extend_ttl(TTL_UMBRAL, TTL_EXTENDER_A);
        id
    }

    pub fn leer(env: Env, id: u32) -> Option<Firma> {
        env.storage().persistent().get(&DataKey::Firma(id))
    }

    pub fn total(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Total).unwrap_or(0)
    }

    /// Las `n` firmas más recientes, de la más nueva a la más antigua.
    pub fn ultimas(env: Env, n: u32) -> Vec<Firma> {
        let total = Self::total(env.clone());
        let mut resultado = Vec::new(&env);
        let desde = total.saturating_sub(n);
        let mut id = total;
        while id > desde {
            id -= 1;
            if let Some(firma) = Self::leer(env.clone(), id) {
                resultado.push_back(firma);
            }
        }
        resultado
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
    let luis = Address::generate(&env);
    assert_eq!(client.total(), 0);
    let firmas = [(&ana, "uno"), (&luis, "dos"), (&ana, "tres")];
    // Cada firma recibe el siguiente id: 0, 1, 2.
    for (i, (autor, m)) in firmas.iter().enumerate() {
        assert_eq!(client.firmar(autor, &texto(&env, m)), i as u32);
    }
    assert_eq!(client.total(), 3);
    // Leo CADA id y compruebo que conserva su propio autor y mensaje.
    for (i, (autor, m)) in firmas.iter().enumerate() {
        assert_eq!(
            client.leer(&(i as u32)),
            Some(Firma { autor: (*autor).clone(), mensaje: texto(&env, m) })
        );
    }
    // El siguiente id todavía no existe.
    assert_eq!(client.leer(&3), None);
}

#[test]
fn leer_id_inexistente_devuelve_none() {
    let (env, _, client) = setup();
    assert_eq!(client.leer(&0), None);
    client.firmar(&Address::generate(&env), &texto(&env, "hola"));
    assert_eq!(client.leer(&1), None);
    assert_eq!(client.leer(&u32::MAX), None);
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
// Wasm File: target/wasm32v1-none/release/libro.wasm (3731 bytes)
//     Wasm Hash: 3bc2a261e60a59692aef381011d514fa82d631491a440a611b7abeb836aaea70
//     Exported Functions: 9 found
// ✅ Build Complete

// $ cd contratos && cargo test
// Compiling libro v0.0.0 (contratos/contracts/libro)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 1.07s
//      Running unittests src/lib.rs 
//
// running 9 tests
// test test::contar_letras_cuenta_caracteres_no_bytes ... ok
// test test::funciones_publicas ... ok
// test test::firmar_y_leer ... ok
// test test::leer_id_inexistente_devuelve_none ... ok
// test test::previsualiza_la_firma ... ok
// test test::saluda_nombres_con_acentos_y_vacio ... ok
// test test::saluda_en_espanol ... ok
// test test::limites_del_mensaje ... ok
// test test::total_despues_de_tres_firmas ... ok
//
// test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
