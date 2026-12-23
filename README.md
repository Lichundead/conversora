# Calculadora de Dinero COP

Aplicación de escritorio para contar y sumar efectivo en pesos colombianos.
Escribes cuántas unidades tienes de cada denominación y el total se actualiza
al instante.

[![CI](https://github.com/Lichundead/conversora/actions/workflows/ci.yml/badge.svg)](https://github.com/Lichundead/conversora/actions/workflows/ci.yml)
[![Release](https://github.com/Lichundead/conversora/actions/workflows/release.yml/badge.svg)](https://github.com/Lichundead/conversora/actions/workflows/release.yml)

## Requisitos

[Rust](https://www.rust-lang.org/tools/install) 1.95 o posterior. La interfaz usa
[egui](https://github.com/emilk/egui).

## Ejecutar

```bash
cargo run --release
```

Con el teclado, `Enter`, `Tab` o `↓` pasan a la casilla siguiente y `↑` vuelve a la
anterior. En Windows, los colores claros u oscuros siguen los del sistema; en Linux
la ventana es siempre oscura.

## Estructura

```
src/main.rs     ventana e icono
src/logica.rs   cálculo y tabla de denominaciones (sin interfaz)
src/gui.rs      interfaz
build.rs        icono y versión del .exe
about.toml      licencias de dependencias que se aceptan
about.hbs       plantilla de LICENCIAS.txt
fuentes/        Roboto
iconos/         icono de la aplicación
```

## Pruebas

```bash
cargo test --locked
```

Van dentro de cada módulo. Las de la interfaz la dibujan en memoria, así que no
necesitan pantalla.

## Lint

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

## Empaquetar un ejecutable

```bash
cargo build --release --locked
```

El resultado queda en `target/release/`.

## CI/CD

- **CI** (`.github/workflows/ci.yml`): en cada pull request y en cada push a
  `main` corre `rustfmt` y `clippy`, las pruebas en Linux y Windows, y
  comprueba que el binario de Linux se construye y se abre. Para lanzarlo a mano sobre
  una rama sin PR, usa el botón *Run workflow* (`workflow_dispatch`).
- **Release** (`.github/workflows/release.yml`): al empujar una etiqueta `v*`
  ejecuta primero el workflow de CI completo y, solo si pasa, construye los
  binarios de Windows y Linux y publica una release de GitHub con ellos
  adjuntos. Una etiqueta no dispara `ci.yml` por sí sola, así que sin ese paso
  una versión se podría publicar desde un commit sin verificar.

Formato de cada entrega:

| Plataforma | Asset | Por qué |
|---|---|---|
| Windows | `.exe` suelto | No hay bit de ejecución que preservar |
| Linux | `.tar.gz` | Un asset suelto se descarga sin permiso de ejecución |

Los binarios no están firmados, así que SmartScreen avisará al abrir el de Windows.
El de Linux pide Ubuntu 24.04 o equivalente (glibc 2.39), y `libxcursor1`, `libxi6`
y `libxkbcommon-x11-0`; si falta algo, no abre.

Para publicar una versión:

```bash
git tag v0.2.0
git push origin v0.2.0
```

## Licencia

[MIT](LICENSE). Los ejecutables incluyen la fuente Roboto, con licencia
[Apache 2.0](fuentes/LICENSE), y bibliotecas de terceros. Cada release adjunta todas
las licencias en `LICENCIAS.txt`, que se genera con
[cargo-about](https://github.com/EmbarkStudios/cargo-about).
