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
