# Semana 1 · Rust sin dolor

Lo que aprendí:

- **Cargo y tests** (día 1): `cargo new --lib`, `#[test]` y `cargo test` como forma de comprobar cada reto.
- **Mutabilidad y enteros** (día 2): todo es inmutable por defecto; los montos se manejan en `i128` y stroops, nunca en flotantes. `checked_add` falla con `None`; `saturating_add` se queda en el máximo.
- **Ownership** (día 3): pasar un `Vec` por valor lo mueve; `&` presta para leer, `&mut` presta para escribir (uno a la vez). Los lifetimes atan un resultado a la vida de sus entradas.
- **Structs y enums** (día 4): `impl` con `&self` / `&mut self`, y `match` exhaustivo sin `_`.
- **Result y Option** (día 5): errores tipados y el operador `?` en vez de `unwrap()`.
- **Traits y genéricos** (día 7): comportamiento compartido con traits y funciones genéricas.

## `impl Trait` / genéricos vs `dyn Trait`

- **Genéricos (`fn f<T: Activo>(x: &T)`) o `impl Activo`**: el compilador genera una copia de la función por cada tipo concreto (monomorfización). La llamada se resuelve en compilación, sin costo en ejecución, pero todos los elementos de una colección deben ser del mismo tipo.
- **`dyn Activo`** (`Box<dyn Activo>`, `&dyn Activo`): un "objeto trait" con un puntero a una tabla de métodos (vtable). La llamada se resuelve en ejecución (un salto indirecto) y permite mezclar tipos distintos en la misma colección, como el portafolio `Vec<(Box<dyn Activo>, i128)>` de `dia-07`.
