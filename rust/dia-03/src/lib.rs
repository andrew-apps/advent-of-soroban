//! Puerta 3 · Ownership sin miedo

// ---------- Aprendiz ----------

/// Antes recibía `Vec<String>` y se QUEDABA con el vector (move).
/// Ahora recibe un préstamo de solo lectura `&[String]`: quien llama
/// sigue siendo dueño de sus palabras.
pub fn total_letras(palabras: &[String]) -> usize {
    palabras.iter().map(|p| p.len()).sum()
}

// ---------- Builder ----------

/// Modifica el texto en su lugar: lo pasa a mayúsculas y agrega "!".
/// `&mut String` = un único préstamo con permiso de escritura.
pub fn gritar(texto: &mut String) {
    texto.make_ascii_uppercase();
    texto.push('!');
}

// ---------- Legendaria ----------

/// Devuelve la cadena más larga (o `a` si empatan).
///
/// `'a` es un *lifetime*: un nombre para "cuánto tiempo vive un préstamo".
/// La firma dice: "el resultado vive como mucho lo mismo que vivan
/// `a` y `b`". Así el compilador sabe que no puedes usar el resultado
/// después de que una de las entradas deje de existir.
pub fn mas_larga<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_pierdo_mis_palabras() {
        let palabras = vec![String::from("Inti"), String::from("Raymi")];
        let n = total_letras(&palabras);
        assert_eq!(n, 9);
        assert_eq!(palabras.len(), 2); // ✅ solo prestamos el vector
    }

    #[test]
    fn grita_sin_crear_otro_string() {
        let mut texto = String::from("hola");
        gritar(&mut texto);
        assert_eq!(texto, "HOLA!");
    }

    #[test]
    fn elige_la_mas_larga() {
        assert_eq!(mas_larga("sol", "luna"), "luna");
        assert_eq!(mas_larga("inti", "sol"), "inti");
    }

    #[test]
    fn el_resultado_no_sobrevive_a_sus_entradas() {
        let larga = String::from("Machu Picchu");
        let resultado;
        {
            let corta = String::from("Cusco");
            resultado = mas_larga(&larga, &corta);
            assert_eq!(resultado, "Machu Picchu"); // ✅ aquí ambas siguen vivas
        }
        // Si descomentas la línea de abajo, el compilador la rechaza:
        //
        // assert_eq!(resultado, "Machu Picchu");
        //
        // error[E0597]: `corta` does not live long enough
        //   `corta` se libera al cerrar el bloque, pero `resultado`
        //   podría apuntar a ella (la firma usa el mismo `'a` para ambas).
        let _ = &larga;
    }
}
