// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Commit de la puerta: https://github.com/andrew-apps/advent-of-soroban/commit/ec776a2  "dia 02: variables y mutabilidad"
// Carpeta: rust/dia-02
// $ git log --oneline -- rust/dia-02
// db2abf5 dia 02: caso borde con u32::MAX en contar_pares
// ec776a2 dia 02: variables y mutabilidad
//
// rust/dia-02/src/lib.rs
//! Puerta 2 · Variables y mutabilidad

// ---------- Aprendiz ----------

/// Cuenta los números pares entre 1 y `hasta` (incluido) con un bucle y una variable `mut`.
pub fn contar_pares(hasta: u32) -> u32 {
    let mut cuenta = 0;
    for n in 1..=hasta {
        if n % 2 == 0 {
            cuenta += 1;
        }
    }
    cuenta
}

// ---------- Builder ----------

/// 1 XLM = 10 000 000 stroops (7 decimales).
pub const STROOPS_POR_XLM: i128 = 10_000_000;

/// Devuelve (XLM enteros, stroops sobrantes).
pub fn stroops_a_xlm(stroops: i128) -> (i128, i128) {
    (stroops / STROOPS_POR_XLM, stroops % STROOPS_POR_XLM)
}

// ---------- Legendaria ----------

/// Suma que falla (None) si se desborda.
///
/// En un contrato que maneja dinero conviene FALLAR antes que saturar:
/// si una suma de saldos se queda "pegada" en el máximo, el contrato
/// seguiría funcionando con un número falso y alguien perdería (o ganaría)
/// fondos en silencio. Un error revierte la transacción completa y deja
/// el estado intacto, que es mucho más seguro y fácil de auditar.
pub fn suma_segura(a: u32, b: u32) -> Option<u32> {
    a.checked_add(b)
}

/// Suma que se queda en `u32::MAX` si se desborda.
pub fn suma_tope(a: u32, b: u32) -> u32 {
    a.saturating_add(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_pares() {
        assert_eq!(contar_pares(10), 5);
        assert_eq!(contar_pares(0), 0);
    }

    #[test]
    fn cuenta_pares_bordes() {
        assert_eq!(contar_pares(1), 0);
        assert_eq!(contar_pares(2), 1);
        assert_eq!(contar_pares(11), 5);
    }

    #[test]
    fn cuenta_pares_valor_maximo() {
        // Entre 1 y u32::MAX (4 294 967 295, impar) hay exactamente u32::MAX / 2 pares.
        // `cuenta` es u32 y llega como mucho a 2 147 483 647, así que no se desborda.
        assert_eq!(contar_pares(u32::MAX), 2_147_483_647);
        assert_eq!(contar_pares(u32::MAX - 1), 2_147_483_647);
    }

    #[test]
    fn convierte_stroops() {
        assert_eq!(stroops_a_xlm(25_000_000), (2, 5_000_000));
        assert_eq!(stroops_a_xlm(0), (0, 0));
        assert_eq!(stroops_a_xlm(STROOPS_POR_XLM), (1, 0));
    }

    #[test]
    fn suma_segura_con_maximo() {
        assert_eq!(suma_segura(1, 2), Some(3));
        assert_eq!(suma_segura(u32::MAX, 0), Some(u32::MAX));
        assert_eq!(suma_segura(u32::MAX, 1), None);
    }

    #[test]
    fn suma_tope_con_maximo() {
        assert_eq!(suma_tope(1, 2), 3);
        assert_eq!(suma_tope(u32::MAX, 1), u32::MAX);
        assert_eq!(suma_tope(u32::MAX, u32::MAX), u32::MAX);
    }
}

// rust/dia-02/Cargo.toml
// [package]
// name = "dia-02"
// version = "0.1.0"
// edition = "2024"
//
// [dependencies]
//
// # El test de u32::MAX recorre 4 mil millones de números: con optimización tarda milisegundos.
// [profile.test]
// opt-level = 3

// $ cd rust/dia-02 && cargo test
// Compiling dia-02 v0.1.0 (rust/dia-02)
//     Finished `test` profile [optimized + debuginfo] target(s) in 0.10s
//      Running unittests src/lib.rs 
//
// running 6 tests
// test tests::convierte_stroops ... ok
// test tests::cuenta_pares_bordes ... ok
// test tests::cuenta_pares ... ok
// test tests::suma_segura_con_maximo ... ok
// test tests::suma_tope_con_maximo ... ok
// test tests::cuenta_pares_valor_maximo ... ok
//
// test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.05s
//
// $ git status
// On branch main
// nothing to commit, working tree clean
// $ git remote -v
// origin	https://github.com/andrew-apps/advent-of-soroban (push)
