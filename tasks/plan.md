# Plan: pasar la calculadora a Rust

Estado: **la aplicación ya está solo en Rust**. Quedan dos cosas: probar que los colores cambian sin reiniciar y abrir el `.exe` en un Windows real. Las tareas, con sus criterios, están en [todo.md](todo.md).

## Qué se hace

Reescribir la aplicación en Rust con el mismo comportamiento y el mismo aspecto, y
publicar los mismos archivos en cada release, para Windows y Linux. macOS se dejó el
2026-12-23. Python sigue funcionando y publicándose hasta la última tarea, que es la que
lo borra.

No se añaden funciones.

## Punto de partida (medido el 2026-12-23, commit 1bfd5cb)

| | Hoy |
|---|---|
| Código | 48 líneas de lógica, 266 de interfaz, 262 de pruebas |
| Pruebas | 31, todas pasan |
| `.app` de macOS | 29 MB; 13 MB en zip |
| Release v0.2.2 | Windows 10,8 MB, Linux 22,7 MB, macOS 9,3 MB |
| Abrir la ventana en este Mac | 0,55 s, sin contar el arranque de Python |
| Tamaño de la ventana | 892 × 441 |

El cálculo ya es instantáneo, así que Rust no lo hará notar más rápido. Lo que puede
mejorar es el tamaño del ejecutable y el tiempo de arranque. Se mide en el punto de
control 1, antes de escribir el resto de la interfaz.

## Decisiones

**Interfaz: egui (`eframe` 0.38).**
- Sus pruebas (`egui_kittest`) corren sin pantalla, y casi toda la suite actual es de interfaz.
- Incluye soporte para lectores de pantalla (AccessKit) y sigue el tema claro u oscuro del sistema.
- Licencia MIT/Apache.
- En contra: cambia de API a menudo (de la 0.34 a la 0.38 entre mayo y diciembre de 2026).
  `Cargo.lock` fija la versión.

Descartadas:
- **Slint:** GPL o licencia propia, más restrictivas que la MIT de este repositorio.
- **Tauri:** obliga a rehacer la interfaz en HTML y CSS, además de Rust.
- **iced:** su última versión estable es de diciembre de 2025.
- **Rust solo para la lógica, llamado desde Python:** son 48 líneas; añade complejidad y no quita nada.

**Dibujo con `glow` (OpenGL) en Linux y `wgpu` (DirectX 12) en Windows.** `glow` pesa
menos, pero en Windows no siempre hay un OpenGL moderno. DirectX 12 tiene un modo por
software en Windows 10 y 11.

**Roboto normal y negrita, incluidas en el binario.** El diseño usa mucha negrita y egui
no trae ninguna. Roboto (Apache 2.0) es la fuente que la app ya usa en Windows y Linux;
en macOS sustituye a la del sistema.

**Importes en `u64`.** El total máximo es 188.849.999.999.811.150: cabe en `u64`, y un
`f64` perdería pesos.

**Estructura.** Un solo paquete, con el mismo reparto que hoy:

```
Cargo.toml
build.rs          icono del .exe
src/main.rs       ventana e icono
src/logica.rs     cálculo y denominaciones, sin interfaz
src/gui.rs        interfaz
```

Las pruebas van dentro de cada módulo.

## Diferencias de comportamiento

| Caso | Hoy | En Rust |
|---|---|---|
| Dígitos de otros alfabetos (`٣`) | Se aceptan como 3 | Se rechazan: solo 0-9 |
| Importes larguísimos en el recibo | La ventana se ensancha | La línea se escribe más pequeña |
| Tecla `Esc` | No hace nada | La casilla suelta el foco; `Tab` lo devuelve a la primera |
| Tema en Linux | Sigue el del sistema | Siempre oscuro |
| Aspecto de los controles | CustomTkinter | egui, con los mismos colores y medidas |

Cualquier otra diferencia que aparezca es un error.

## Orden

```
1 lógica ─ 2 contar y ver el total ─┬─ 3 teclado ────────┐
             (punto de control 1)   ├─ 4 recibo ─────────┼─ 6 CI ─ 7 release ─ 8 borrar Python
                                    └─ 5 limpiar ────────┘
                                       (control 2)                (control 3)
```

3, 4 y 5 son independientes, pero tocan `src/gui.rs`: conviene hacerlas en serie.

## Riesgos

| Riesgo | Impacto | Qué se hace |
|---|---|---|
| El resultado no compensa la reescritura | Alto | Medir en el control 1 y decidir ahí si se sigue |
| OpenGL falla en algún Windows (máquinas virtuales, escritorio remoto) | Alto | El 2026-12-23 el `.exe` se cerró al abrirse en la máquina de GitHub, probablemente por esto. Windows pasó a `wgpu` con DirectX 12 y ya se abre ahí; falta un Windows real |
| Roboto pide repartir su licencia con el binario | Bajo | Se adjunta a la release como `Roboto-LICENSE.txt` |

## Rendimiento en equipos modestos

Medido el 2026-12-23 en Linux con 1 núcleo, 1 GB de RAM y sin tarjeta gráfica (contenedor en
un Apple M5; un procesador viejo tardará bastante más). El 99 % del gasto es dibujar píxeles;
el código de la calculadora no llega al 1 %.

| Idea | Antes → después | Resultado |
|---|---|---|
| Cursor sin parpadeo | En reposo, 6 % → 0,01 % del núcleo | Se queda |
| Fondo con `clear_color`, no con un rectángulo | 7,4 → 4,7 ms por fotograma | Se queda |
| Sombra del recibo solo en modo claro | 7,4 → 6,4 ms por fotograma | Se queda |
| Las tres juntas | 7,4 → 3,7 ms por fotograma | Antes del rediseño eran 5,7 |
| Quitar el difuminado (`dithering`) | 4,7 → 4,5 ms por fotograma | Descartada: apenas suma |
| `MemoryHints::MemoryUsage` en wgpu | Reserva 64 → 12 MB; en uso, 99 MB igual | Descartada; probada con Vulkan, no en Windows |

La memoria en uso va de 76 a 102 MB. Cada tecla provoca 3 o 4 fotogramas: lo decide egui.

## Preguntas abiertas

1. **¿Qué buscas con el cambio?** Si es aprender Rust o distribuir algo más ligero, el plan
   sirve. Si es velocidad al contar, no lo notarás.
2. **¿Publicamos antes la v0.3.0 en Python?** El rediseño está en `main`, pero la última
   release es la v0.2.2. Recomendado: queda una versión estable a la que volver.
