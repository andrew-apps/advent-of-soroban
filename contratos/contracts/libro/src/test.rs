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
