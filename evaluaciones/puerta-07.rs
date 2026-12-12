// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Commit de la puerta: https://github.com/andrew-apps/advent-of-soroban/commit/c7b5b0d  "dia 07: traits y genericos"
// Carpeta: rust/dia-07
// $ git log --oneline -- rust/dia-07
// c7b5b0d dia 07: traits y genericos
//
// rust/dia-07/src/lib.rs
//! Puerta 7 · Traits y genéricos

// ---------- Aprendiz ----------

pub trait Activo {
    fn codigo(&self) -> String;
    fn decimales(&self) -> u32;

    // Legendaria: método por defecto.
    fn nombre(&self) -> String {
        self.codigo()
    }
}

pub struct Xlm;
pub struct Usdc;

impl Activo for Xlm {
    fn codigo(&self) -> String {
        "XLM".to_string()
    }
    fn decimales(&self) -> u32 {
        7
    }
    // Sobrescribe el método por defecto.
    fn nombre(&self) -> String {
        "Stellar Lumens".to_string()
    }
}

impl Activo for Usdc {
    fn codigo(&self) -> String {
        "USDC".to_string()
    }
    fn decimales(&self) -> u32 {
        7
    }
}

// ---------- Builder ----------

/// 125000000 con 7 decimales → "12.5000000 XLM".
pub fn formatear<T: Activo + ?Sized>(activo: &T, monto: i128) -> String {
    let escala = 10i128.pow(activo.decimales());
    let signo = if monto < 0 { "-" } else { "" };
    let abs = monto.unsigned_abs();
    let escala = escala as u128;
    format!(
        "{signo}{}.{:0ancho$} {}",
        abs / escala,
        abs % escala,
        activo.codigo(),
        ancho = activo.decimales() as usize
    )
}

/// El mayor elemento de un slice, o None si está vacío.
pub fn mayor<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut max = iter.next()?;
    for x in iter {
        if x > max {
            max = x;
        }
    }
    Some(max)
}

// ---------- Legendaria ----------

/// Portafolio heterogéneo: cada activo es un tipo distinto detrás de `dyn Activo`.
pub type Portafolio = Vec<(Box<dyn Activo>, i128)>;

pub fn lineas_portafolio(portafolio: &Portafolio) -> Vec<String> {
    portafolio
        .iter()
        .map(|(activo, monto)| format!("{}: {}", activo.nombre(), formatear(activo.as_ref(), *monto)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activos() {
        assert_eq!(Xlm.codigo(), "XLM");
        assert_eq!(Usdc.decimales(), 7);
        assert_eq!(Usdc.codigo(), "USDC");
        assert_eq!(Xlm.decimales(), 7);
    }

    #[test]
    fn formatea_montos() {
        assert_eq!(formatear(&Xlm, 125_000_000), "12.5000000 XLM");
        assert_eq!(formatear(&Usdc, 1), "0.0000001 USDC");
    }

    #[test]
    fn formatea_monto_cero() {
        assert_eq!(formatear(&Xlm, 0), "0.0000000 XLM");
    }

    #[test]
    fn mayor_generico() {
        assert_eq!(mayor(&[3, 9, 2]), Some(9));
        assert_eq!(mayor(&[1.5, -2.0]), Some(1.5));
        assert_eq!(mayor::<i32>(&[]), None);
    }

    #[test]
    fn nombre_por_defecto_y_sobrescrito() {
        assert_eq!(Usdc.nombre(), "USDC");
        assert_eq!(Xlm.nombre(), "Stellar Lumens");
    }

    #[test]
    fn portafolio_dyn() {
        let portafolio: Portafolio = vec![(Box::new(Xlm), 125_000_000), (Box::new(Usdc), 30_000_000)];
        assert_eq!(
            lineas_portafolio(&portafolio),
            vec!["Stellar Lumens: 12.5000000 XLM", "USDC: 3.0000000 USDC"]
        );
    }
}

// rust/dia-07/Cargo.toml
// [package]
// name = "dia-07"
// version = "0.1.0"
// edition = "2024"
//
// [dependencies]

// $ cd rust/dia-07 && cargo test
// Compiling dia-07 v0.1.0 (rust/dia-07)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s
//      Running unittests src/lib.rs 
//
// running 6 tests
// test tests::activos ... ok
// test tests::formatea_montos ... ok
// test tests::nombre_por_defecto_y_sobrescrito ... ok
// test tests::mayor_generico ... ok
// test tests::portafolio_dyn ... ok
// test tests::formatea_monto_cero ... ok
//
// test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
//
// $ git status
// On branch main
// nothing to commit, working tree clean
// $ git remote -v
// origin	https://github.com/andrew-apps/advent-of-soroban (push)
