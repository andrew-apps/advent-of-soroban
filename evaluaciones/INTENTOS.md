# Todos los intentos de "Evaluar solución"

Por cada puerta: cada intento, su puntaje, el texto que se pegó y la retroalimentación de la IA que se pudo guardar.

- Textos pegados: carpeta `intentos/`.
- Retroalimentación de la IA: carpeta `retroalimentacion/`. Se guardó la última y la mejor evaluación de cada puerta, no todas. Al copiarla del navegador se quitaron algunos símbolos (`&`, `<`, `>`, `=`, `!`, `+`, `%`), por eso a veces faltan.
- Los primeros intentos de las puertas 1 y 2 no se guardaron tal cual; donde dice "aprox" es la versión más cercana que hay.

| Puerta | Intento | Puntaje | Texto pegado | Retroalimentación guardada |
|---|---|---|---|---|
| 1 | 1 | 65 | intentos/puerta-01-intento-1.rs (código escrito a mano, sin salida de comandos) | no guardada |
| 1 | 2 | 75 | intentos/puerta-01-intento-2-aprox.rs (Cargo.toml, código y salida de cargo test) | no guardada |
| 1 | 3 | 75 | no guardado. Ojo: este texto tenía líneas de salida escritas a mano que no venían de una ejecución real | no guardada |
| 1 | 4 | 85 | intentos/puerta-01-intento-4.rs (solo salidas reales) | no guardada |
| 2 | 1 | 70 | intentos/puerta-02-intento-1-aprox.rs (faltaba el test con u32::MAX) | no guardada |
| 2 | 2 | 85 | intentos/puerta-02-intento-2.rs | retroalimentacion/puerta-02-intento-2.txt |
| 3 | 1 | 80 | intentos/puerta-03-intento-1.rs | retroalimentacion/puerta-03-intento-1.txt |
| 4 | 1 | 70 | intentos/puerta-04-intento-1.rs | ver abajo |
| 4 | 2 | 70 | intentos/puerta-04-intento-2.rs | ver abajo |
| 4 | 3 | 70 | intentos/puerta-04-intento-3.rs (mismo texto que el 2) | retroalimentacion/puerta-04-un-intento-de-70.txt (de uno de los tres de 70) |
| 4 | 4 | 80 | intentos/puerta-04-intento-3.rs (mismo texto) | retroalimentacion/puerta-04-intento-80.txt |
| 5 | 1 | 92 Cumple | intentos/puerta-05-intento-1.rs | retroalimentacion/puerta-05-intento-1.txt |
| 6 | - | sin evaluación | intentos/puerta-06-sin-evaluacion.rs (día de repaso: el sitio no tiene campo ni botón Evaluar) | no aplica |
| 7 | 1 | 80 | intentos/puerta-07-intento-1.rs | retroalimentacion/puerta-07-intento-1.txt |
| 8 | 1 | 65 | intentos/puerta-08-intento-1.rs | no guardada |
| 8 | 2 | 60 | intentos/puerta-08-intento-2.rs | no guardada |
| 8 | 3 | 72 | intentos/puerta-08-intento-3.rs | no guardada |
| 8 | 4, 5, 6 | 60, 70, 70 | intentos/puerta-08-intento-4-a-6.rs | retroalimentacion/puerta-08-ultimo-intento-70.txt (de un intento de 70) |
| 8 | 7 | (incluido arriba) | intentos/puerta-08-intento-7.rs (con el test de acentos) | - |
| 8 | 8 a 11 (versión corta) | 75, 70, 72, 70 | intentos/puerta-08-intento-8-a-11.rs | retroalimentacion/puerta-08-mejor-intento-75.txt |
| 9 | 1 | 70 | intentos/puerta-09-intento-1.rs | no guardada |
| 9 | 2 | 70 | intentos/puerta-09-intento-2.rs | no guardada |
| 9 | 3 a 5 | 72, 72, 70 | intentos/puerta-09-intento-3-a-5.rs | no guardada |
| 9 | 6 | 70 | intentos/puerta-09-intento-6.rs | no guardada |
| 9 | 7 y 8 (versión corta) | 70, 85 | intentos/puerta-09-intento-7-y-8.rs | retroalimentacion/puerta-09-mejor-intento-85.txt |
| 9 | otra evaluación | 78 | una de las versiones largas | retroalimentacion/puerta-09-otra-evaluacion-78.txt |
| 10 | 1 | 60 | intentos/puerta-10-intento-1.rs (sin el código de test.rs) | retroalimentacion/puerta-10-intento-1-60.txt |
| 10 | 2 y 3 | 70, 72 | intentos/puerta-10-intento-2-y-3.rs | no guardada |
| 10 | 4 | 92 Cumple | intentos/puerta-10-intento-4.rs | retroalimentacion/puerta-10-intento-4-92.txt |
| 11 | 1 | 85 | intentos/puerta-11-intento-1.rs | retroalimentacion/puerta-11-intento-1.txt |
| 12 | 1 | 92 Cumple | intentos/puerta-12-intento-1.rs | retroalimentacion/puerta-12-intento-1.txt |

Notas:
- En la puerta 8, los intentos 4 a 7 se hicieron con textos de los commits 3009b97 y 6664ae2. El reparto exacto de puntajes entre esos dos textos no quedó anotado.
- El mejor texto de cada puerta sigue en `evaluaciones/puerta-XX.rs` y la tabla resumen en `PUNTAJES.md`.
