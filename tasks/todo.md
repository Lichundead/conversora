# Tareas: pasar la calculadora a Rust

Decisiones y riesgos en [plan.md](plan.md). Se trabaja en una rama con PR, porque la CI
se dispara con el PR.

En todas las tareas deben pasar:

```bash
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
```

---

## [x] Tarea 1: Lógica en Rust

Crear el paquete y portar `logica.py` con sus 14 pruebas.

**Criterios**
- [x] `Cargo.toml` declara `license = "MIT"`, como `pyproject.toml`.
- [x] Están las 11 denominaciones, con los mismos valores, etiquetas y orden.
- [x] Las 14 pruebas de `test_calculadora.py` tienen su equivalente y pasan.
- [x] Una prueba nueva comprueba el total máximo: 188.849.999.999.811.150.

**Verificación:** `cargo test logica`

**Depende de:** instalar Rust (≥ 1.95)
**Archivos:** `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/logica.rs`, `.gitignore`
**Tamaño:** S

## [ ] Tarea 2: Contar y ver el total

Ventana con las dos columnas de casillas y el total, que se actualiza al escribir.
Es la parte con más incógnitas: fuente, colores, tema y tamaño del binario.

**Criterios**
- [x] Escribir 3 en $10.000 muestra `$30.000`; corregir una casilla no acumula; borrarla vuelve a `$0`.
- [x] Solo admite hasta 12 dígitos, con espacios alrededor; `abc`, `-1` y `2²` se rechazan.
- [x] Cada casilla tiene nombre accesible («Billete de $50.000»), y las pruebas la buscan por él.
- [x] Colores claros y oscuros iguales a los de `gui.py`, según el sistema, en macOS.
- [ ] Lo mismo en Linux. Hoy sale siempre oscuro: winit no informa del tema y egui cae en el
  oscuro. Python pregunta a `gsettings` y, si no responde, usa el claro.
- [ ] Cambian sin reiniciar al cambiar el sistema (falta probarlo a mano).

**Verificación:** `cargo test gui`. Pendiente: abrir las dos versiones lado a lado en claro y en oscuro

**Depende de:** 1
**Archivos:** `Cargo.toml`, `src/main.rs`, `src/gui.rs`, `fuentes/`
**Tamaño:** M

## Punto de control 1: ¿seguimos?

- [x] Medido en este Mac el 2026-12-23, Python como `.app` y Rust como binario suelto:

  | | Python | Rust |
  |---|---|---|
  | Tamaño | 29 MB | 5,5 MB |
  | Comprimido | 13 MB | 2,8 MB |
  | Hasta ver la ventana (mediana de 6) | 0,57 s | 0,25 s |

- [ ] La ventana te convence visualmente (pasa al punto de control 2).
- [x] **Decides tú si se sigue.** Se sigue. Si no, se descarta la rama y Python queda intacto.

---

## [x] Tarea 3: Teclado

**Criterios**
- [x] `Enter` y `↓` avanzan, `↑` retrocede, en círculo: desde la última casilla se vuelve a la primera.
- [x] Al llegar con esas teclas queda seleccionado el contenido, y la fila activa se resalta.
- [x] `Tab` recorre las 11 casillas, y al abrir el foco está en la primera ($100.000).

**Verificación:** `cargo test teclado`. A mano: escribir una letra en medio de `123` no mueve el cursor ni borra nada

**Depende de:** 2
**Archivos:** `src/gui.rs`
**Tamaño:** S

## [x] Tarea 4: Recibo

**Criterios**
- [x] Muestra solo lo contado, de mayor a menor (`23 × $50.000` → `$1.150.000`), y el aviso si no hay nada.
- [x] La ventana no crece al llenarlo; si falta alto (400 × 400) se recorta la lista, nunca el total.
- [x] El total máximo (24 caracteres con puntos y `$`) cabe en el ancho del papel, y el borde inferior es dentado.

**Verificación:** `cargo test recibo`. Pendiente: comparar con la versión de Python con las 11 líneas llenas

**Depende de:** 2
**Archivos:** `src/gui.rs`
**Tamaño:** M

## [x] Tarea 5: Limpiar y Deshacer

**Criterios**
- [x] «Limpiar» vacía todo, lleva el foco a la primera casilla y pasa a «Deshacer», que devuelve las cantidades.
- [x] Escribir después de limpiar descarta lo guardado; sin nada escrito, el botón no hace nada.
- [x] Es la última parada de `Tab` y responde a `Enter` y a espacio.

**Verificación:** `cargo test limpiar`

**Depende de:** 2
**Archivos:** `src/gui.rs`
**Tamaño:** S

## Punto de control 2: misma aplicación

- [x] Cada prueba de `test_gui.py` tiene equivalente en Rust, salvo una: que la ventana no crezca al llenar el recibo. En Rust nada cambia su tamaño, así que se prueba que las 11 líneas caben.
- [ ] Revisión tuya con las dos versiones abiertas, en claro y en oscuro.

---

## [x] Tarea 6: CI de Rust

Añadir los trabajos de Rust a `ci.yml` sin quitar los de Python.

**Criterios**
- [x] Formato y clippy en Linux; pruebas en Linux y Windows. macOS se quitó: ya no se
  prueba ni se publica nada para ese sistema.
- [x] El binario de release se abre bajo Xvfb y sigue vivo a los 15 s, como el control actual.

**Verificación:** el PR queda en verde

**Depende de:** 3, 4, 5
**Archivos:** `.github/workflows/ci.yml`
**Tamaño:** S

## [ ] Tarea 7: Empaquetado y release

Cambiar PyInstaller por `cargo build --release`. Escrito y ensayado en local; los criterios se
marcan al ver los archivos de GitHub.

**Criterios**
- [ ] Mismos nombres y formatos: `.exe` suelto y `.tar.gz` para Linux.
- [ ] El `.exe` lleva su icono, no abre una consola y se abre en la máquina de Windows de GitHub.
- [ ] La versión sale de `Cargo.toml`.
- [x] El README dice qué necesita en Linux: glibc 2.39, `libxcursor1`, `libxi6` y `libxkbcommon-x11-0`.

**Verificación:** lanzar `release.yml` a mano sobre la rama; sin etiqueta construye los archivos y no publica

**Depende de:** 6
**Archivos:** `.github/workflows/release.yml`, `Cargo.toml`, `build.rs`, `.cargo/config.toml`, `README.md`
**Tamaño:** M

## Punto de control 3: antes de borrar Python

- [ ] Los dos archivos descargados se abren en un equipo real de cada sistema, sobre todo en Windows.
- [ ] **Apruebas borrar la versión de Python.**

---

## [ ] Tarea 8: Retirar Python

Escrita; no se fusiona hasta pasar el punto de control 3.

**Criterios**
- [x] Se borran `main.py`, `calculadora_dinero/*.py`, `tests/`, `pyproject.toml`, `uv.lock` y `.python-version`; los iconos pasan a `iconos/`.
- [x] `ci.yml` se queda sin los trabajos de Python, y `release.yml` sigue construyendo los dos archivos.
- [x] El README explica cómo ejecutar, probar y empaquetar con `cargo`.

**Verificación:** `git grep -niE 'python|pyinstaller|tkinter|uv run'` no devuelve nada fuera de `tasks/`, y la CI pasa

**Depende de:** 7 y el punto de control 3
**Archivos:** los borrados, más `README.md`, `.gitignore`, `ci.yml`, `Cargo.toml` y `build.rs` (ruta de los iconos)
**Tamaño:** M; pasa de 5 archivos, pero casi todo es borrar
