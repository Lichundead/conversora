# Calculadora de Dinero COP

Aplicación de escritorio para contar y sumar efectivo en pesos colombianos.
Escribes cuántas unidades tienes de cada denominación y el total se actualiza
al instante.

[![CI](https://github.com/Lichundead/conversora/actions/workflows/ci.yml/badge.svg)](https://github.com/Lichundead/conversora/actions/workflows/ci.yml)
[![Release](https://github.com/Lichundead/conversora/actions/workflows/release.yml/badge.svg)](https://github.com/Lichundead/conversora/actions/workflows/release.yml)

## Requisitos

- [uv](https://docs.astral.sh/uv/). Crea `.venv` con la versión de Python de
  `.python-version` (la descarga si falta) y las dependencias de `uv.lock`.
- La interfaz usa [CustomTkinter](https://customtkinter.tomschimansky.com/); el
  cálculo, solo la biblioteca estándar.

## Ejecutar

```bash
uv run main.py
```

Con el teclado, `Enter`, `Tab` o `↓` pasan a la casilla siguiente y `↑` vuelve a la
anterior. Los colores claros u oscuros siguen los del sistema.

## Estructura

```
main.py                        punto de entrada
calculadora_dinero/logica.py   cálculo y tabla de denominaciones (sin tkinter)
calculadora_dinero/gui.py      interfaz (CustomTkinter)
tests/                         pruebas unitarias
```

La lógica no importa `tkinter`, así que se puede probar y reutilizar sin
interfaz gráfica.

## Pruebas

```bash
uv run python -m unittest discover -s tests -t . -v
```

Las pruebas de `tests/test_gui.py` necesitan un display; si no hay, se saltan
solas. Para forzarlas en Linux sin escritorio:

```bash
xvfb-run -a uv run python -m unittest discover -s tests -t . -v
```

## Lint

```bash
uv run ruff check .
```

## Empaquetar un ejecutable

Los ejecutables que se publican salen de la versión en Rust (`src/`), con Rust 1.95
o posterior:

```bash
cargo build --release
```

El resultado queda en `target/release/`.

## CI/CD

- **CI** (`.github/workflows/ci.yml`): en cada pull request y en cada push a
  `main` corre `ruff`, la suite de pruebas en Linux y Windows, y
  comprueba que el ejecutable se puede construir. Para lanzarlo a mano sobre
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
[Apache 2.0](fuentes/LICENSE).
