// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Commit de la puerta: https://github.com/andrew-apps/advent-of-soroban/commit/01e72c1  "dia 09: tu primera funcion publica"
// Carpeta: contratos/contracts/libro
// $ git log --oneline -- contratos/contracts/libro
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

    pub fn contar_letras(texto: String) -> u32 {
        texto.len()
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
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.97s
//      Running unittests src/lib.rs 
//
// running 16 tests
// test test::emite_evento ... ok
// test test::cada_firma_emite_exactamente_un_evento ... ok
// test test::dos_autores_quedan_guardados ... ok
// test test::funciones_publicas ... ok
// test test::firmar_y_leer ... ok
// test test::evento_con_contenido_completo ... ok
// test test::leer_id_inexistente_devuelve_none ... ok
// test test::limites_del_mensaje ... ok
// test test::mensaje_largo_hace_panic - should panic ... ok
// test test::previsualiza_la_firma ... ok
// test test::mensaje_vacio_hace_panic - should panic ... ok
// test test::saluda_en_espanol ... ok
// test test::try_firmar_devuelve_error_sin_panic ... ok
// test test::total_despues_de_tres_firmas ... ok
// test test::ultimas_devuelve_las_mas_recientes ... ok
// test test::costo_de_firmar_y_ultimas ... ok
//
// test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
//
// $ git status
// On branch main
// nothing to commit, working tree clean
// $ git remote -v
// origin	https://github.com/andrew-apps/advent-of-soroban (push)
