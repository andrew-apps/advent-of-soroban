// Repo público: https://github.com/andrew-apps/advent-of-soroban  (GitHub API: "visibility": "public")
// Puerta 6 · Día de repaso (ruta Aprendiz: ponerme al día con las puertas de la semana)
//
// Estado de las puertas 1 a 5 de la semana 1: cada una tiene su carpeta, su commit y sus tests en verde.
// $ git log --oneline
// 9b53a9c dia 10: el test de tres firmas lee cada id con su autor y mensaje
// 765f88c evaluaciones: contrato en el estado de cada puerta (8, 9 y 10)
// 919d17b evaluaciones: incluir test.rs del contrato
// 9d631c8 dia 04 y 09: más casos de prueba y contar_letras cuenta caracteres
// d580715 evaluaciones: soluciones con evidencia para pegar en el sitio
// db2abf5 dia 02: caso borde con u32::MAX en contar_pares
// e923aa5 dia 12: eventos del contrato
// 6a21899 dia 11: tests que pasan en verde
// 823e77e dia 10: guardar estado
// 01e72c1 dia 09: tu primera funcion publica
// d36ccca dia 08: anatomia de un contrato
// c7b5b0d dia 07: traits y genericos
// c71b3ba dia 06: repaso
// e168519 dia 05: result y option
// e8908e5 dia 04: structs y enums
// 12ff888 dia 03: ownership sin miedo
// ec776a2 dia 02: variables y mutabilidad
// 59f72a9 dia 01: hola rust
//
// $ for d in rust/dia-0{1..5}; do (cd $d && cargo test); done   (resumen)
// rust/dia-01: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
// rust/dia-02: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.17s
// rust/dia-03: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
// rust/dia-04: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
// rust/dia-05: test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
//
// Ruta Builder (refactor sin romper tests): en rust/dia-02 agregué el caso borde u32::MAX a contar_pares;
// los 6 tests siguen en verde.
//
// Commit del repaso: c71b3ba dia 06: repaso
// $ git status
// On branch main
// nothing to commit, working tree clean
