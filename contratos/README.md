# Contratos · Libro de visitas

Workspace creado con `stellar contract init contratos --name libro` (Stellar CLI 30, soroban-sdk 29).
El contrato `libro` vive en `contracts/libro`: cualquiera firma el libro con un mensaje.

```bash
stellar contract build   # genera target/wasm32v1-none/release/libro.wasm
cargo test               # tests en entorno simulado
```

## Interfaz del contrato (día 8 · Builder)

`stellar contract info interface --wasm target/wasm32v1-none/release/libro.wasm`:

```rust
#[soroban_sdk::contractargs(name = "Args")]
#[soroban_sdk::contractclient(name = "Client")]
pub trait Contract {
    fn hola(
        env: soroban_sdk::Env,
        nombre: soroban_sdk::String,
    ) -> soroban_sdk::Vec<soroban_sdk::String>;
    fn leer(env: soroban_sdk::Env, id: u32) -> Option<Firma>;
    fn total(env: soroban_sdk::Env) -> u32;
    fn firmar(
        env: soroban_sdk::Env,
        autor: soroban_sdk::Address,
        mensaje: soroban_sdk::String,
    ) -> u32;
    fn ultimas(env: soroban_sdk::Env, n: u32) -> soroban_sdk::Vec<Firma>;
    fn version(env: soroban_sdk::Env) -> soroban_sdk::Symbol;
    fn contar_letras(env: soroban_sdk::Env, texto: soroban_sdk::String) -> u32;
    fn previsualizar(
        env: soroban_sdk::Env,
        autor: soroban_sdk::Address,
        mensaje: soroban_sdk::String,
    ) -> Firma;
    fn es_mensaje_valido(env: soroban_sdk::Env, texto: soroban_sdk::String) -> bool;
}
#[soroban_sdk::contracttype]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Firma {
    pub autor: soroban_sdk::Address,
    pub mensaje: soroban_sdk::String,
}
#[soroban_sdk::contractevent(topics = ["firma_nueva"], data_format = "map")]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct FirmaNueva {
    #[topic]
    pub autor: soroban_sdk::Address,
    pub id: u32,
    pub largo: u32,
}
```

- Cada `pub fn` dentro de `#[contractimpl]` aparece como una función del trait, con sus argumentos y su retorno en tipos de `soroban_sdk` (`String`, `Vec`, `Address`, `Symbol`...).
- El `env: Env` aparece en la firma, pero no es un argumento que mande quien llama: lo pone el host.
- Tamaño de `libro.wasm` con `stellar contract build`: **4305 bytes**.

## Por qué un contrato es `no_std` (día 8 · Legendaria)

- `#![no_std]` quita la librería estándar de Rust: no hay sistema de archivos, red, hilos ni reloj del sistema operativo dentro de la blockchain, y la `std` agregaría muchos KB al `.wasm`. Cada byte del contrato se paga al subirlo y al ejecutarlo. Todo lo que el contrato necesita (memoria, almacenamiento, eventos, tiempo del ledger) lo entrega el `Env` del host, y `soroban_sdk` da sus propios `String`, `Vec`, `Map` y `Address` que viven en el host, no en el wasm.
- **`crate-type = ["lib", "cdylib"]`** en `contracts/libro/Cargo.toml`: `cdylib` produce la librería dinámica que se convierte en `libro.wasm`; `lib` permite que el mismo crate se use como dependencia normal de Rust (tests y otros contratos).
- **`[profile.release]`** del workspace:
  - `opt-level = "z"`: optimiza por tamaño, no por velocidad.
  - `overflow-checks = true`: ver abajo.
  - `debug = 0` y `strip = "symbols"`: sin información de depuración ni símbolos.
  - `debug-assertions = false`: quita los `debug_assert!`.
  - `panic = "abort"`: un panic aborta sin código de "unwinding"; en Soroban un panic revierte la transacción.
  - `codegen-units = 1` y `lto = true`: optimización de todo el programa a la vez, más lenta de compilar pero con un `.wasm` más chico.
- **`overflow-checks = true` importa con dinero**: en release Rust normalmente deja que un entero "dé la vuelta" (`u64::MAX + 1 == 0`). En un contrato eso convertiría un saldo enorme en cero, o un retiro en un depósito gigante. Con la opción activa, un desborde hace panic y la transacción entera se revierte, así el estado nunca queda con un número falso.
