//! TEMPORAL, solo para la rama de prueba: anota cuánto tarda cada paso del
//! arranque en un .txt junto al ejecutable. No debe llegar a `main`.

use std::cell::Cell;
use std::fmt::{Debug, Write as _};
use std::fs::OpenOptions;
use std::io::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

static GRAFICAS: Mutex<String> = Mutex::new(String::new());
static TERMINADO: AtomicBool = AtomicBool::new(false);

thread_local! {
    static NIVEL: Cell<usize> = const { Cell::new(0) };
}

struct Tramo {
    nombre: String,
    nivel: usize,
    inicio: f64,
    duracion: Option<f64>,
}

/// Recibe las marcas que eframe y wgpu ya ponen con la biblioteca `profiling`.
struct Registro {
    main: Instant,
    /// Milisegundos entre la creación del proceso y `main`.
    antes: f64,
    tramos: Mutex<Vec<Tramo>>,
}

/// En las marcas de función, el nombre útil viene en el mensaje.
struct Mensaje<'a>(&'a mut String);

impl Visit for Mensaje<'_> {
    fn record_debug(&mut self, campo: &Field, valor: &dyn Debug) {
        if campo.name() == "message" {
            *self.0 = format!("{valor:?}");
        }
    }
}

impl Registro {
    fn ahora(&self) -> f64 {
        self.antes + self.main.elapsed().as_secs_f64() * 1000.0
    }

    fn informe(&self, tramos: &[Tramo]) -> String {
        let mut texto = format!(
            "== Ventana visible a los {:.0} ms ({:.0} ms antes de main)\n{}\n  inicio  duración  paso (desde 1 ms)\n",
            self.ahora(),
            self.antes,
            GRAFICAS.lock().unwrap(),
        );
        for tramo in tramos {
            if let Some(duracion) = tramo.duracion.filter(|duracion| *duracion >= 1.0) {
                let sangria = "  ".repeat(tramo.nivel);
                let _ = writeln!(
                    texto,
                    "{:8.1}  {duracion:8.1}  {sangria}{}",
                    tramo.inicio, tramo.nombre
                );
            }
        }
        texto
    }
}

impl Subscriber for Registro {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, datos: &Attributes<'_>) -> Id {
        if TERMINADO.load(Ordering::Relaxed) {
            return Id::from_u64(1);
        }
        let mut nombre = datos.metadata().name().to_owned();
        datos.record(&mut Mensaje(&mut nombre));
        let mut tramos = self.tramos.lock().unwrap();
        tramos.push(Tramo {
            nombre,
            nivel: 0,
            inicio: 0.0,
            duracion: None,
        });
        Id::from_u64(tramos.len() as u64)
    }

    fn enter(&self, id: &Id) {
        if TERMINADO.load(Ordering::Relaxed) {
            return;
        }
        let tramo = &mut self.tramos.lock().unwrap()[id.into_u64() as usize - 1];
        tramo.nivel = NIVEL.replace(NIVEL.get() + 1);
        tramo.inicio = self.ahora();
    }

    fn exit(&self, id: &Id) {
        if TERMINADO.load(Ordering::Relaxed) {
            return;
        }
        NIVEL.set(NIVEL.get().saturating_sub(1));
        let mut tramos = self.tramos.lock().unwrap();
        let tramo = &mut tramos[id.into_u64() as usize - 1];
        tramo.duracion = Some(self.ahora() - tramo.inicio);
        // Al salir de aquí la primera vez, eframe acaba de mostrar la ventana.
        if tramo.nombre.ends_with("post_rendering") {
            TERMINADO.store(true, Ordering::Relaxed);
            guardar(&self.informe(&tramos));
        }
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, _: &Event<'_>) {}
}

fn guardar(informe: &str) {
    let Ok(ejecutable) = std::env::current_exe() else {
        return;
    };
    let ruta = ejecutable.with_extension("tiempos.txt");
    if let Ok(mut archivo) = OpenOptions::new().create(true).append(true).open(ruta) {
        let _ = writeln!(archivo, "{informe}");
    }
}

pub fn empezar() {
    let registro = Registro {
        main: Instant::now(),
        antes: antes_de_main(),
        tramos: Mutex::default(),
    };
    let _ = tracing::subscriber::set_global_default(registro);
}

pub fn graficas(cc: &eframe::CreationContext<'_>) {
    if let Some(estado) = &cc.wgpu_render_state {
        let describir = |grafica: &eframe::wgpu::Adapter| {
            let datos = grafica.get_info();
            format!("{} ({:?})", datos.name, datos.device_type)
        };
        let todas: Vec<_> = estado.available_adapters.iter().map(describir).collect();
        *GRAFICAS.lock().unwrap() = format!(
            "Gráficas: {}\nElegida: {}",
            todas.join(", "),
            describir(&estado.adapter)
        );
    }
}

/// Lo que tardó Windows en cargar el programa. No incluye lo que el antivirus
/// haga antes de crear el proceso.
fn antes_de_main() -> f64 {
    // Un FILETIME son 64 bits, en unidades de 100 ns.
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessTimes(
            proceso: *mut core::ffi::c_void,
            creacion: *mut u64,
            salida: *mut u64,
            nucleo: *mut u64,
            usuario: *mut u64,
        ) -> i32;
        fn GetSystemTimePreciseAsFileTime(hora: *mut u64);
    }
    let [mut creacion, mut salida, mut nucleo, mut usuario, mut hora] = [0; 5];
    // SAFETY: todos los punteros apuntan a variables vivas de 64 bits.
    let bien = unsafe {
        GetSystemTimePreciseAsFileTime(&mut hora);
        GetProcessTimes(
            GetCurrentProcess(),
            &mut creacion,
            &mut salida,
            &mut nucleo,
            &mut usuario,
        )
    };
    if bien == 0 {
        return 0.0;
    }
    hora.saturating_sub(creacion) as f64 / 10_000.0
}
