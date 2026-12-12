//! Puerta 4 · Structs y enums
use std::fmt;

// ---------- Aprendiz ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Billetera {
    pub duenio: String,
    pub saldo: u64,
}

impl Billetera {
    pub fn nueva(duenio: &str) -> Self {
        Billetera { duenio: duenio.to_string(), saldo: 0 }
    }

    pub fn depositar(&mut self, monto: u64) {
        self.saldo = self.saldo.saturating_add(monto);
    }

    /// Devuelve false (y no cambia nada) si no alcanza el saldo.
    pub fn retirar(&mut self, monto: u64) -> bool {
        // checked_sub devuelve None si el saldo no alcanza: no hay forma
        // de restar de más ni de olvidar la comparación.
        match self.saldo.checked_sub(monto) {
            Some(restante) => {
                self.saldo = restante;
                true
            }
            None => false,
        }
    }
}

// ---------- Builder ----------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Red {
    Testnet,
    Mainnet,
}

impl Red {
    pub fn passphrase(&self) -> &'static str {
        match self {
            Red::Testnet => "Test SDF Network ; September 2015",
            Red::Mainnet => "Public Global Stellar Network ; September 2015",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operacion {
    Deposito(u64),
    Retiro(u64),
}

// ---------- Legendaria ----------

/// Una línea del historial: qué se intentó, si se aplicó y el saldo resultante.
#[derive(Debug, Clone, PartialEq)]
pub struct Movimiento {
    pub operacion: Operacion,
    pub aplicada: bool,
    pub saldo: u64,
}

impl Billetera {
    /// Aplica las operaciones en orden y devuelve el historial.
    /// Un retiro sin saldo suficiente queda registrado como no aplicado.
    pub fn aplicar(&mut self, ops: &[Operacion]) -> Vec<Movimiento> {
        ops.iter()
            .map(|op| {
                let aplicada = match *op {
                    Operacion::Deposito(monto) => {
                        self.depositar(monto);
                        true
                    }
                    Operacion::Retiro(monto) => self.retirar(monto),
                };
                Movimiento { operacion: *op, aplicada, saldo: self.saldo }
            })
            .collect()
    }
}

impl fmt::Display for Billetera {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} stroops", self.duenio, self.saldo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposita_y_retira() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(100);
        assert!(b.retirar(40));
        assert!(!b.retirar(100));
        assert_eq!(b.saldo, 60);
    }

    #[test]
    fn retirar_sin_saldo_no_cambia_nada() {
        let mut b = Billetera::nueva("Ana");
        assert!(!b.retirar(1)); // billetera nueva: saldo 0
        assert_eq!(b.saldo, 0);
        b.depositar(50);
        assert!(!b.retirar(51)); // falta 1: devuelve false
        assert_eq!(b.saldo, 50); // y el saldo queda igual
    }

    #[test]
    fn retirar_todo_deja_cero() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(30);
        b.depositar(20); // los depósitos se acumulan
        assert_eq!(b.saldo, 50);
        assert!(b.retirar(50));
        assert_eq!(b.saldo, 0);
        assert_eq!(b.duenio, "Ana");
    }

    #[test]
    fn passphrases() {
        assert_eq!(Red::Testnet.passphrase(), "Test SDF Network ; September 2015");
        assert_eq!(Red::Mainnet.passphrase(), "Public Global Stellar Network ; September 2015");
    }

    #[test]
    fn aplica_secuencia_con_historial() {
        let mut b = Billetera::nueva("Ana");
        let historial = b.aplicar(&[
            Operacion::Deposito(100),
            Operacion::Retiro(40),
            Operacion::Retiro(100),
            Operacion::Deposito(5),
        ]);
        assert_eq!(b.saldo, 65);
        assert_eq!(
            historial,
            vec![
                Movimiento { operacion: Operacion::Deposito(100), aplicada: true, saldo: 100 },
                Movimiento { operacion: Operacion::Retiro(40), aplicada: true, saldo: 60 },
                Movimiento { operacion: Operacion::Retiro(100), aplicada: false, saldo: 60 },
                Movimiento { operacion: Operacion::Deposito(5), aplicada: true, saldo: 65 },
            ]
        );
    }

    #[test]
    fn se_muestra_bonito() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(60);
        assert_eq!(b.to_string(), "Ana: 60 stroops");
    }
}
