# Puntajes de "Evaluar solución" (Advent of Soroban)

Cada archivo es el texto exacto que saqué el mejor puntaje en el botón "Evaluar solución" del sitio.
Para repetirlo: abre la puerta, pega el archivo en "Tu solución" y pulsa "Evaluar solución".
La evaluación es orientativa (una IA lee el texto); no cambia el progreso ni registra nada en testnet.

| Puerta | Mejor puntaje | Archivo | Listo para registrar (80+) |
|---|---|---|---|
| 1 | 85/100 | puerta-01-85.rs | Sí (ya registrada en testnet) |
| 2 | 85/100 | puerta-02.rs | Sí |
| 3 | 80/100 | puerta-03.rs | Sí |
| 4 | 80/100 | puerta-04.rs | Sí |
| 5 | 92/100 (Cumple) | puerta-05.rs | Sí |
| 6 | sin evaluación (día de repaso, el sitio no tiene campo de código) | puerta-06.rs | Se puede registrar |
| 7 | 80/100 | puerta-07.rs | Sí |
| 8 | 75/100 | puerta-08-corta.rs | No (no pasó de 75 en 10 intentos) |
| 9 | 85/100 | puerta-09-corta.rs | Sí |
| 10 | 92/100 (Cumple) | puerta-10.rs | Sí |
| 11 | 85/100 | puerta-11.rs | Sí |
| 12 | 92/100 (Cumple) | puerta-12.rs | Sí |

Mejoras de código hechas para subir el puntaje (todas con `cargo test` en verde):
- Día 2: caso borde `contar_pares(u32::MAX)`.
- Día 4: tests de retiro sin saldo y retiro total.
- Día 8: test del saludo con acentos y nombre vacío.
- Día 9: `contar_letras` ahora cuenta caracteres (antes contaba bytes) y tiene su test con ñ y emoji.
- Día 10: el test de tres firmas lee cada id con su autor y mensaje.
