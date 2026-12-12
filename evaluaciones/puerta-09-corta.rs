// Puerta 9 · Ruta Aprendiz: version() y contar_letras() en el Libro, probadas con el cliente.

// contratos/contracts/libro/src/lib.rs  (dentro de #[contractimpl] impl Libro)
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

// contratos/contracts/libro/src/test.rs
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

/* Salida real en mi máquina:

$ stellar contract build   ->  ✅ Build Complete  (target/wasm32v1-none/release/libro.wasm)

$ stellar contract info interface --wasm target/wasm32v1-none/release/libro.wasm | grep fn
    fn hola(
    fn version(env: soroban_sdk::Env) -> soroban_sdk::Symbol;
    fn contar_letras(env: soroban_sdk::Env, texto: soroban_sdk::String) -> u32;
    fn previsualizar(
    fn es_mensaje_valido(env: soroban_sdk::Env, texto: soroban_sdk::String) -> bool;

$ cargo test
running 6 tests
test test::contar_letras_cuenta_caracteres_no_bytes ... ok
test test::previsualiza_la_firma ... ok
test test::limites_del_mensaje ... ok
test test::funciones_publicas ... ok
test test::saluda_nombres_con_acentos_y_vacio ... ok
test test::saluda_en_espanol ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
*/
