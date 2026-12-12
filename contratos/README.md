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
- Tamaño de `libro.wasm` con `stellar contract build`: **4019 bytes**.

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

## Almacenamiento y TTL (día 10 · Legendaria)

- `Total` vive en `instance()` (un contador ligado al contrato) y cada `Firma(id)` en `persistent()` (datos que deben durar).
- Cada vez que se firma, extiendo el TTL de la instancia y de la firma nueva con `extend_ttl(TTL_UMBRAL, TTL_EXTENDER_A)`:
  - **Umbral: 7 días** (`7 × 17 280 = 120 960` ledgers). Si al TTL le queda menos de eso, se extiende; si le queda más, no se hace nada y no se paga.
  - **Extender a: 30 días** (`30 × 17 280 = 518 400` ledgers).
  - Elegí 7/30 porque un libro de visitas recibe firmas seguido: cada firma nueva renueva la instancia, y una semana de margen evita pagar extensiones en cada llamada.
- **Costo en renta**: la renta se paga en el momento de extender, en proporción al tamaño de la entrada (bytes) × los ledgers que se agregan, con una tarifa que fija la red y que cambia con la configuración de Stellar. Una firma pesa pocos cientos de bytes, así que extenderla 30 días cuesta una fracción pequeña de XLM; el número exacto lo devuelve la simulación de la transacción (`stellar contract invoke ... --sim-only` o el `minResourceFee` del RPC). No lo medí en testnet.
- **Firma archivada**: si nadie extiende su TTL, la entrada `persistent` se archiva. No se pierde: queda fuera del estado activo y `leer` no puede leerla hasta que alguien envíe una operación `RestoreFootprint` (pagando la renta de restauración). Las entradas `temporary` sí se borran para siempre; por eso las firmas no van ahí.

## Costo medido (día 11 · Legendaria)

Medido con `env.cost_estimate().budget()` en el test `costo_de_firmar_y_ultimas` (entorno simulado, soroban-sdk 29):

| Llamada | CPU (instrucciones) | Memoria (bytes) |
| --- | --- | --- |
| `firmar` (firma n.º 1) | 60 361 | 28 594 |
| `firmar` (firma n.º 50) | 123 894 | 45 997 |
| `ultimas(5)` con 50 firmas | 173 479 | 81 361 |
| `ultimas(50)` con 50 firmas | 1 954 048 | 739 891 |

- **¿Crece el costo de `firmar`?** Poco, y no en proporción a las firmas: el contrato siempre lee `Total` y escribe una sola clave nueva. En el entorno de pruebas subió de ~60 k a ~124 k instrucciones entre la firma 1 y la 50, probablemente porque el host simulado arrastra el estado de las llamadas anteriores en el mismo `Env`; en la red cada transacción solo carga las claves que declara. Lo importante es que no se multiplica por 50.
- **¿Y el de `ultimas`?** Sí: es lineal en `n`, porque lee una entrada de almacenamiento por cada firma que devuelve (~39 k instrucciones por firma). Por eso conviene limitar `n` (por ejemplo a 20) cuando el contrato vaya a la red.

## Esquema de eventos (día 12 · Legendaria)

`firmar` publica un evento `FirmaNueva` al final, solo si todo salió bien:

| Parte | Contenido |
| --- | --- |
| Tema 1 | `firma_nueva` (nombre del struct en snake_case) |
| Tema 2 | `autor: Address` |
| Datos | `{ id: u32, largo: u32 }` |

- **"Todas las firmas de Ana"**: como el autor es un tema, una dApp pide al RPC `getEvents` con un filtro por el id del contrato y los temas `["firma_nueva", <Address de Ana>]`. El RPC filtra en el servidor y no hace falta bajar todos los eventos. Para "todas las firmas" basta `["firma_nueva", "*"]`.
- El `id` en los datos permite llamar luego a `leer(id)` y obtener el mensaje completo desde el almacenamiento.
- **¿Mensaje completo en el evento?** No lo incluyo. Los eventos se cobran por tamaño, así que un mensaje de hasta 140 bytes encarecería cada firma, y el mensaje ya está guardado en `persistent()`. Incluirlo solo valdría la pena si la dApp quisiera mostrar un feed sin hacer una lectura extra por firma; el costo sería pagar esos bytes dos veces (almacenamiento + evento). Además, el RPC guarda los eventos unos 7 días, así que no sirven como registro permanente.
