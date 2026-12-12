// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Commit de la puerta: https://github.com/andrew-apps/advent-of-soroban/commit/01e72c1  "dia 09: tu primera funcion publica"
// Carpeta: contratos/contracts/libro
// $ git log --oneline -- contratos/contracts/libro
// 9d631c8 dia 04 y 09: más casos de prueba y contar_letras cuenta caracteres
// e923aa5 dia 12: eventos del contrato
// 6a21899 dia 11: tests que pasan en verde
// 823e77e dia 10: guardar estado
// 01e72c1 dia 09: tu primera funcion publica
// d36ccca dia 08: anatomia de un contrato
//
// contratos/contracts/libro/src/lib.rs (estado final del contrato, incluye esta puerta)
#![no_std]
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, symbol_short, vec, Address, Env, String,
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

/// Evento: alguien firmó el libro.
/// Temas: ["firma_nueva", autor]  ·  Datos: { id, largo }
#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirmaNueva {
    #[topic]
    pub autor: Address,
    pub id: u32,
    pub largo: u32,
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
        let largo = mensaje.len();

        let id: u32 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);

        let clave = DataKey::Firma(id);
        env.storage().persistent().set(
            &clave,
            &Firma { autor: autor.clone(), mensaje },
        );
        env.storage()
            .persistent()
            .extend_ttl(&clave, TTL_UMBRAL, TTL_EXTENDER_A);

        env.storage().instance().set(&DataKey::Total, &(id + 1));
        env.storage().instance().extend_ttl(TTL_UMBRAL, TTL_EXTENDER_A);

        // El evento va al final, cuando todo lo anterior salió bien.
        FirmaNueva { autor, id, largo }.publish(&env);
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
    testutils::{Address as _, Events},
    vec, Address, Env, Event, String,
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

#[test]
fn dos_autores_quedan_guardados() {
    let (env, _, client) = setup();
    let ana = Address::generate(&env);
    let luis = Address::generate(&env);
    client.firmar(&ana, &texto(&env, "soy Ana"));
    client.firmar(&luis, &texto(&env, "soy Luis"));
    assert_eq!(client.leer(&0), Some(Firma { autor: ana, mensaje: texto(&env, "soy Ana") }));
    assert_eq!(client.leer(&1), Some(Firma { autor: luis, mensaje: texto(&env, "soy Luis") }));
}

#[test]
fn ultimas_devuelve_las_mas_recientes() {
    let (env, _, client) = setup();
    let ana = Address::generate(&env);
    for m in ["a", "b", "c", "d"] {
        client.firmar(&ana, &texto(&env, m));
    }
    let ultimas = client.ultimas(&2);
    assert_eq!(ultimas.len(), 2);
    assert_eq!(ultimas.get(0).map(|f| f.mensaje), Some(texto(&env, "d")));
    assert_eq!(ultimas.get(1).map(|f| f.mensaje), Some(texto(&env, "c")));
    assert_eq!(client.ultimas(&10).len(), 4);
    assert_eq!(client.ultimas(&0).len(), 0);
}

#[test]
#[should_panic(expected = "mensaje invalido")]
fn mensaje_vacio_hace_panic() {
    let (env, _, client) = setup();
    client.firmar(&Address::generate(&env), &texto(&env, ""));
}

#[test]
#[should_panic(expected = "mensaje invalido")]
fn mensaje_largo_hace_panic() {
    let (env, _, client) = setup();
    client.firmar(&Address::generate(&env), &String::from_str(&env, &"a".repeat(141)));
}

#[test]
fn try_firmar_devuelve_error_sin_panic() {
    let (env, _, client) = setup();
    assert!(client.try_firmar(&Address::generate(&env), &texto(&env, "")).is_err());
    assert_eq!(client.total(), 0);
}

// ---------- Día 12 ----------

#[test]
fn emite_evento() {
    let (env, _, client) = setup();
    client.firmar(&Address::generate(&env), &texto(&env, "hola"));
    assert_eq!(env.events().all().events().len(), 1);
}

#[test]
fn evento_con_contenido_completo() {
    let (env, contrato, client) = setup();
    let ana = Address::generate(&env);
    client.firmar(&ana, &texto(&env, "hola"));
    assert_eq!(
        env.events().all(),
        std::vec![FirmaNueva { autor: ana, id: 0, largo: 4 }.to_xdr(&env, &contrato)]
    );
}

