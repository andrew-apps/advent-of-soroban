// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Commit de la puerta: https://github.com/andrew-apps/advent-of-soroban/commit/e168519  "dia 05: result y option"
// Carpeta: rust/dia-05
// $ git log --oneline -- rust/dia-05
// e168519 dia 05: result y option
//
// rust/dia-05/src/lib.rs
//! Puerta 5 · Result y Option
//! Sin `unwrap()` en el código de producción.

// ---------- Aprendiz ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Billetera {
    pub duenio: String,
    pub saldo: u64,
}

#[derive(Debug, PartialEq)]
pub enum ErrorBilletera {
    MontoCero,
    SaldoInsuficiente,
}

impl Billetera {
    pub fn nueva(duenio: &str) -> Self {
        Billetera { duenio: duenio.to_string(), saldo: 0 }
    }

    pub fn depositar(&mut self, monto: u64) {
        self.saldo += monto;
    }

    /// Devuelve el saldo restante o un error claro.
    pub fn retirar(&mut self, monto: u64) -> Result<u64, ErrorBilletera> {
        if monto == 0 {
            return Err(ErrorBilletera::MontoCero);
        }
        if monto > self.saldo {
            return Err(ErrorBilletera::SaldoInsuficiente);
        }
        self.saldo -= monto;
        Ok(self.saldo)
    }
}

// ---------- Builder ----------

pub fn buscar<'a>(billeteras: &'a [Billetera], duenio: &str) -> Option<&'a Billetera> {
    billeteras.iter().find(|b| b.duenio == duenio)
}

/// Si el retiro falla, `?` devuelve el error antes de tocar el destino.
pub fn transferir(
    origen: &mut Billetera,
    destino: &mut Billetera,
    monto: u64,
) -> Result<(), ErrorBilletera> {
    origen.retirar(monto)?;
    destino.depositar(monto);
    Ok(())
}

// ---------- Legendaria ----------

pub const DECIMALES: usize = 7;

#[derive(Debug, PartialEq)]
pub enum ErrorParseo {
    Vacio,
    Negativo,
    DemasiadosDecimales,
    Invalido,
    Desborde,
}

/// Convierte "12.5" o "0.0000001" a stroops (7 decimales) sin usar f64.
pub fn parsear_xlm(texto: &str) -> Result<i128, ErrorParseo> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(ErrorParseo::Vacio);
    }
    if texto.starts_with('-') {
        return Err(ErrorParseo::Negativo);
    }

    let (entera, decimal) = match texto.split_once('.') {
        Some((e, d)) => (e, d),
        None => (texto, ""),
    };
    if entera.is_empty() && decimal.is_empty() {
        return Err(ErrorParseo::Invalido);
    }
    if decimal.len() > DECIMALES {
        return Err(ErrorParseo::DemasiadosDecimales);
    }
    let solo_digitos = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    if !solo_digitos(entera) || !solo_digitos(decimal) {
        return Err(ErrorParseo::Invalido);
    }

    let mut stroops: i128 = 0;
    // Parte entera + decimales rellenados con ceros hasta 7 cifras.
    let relleno = DECIMALES - decimal.len();
    for c in entera.chars().chain(decimal.chars()).chain("0".repeat(relleno).chars()) {
        let digito = i128::from(c as u8 - b'0');
        stroops = stroops
            .checked_mul(10)
            .and_then(|v| v.checked_add(digito))
            .ok_or(ErrorParseo::Desborde)?;
    }
    Ok(stroops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errores_claros() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(50);
        assert_eq!(b.retirar(0), Err(ErrorBilletera::MontoCero));
        assert_eq!(b.retirar(80), Err(ErrorBilletera::SaldoInsuficiente));
        assert_eq!(b.retirar(20), Ok(30));
    }

    #[test]
    fn busca_por_duenio() {
        let billeteras = vec![Billetera::nueva("Ana"), Billetera::nueva("Luis")];
        assert_eq!(buscar(&billeteras, "Luis").map(|b| b.duenio.as_str()), Some("Luis"));
        assert_eq!(buscar(&billeteras, "Rosa"), None);
    }

    #[test]
    fn transfiere_si_alcanza() {
        let mut ana = Billetera::nueva("Ana");
        let mut luis = Billetera::nueva("Luis");
        ana.depositar(100);
        assert_eq!(transferir(&mut ana, &mut luis, 30), Ok(()));
        assert_eq!((ana.saldo, luis.saldo), (70, 30));
    }

    #[test]
    fn transferencia_fallida_no_toca_el_destino() {
        let mut ana = Billetera::nueva("Ana");
        let mut luis = Billetera::nueva("Luis");
        ana.depositar(10);
        assert_eq!(transferir(&mut ana, &mut luis, 30), Err(ErrorBilletera::SaldoInsuficiente));
        assert_eq!(transferir(&mut ana, &mut luis, 0), Err(ErrorBilletera::MontoCero));
        assert_eq!((ana.saldo, luis.saldo), (10, 0));
    }

    #[test]
    fn parsea_decimales() {
        assert_eq!(parsear_xlm("12.5"), Ok(125_000_000));
        assert_eq!(parsear_xlm("0.0000001"), Ok(1));
        assert_eq!(parsear_xlm("3"), Ok(30_000_000));
        assert_eq!(parsear_xlm(".5"), Ok(5_000_000));
    }

    #[test]
    fn rechaza_vacio() {
        assert_eq!(parsear_xlm(""), Err(ErrorParseo::Vacio));
        assert_eq!(parsear_xlm("   "), Err(ErrorParseo::Vacio));
    }

    #[test]
    fn rechaza_negativos() {
        assert_eq!(parsear_xlm("-1"), Err(ErrorParseo::Negativo));
    }

    #[test]
    fn rechaza_mas_de_7_decimales() {
        assert_eq!(parsear_xlm("0.00000001"), Err(ErrorParseo::DemasiadosDecimales));
    }

    #[test]
    fn rechaza_texto_invalido() {
        assert_eq!(parsear_xlm("abc"), Err(ErrorParseo::Invalido));
        assert_eq!(parsear_xlm("1.2.3"), Err(ErrorParseo::Invalido));
        assert_eq!(parsear_xlm("."), Err(ErrorParseo::Invalido));
    }

    #[test]
    fn detecta_desborde() {
        assert_eq!(parsear_xlm(&"9".repeat(40)), Err(ErrorParseo::Desborde));
    }
}

// rust/dia-05/Cargo.toml
// [package]
// name = "dia-05"
// version = "0.1.0"
// edition = "2024"
//
// [dependencies]

// $ cd rust/dia-05 && cargo test
// Compiling dia-05 v0.1.0 (rust/dia-05)
//     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s
//      Running unittests src/lib.rs 
//
// running 10 tests
// test tests::errores_claros ... ok
// test tests::busca_por_duenio ... ok
// test tests::rechaza_mas_de_7_decimales ... ok
// test tests::detecta_desborde ... ok
// test tests::rechaza_negativos ... ok
// test tests::parsea_decimales ... ok
// test tests::rechaza_texto_invalido ... ok
// test tests::rechaza_vacio ... ok
// test tests::transferencia_fallida_no_toca_el_destino ... ok
// test tests::transfiere_si_alcanza ... ok
//
// test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
//
// $ git status
// On branch main
// nothing to commit, working tree clean
// $ git remote -v
// origin	https://github.com/andrew-apps/advent-of-soroban (push)