#[test]
fn cada_firma_emite_exactamente_un_evento() {
    let (env, contrato, client) = setup();
    let ana = Address::generate(&env);
    let luis = Address::generate(&env);
    client.firmar(&ana, &texto(&env, "uno"));
    assert_eq!(env.events().all().filter_by_contract(&contrato).events().len(), 1);
    client.firmar(&luis, &texto(&env, "dos!"));
    assert_eq!(
        env.events().all(),
        std::vec![FirmaNueva { autor: luis, id: 1, largo: 4 }.to_xdr(&env, &contrato)]
    );
}

// ---------- Legendaria día 11: costo ----------

#[test]
fn costo_de_firmar_y_ultimas() {
    let (env, _, client) = setup();
    let ana = Address::generate(&env);
    let mensaje = texto(&env, "una firma de prueba");

    let mut costos_firmar = std::vec::Vec::new();
    for i in 0..50u32 {
        env.cost_estimate().budget().reset_default();
        client.firmar(&ana, &mensaje);
        if i == 0 || i == 49 {
            let b = env.cost_estimate().budget();
            costos_firmar.push((i + 1, b.cpu_instruction_cost(), b.memory_bytes_cost()));
        }
    }
    env.cost_estimate().budget().reset_default();
    client.ultimas(&5);
    let b = env.cost_estimate().budget();
    let ultimas_5 = (b.cpu_instruction_cost(), b.memory_bytes_cost());
    env.cost_estimate().budget().reset_default();
    client.ultimas(&50);
    let b = env.cost_estimate().budget();
    let ultimas_50 = (b.cpu_instruction_cost(), b.memory_bytes_cost());

    std::println!("firmar (n, cpu, mem): {:?}", costos_firmar);
    std::println!("ultimas(5)  (cpu, mem): {:?}", ultimas_5);
    std::println!("ultimas(50) (cpu, mem): {:?}", ultimas_50);
    // firmar toca siempre las mismas claves: su costo no se multiplica por 50
    // aunque haya 50 veces más firmas guardadas.
    let (_, cpu_1, _) = costos_firmar[0];
    let (_, cpu_50, _) = costos_firmar[1];
    assert!(cpu_50 < cpu_1 * 5);
    // El de ultimas crece con n.
    assert!(ultimas_50.0 > ultimas_5.0 * 3);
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

// $ stellar contract info interface --wasm target/wasm32v1-none/release/libro.wasm
// #[soroban_sdk::contractargs(name = "Args")]
// #[soroban_sdk::contractclient(name = "Client")]
// pub trait Contract {
//     fn hola(
//         env: soroban_sdk::Env,
//         nombre: soroban_sdk::String,
//     ) -> soroban_sdk::Vec<soroban_sdk::String>;
//     fn leer(env: soroban_sdk::Env, id: u32) -> Option<Firma>;
//     fn total(env: soroban_sdk::Env) -> u32;
//     fn firmar(
//         env: soroban_sdk::Env,
//         autor: soroban_sdk::Address,
//         mensaje: soroban_sdk::String,
//     ) -> u32;
//     fn ultimas(env: soroban_sdk::Env, n: u32) -> soroban_sdk::Vec<Firma>;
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
// #[soroban_sdk::contractevent(topics = ["firma_nueva"], data_format = "map")]
// #[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
// pub struct FirmaNueva {
//     #[topic]
//     pub autor: soroban_sdk::Address,
//     pub id: u32,
//     pub largo: u32,
// }

// $ cd contratos && cargo test
// Compiling libro v0.0.0 (contratos/contracts/libro)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.95s
//      Running unittests src/lib.rs 
//
// running 17 tests
// test test::contar_letras_cuenta_caracteres_no_bytes ... ok
// test test::cada_firma_emite_exactamente_un_evento ... ok
// test test::dos_autores_quedan_guardados ... ok
// test test::emite_evento ... ok
// test test::evento_con_contenido_completo ... ok
// test test::funciones_publicas ... ok
// test test::leer_id_inexistente_devuelve_none ... ok
// test test::firmar_y_leer ... ok
// test test::mensaje_vacio_hace_panic - should panic ... ok
// test test::mensaje_largo_hace_panic - should panic ... ok
// test test::limites_del_mensaje ... ok
// test test::saluda_en_espanol ... ok
// test test::previsualiza_la_firma ... ok
// test test::try_firmar_devuelve_error_sin_panic ... ok
// test test::total_despues_de_tres_firmas ... ok
// test test::ultimas_devuelve_las_mas_recientes ... ok
// test test::costo_de_firmar_y_ultimas ... ok
//
// test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
//
// $ git status
// On branch main
// nothing to commit, working tree clean
// $ git remote -v
// origin	https://github.com/andrew-apps/advent-of-soroban (push)
