//! Interfaz: planilla para escribir las cantidades y recibo que las va sumando.

use std::any::TypeId;
use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{
    Align, Align2, Button, Color32, Context, CursorIcon, FontData, FontDefinitions, FontFamily,
    FontId, Frame, Id, Key, Label, Layout, Modifiers, Painter, Pos2, Rect, RichText, Shadow, Shape,
    Stroke, StrokeKind, SurrenderFocusOn, TextBuffer, TextEdit, Theme, Ui, UiBuilder, Vec2,
    Visuals, pos2, text::CharIndex, text_edit::TextEditState, text_selection::CCursorRange, vec2,
};

use crate::logica::{DENOMINACIONES, calcular_total, es_cantidad_valida, parsear_cantidad};

// Los pares son [modo claro, modo oscuro]: egui sigue el del sistema.
const FONDO: [Color32; 2] = [
    Color32::from_rgb(0xFF, 0xFF, 0xFF),
    Color32::from_rgb(0x1A, 0x1F, 0x1D),
];
const FILA_ACTIVA: [Color32; 2] = [
    Color32::from_rgb(0xE3, 0xF0, 0xE8),
    Color32::from_rgb(0x24, 0x38, 0x2D),
];
const TEXTO: [Color32; 2] = [
    Color32::from_rgb(0x16, 0x20, 0x1B),
    Color32::from_rgb(0xF0, 0xF4, 0xF2),
];
const TEXTO_SUAVE: [Color32; 2] = [
    Color32::from_rgb(0x56, 0x63, 0x5C),
    Color32::from_rgb(0xA3, 0xAD, 0xA8),
];
const BORDE: [Color32; 2] = [
    Color32::from_rgb(0x7C, 0x87, 0x82),
    Color32::from_rgb(0x7D, 0x88, 0x83),
];
const ACENTO: [Color32; 2] = [
    Color32::from_rgb(0x14, 0x53, 0x2D),
    Color32::from_rgb(0x6F, 0xCB, 0x93),
];
const MESA: [Color32; 2] = [
    Color32::from_rgb(0xDD, 0xE3, 0xDF),
    Color32::from_rgb(0x0F, 0x13, 0x11),
];
const PAPEL: [Color32; 2] = [
    Color32::from_rgb(0xFF, 0xFF, 0xFF),
    Color32::from_rgb(0x26, 0x2D, 0x2A),
];

const PLATEADO: Color32 = Color32::from_rgb(0x8C, 0x96, 0x9A);
const DORADO: Color32 = Color32::from_rgb(0xB8, 0x8A, 0x2E);
/// Colores [exterior, interior] del billete o la moneda de verdad, según el Banco
/// de la República. Van en el mismo orden que `DENOMINACIONES`.
const COLORES: [[Color32; 2]; DENOMINACIONES.len()] = [
    [PLATEADO, PLATEADO],
    [DORADO, DORADO],
    [PLATEADO, PLATEADO],
    [PLATEADO, DORADO],
    [DORADO, PLATEADO],
    [
        Color32::from_rgb(0x3F, 0x7F, 0xC4),
        Color32::from_rgb(0xB9, 0xD5, 0xF2),
    ],
    [
        Color32::from_rgb(0x9A, 0x6B, 0x45),
        Color32::from_rgb(0xE6, 0xCF, 0xBA),
    ],
    [
        Color32::from_rgb(0xCB, 0x4B, 0x4B),
        Color32::from_rgb(0xF6, 0xC6, 0xC4),
    ],
    [
        Color32::from_rgb(0xD8, 0x74, 0x26),
        Color32::from_rgb(0xFB, 0xD6, 0xB3),
    ],
    [
        Color32::from_rgb(0x8A, 0x62, 0xBE),
        Color32::from_rgb(0xDD, 0xCB, 0xF3),
    ],
    [
        Color32::from_rgb(0x3C, 0x91, 0x5C),
        Color32::from_rgb(0xBF, 0xE5, 0xCC),
    ],
];

/// Tamaño de la ventana, que también es el mínimo.
pub const MEDIDAS: Vec2 = vec2(948.0, 456.0);
/// La primera casilla en pantalla, que es la de mayor valor.
const PRIMERA: usize = DENOMINACIONES.len() - 1;
const ANCHO_MESA: f32 = 360.0;
const ANCHO_GRUPO: f32 = 250.0;
const HUECO_GRUPOS: f32 = 32.0;
const ALTO_FILA: f32 = 57.0;
const DIENTES: usize = 19;
const ALTO_DIENTE: f32 = 8.0;

/// Tope de bytes en una casilla, espacios incluidos: pegar un millón de espacios
/// congelaba la ventana.
const LARGO_MAXIMO_CASILLA: usize = 64;

const AVISO: &str = "Escribe cuántos tienes de cada uno\ny aquí verás la cuenta.";

fn normal(puntos: f32) -> FontId {
    FontId::proportional(puntos)
}

fn negrita(puntos: f32) -> FontId {
    FontId::new(puntos, FontFamily::Name("negrita".into()))
}

fn fuentes() -> FontDefinitions {
    let mut fuentes = FontDefinitions::empty();
    let normal = FontData::from_static(include_bytes!("../fuentes/Roboto-Regular.ttf"));
    let negrita = FontData::from_static(include_bytes!("../fuentes/Roboto-Bold.ttf"));
    fuentes.font_data.insert("normal".into(), Arc::new(normal));
    fuentes
        .font_data
        .insert("negrita".into(), Arc::new(negrita));
    for (familia, fuente) in [
        (FontFamily::Proportional, "normal"),
        (FontFamily::Monospace, "normal"),
        (FontFamily::Name("negrita".into()), "negrita"),
    ] {
        fuentes.families.insert(familia, vec![fuente.into()]);
    }
    fuentes
}

fn id_casilla(i: usize) -> Id {
    Id::unique(DENOMINACIONES[i].0)
}

/// Pone un texto en un sitio fijo, a la izquierda (`Min`) o a la derecha
/// (`Max`), sin partirlo si no cabe.
fn etiqueta(ui: &mut Ui, sitio: Rect, lado: Align, texto: RichText) {
    let disposicion = match lado {
        Align::Max => Layout::right_to_left(Align::Center),
        _ => Layout::left_to_right(Align::Center),
    };
    ui.scope_builder(UiBuilder::new().max_rect(sitio).layout(disposicion), |ui| {
        ui.add(Label::new(texto).selectable(false).extend())
    });
}

/// Un billete o una moneda en pequeño, para reconocer la fila de un vistazo.
/// `sitio` es la mitad de su borde izquierdo.
fn muestra(pintor: &Painter, sitio: Pos2, i: usize) {
    let [exterior, interior] = COLORES[i];
    if DENOMINACIONES[i].1.starts_with("Billete de") {
        let centro = sitio + vec2(15.0, 0.0);
        let billete = Rect::from_center_size(centro, vec2(30.0, 17.0));
        pintor.rect_filled(billete, 3.0, exterior);
        pintor.circle_filled(centro, 4.5, interior);
    } else {
        let centro = sitio + vec2(10.0, 0.0);
        pintor.circle_filled(centro, 10.0, exterior);
        pintor.circle_filled(centro, 6.0, interior);
    }
}

/// Separa los miles con puntos: 1150000 → "1.150.000".
fn en_pesos(cantidad: u64) -> String {
    let digitos = cantidad.to_string();
    let mut texto = String::new();
    for (i, digito) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(digito);
    }
    texto
}

/// Texto de una casilla, que rechaza lo que no sea una cantidad.
#[derive(Default)]
struct Cantidad(String);

impl TextBuffer for Cantidad {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        &self.0
    }

    fn insert_text(&mut self, texto: &str, posicion: CharIndex) -> usize {
        let mut nuevo = self.0.clone();
        let insertados = nuevo.insert_text(texto, posicion);
        // Solo espacios también vale: si no, no se podría borrar el 12 de " 12 ".
        if nuevo.len() <= LARGO_MAXIMO_CASILLA
            && (nuevo.trim().is_empty() || es_cantidad_valida(&nuevo))
        {
            self.0 = nuevo;
            insertados
        } else {
            0
        }
    }

    fn delete_char_range(&mut self, rango: Range<CharIndex>) {
        self.0.delete_char_range(rango);
    }

    fn type_id(&self) -> TypeId {
        TypeId::of::<Self>()
    }
}

/// Las cantidades van en el mismo orden que `DENOMINACIONES`.
#[derive(Default)]
pub struct Calculadora {
    cantidades: [Cantidad; DENOMINACIONES.len()],
    /// Cantidades que «Deshacer» devolvería.
    borrado: Option<[Cantidad; DENOMINACIONES.len()]>,
}

impl Calculadora {
    pub fn new(ctx: &Context) -> Self {
        ctx.set_fonts(fuentes());
        // Sin esto, un clic fuera de las casillas dejaría el teclado sin destino.
        ctx.options_mut(|o| o.input_options.surrender_focus_on = SurrenderFocusOn::Never);
        for (tema, texto) in [Theme::Light, Theme::Dark].into_iter().zip(TEXTO) {
            ctx.style_mut_of(tema, |estilo| {
                estilo.visuals.text_cursor.stroke.color = texto;
                // Parpadear obliga a redibujar sin parar: sin tarjeta gráfica gasta
                // procesador aunque nadie toque la ventana.
                estilo.visuals.text_cursor.blink = false;
            });
        }
        let calculadora = Self::default();
        calculadora.ir_a(ctx, PRIMERA);
        calculadora
    }

    fn total(&self) -> u64 {
        let textos = self.cantidades.iter().map(TextBuffer::as_str);
        calcular_total(
            DENOMINACIONES
                .map(|(valor, _)| valor)
                .into_iter()
                .zip(textos),
        )
    }

    /// Lleva el foco a una casilla con su contenido seleccionado, para que lo
    /// que se escriba lo sustituya.
    fn ir_a(&self, ctx: &Context, i: usize) {
        let id = id_casilla(i);
        let mut estado = TextEdit::load_state(ctx, id).unwrap_or_default();
        let todo = CCursorRange::select_all_str(self.cantidades[i].as_str());
        estado.cursor.set_char_range(Some(todo));
        TextEdit::store_state(ctx, id, estado);
        ctx.memory_mut(|memoria| memoria.request_focus(id));
        ctx.request_repaint();
    }

    /// Enter y ↓ avanzan, ↑ retrocede, en círculo. Se atiende después de
    /// dibujar las casillas: si un dígito y un Enter llegan en el mismo
    /// fotograma, el dígito se queda en la casilla en la que se escribió.
    fn teclado(&self, ctx: &Context) {
        let total = DENOMINACIONES.len();
        let con_foco = |&i: &usize| ctx.memory(|memoria| memoria.has_focus(id_casilla(i)));
        let Some(actual) = (0..total).find(con_foco) else {
            return;
        };
        let pulsada = |tecla| ctx.input_mut(|e| e.consume_key(Modifiers::NONE, tecla));
        // En pantalla van de mayor a menor, al revés que en `DENOMINACIONES`.
        if pulsada(Key::Enter) || pulsada(Key::ArrowDown) {
            self.ir_a(ctx, (actual + total - 1) % total);
        } else if pulsada(Key::ArrowUp) {
            self.ir_a(ctx, (actual + 1) % total);
        }
    }

    /// Dibuja en `arriba` el título y las filas de las denominaciones que
    /// cumplen `incluir`, de mayor a menor, que es como se cuenta el efectivo.
    fn grupo(&mut self, ui: &mut Ui, arriba: Rect, titulo: &str, incluir: fn(&str) -> bool) {
        let modo = usize::from(ui.visuals().dark_mode);
        ui.painter().text(
            arriba.min + vec2(12.0, 16.0),
            Align2::LEFT_CENTER,
            titulo,
            negrita(17.0),
            TEXTO[modo],
        );

        let primera = arriba.min + vec2(0.0, 38.0);
        let mut fila = Rect::from_min_size(primera, vec2(ANCHO_GRUPO, ALTO_FILA));
        for (i, (valor, nombre)) in DENOMINACIONES.into_iter().enumerate().rev() {
            if incluir(nombre) {
                self.fila(ui, fila, i, valor, nombre);
                fila = fila.translate(vec2(0.0, ALTO_FILA));
            }
        }
    }

    fn fila(&mut self, ui: &mut Ui, fila: Rect, i: usize, valor: u64, nombre: &str) {
        let modo = usize::from(ui.visuals().dark_mode);
        let id = id_casilla(i);
        let activa = ui.input(|e| e.focused) && ui.memory(|memoria| memoria.has_focus(id));
        let pintor = ui.painter();
        if activa {
            pintor.rect_filled(fila, 10.0, FILA_ACTIVA[modo]);
        }

        // La de $1.000 existe en billete y en moneda: es la única que lo aclara.
        let tipo = nombre.split(" de ").next().unwrap_or_default();
        let doble = tipo.contains('/');
        let centro = fila.center().y;
        muestra(pintor, pos2(fila.left() + 12.0, centro), i);
        pintor.text(
            pos2(fila.left() + 132.0, centro - if doble { 7.0 } else { 0.0 }),
            Align2::RIGHT_CENTER,
            format!("${}", en_pesos(valor)),
            negrita(17.0),
            TEXTO[modo],
        );
        if doble {
            pintor.text(
                pos2(fila.left() + 132.0, centro + 10.0),
                Align2::RIGHT_CENTER,
                tipo.replace('/', " o ").to_lowercase(),
                normal(12.0),
                TEXTO_SUAVE[modo],
            );
        }
        pintor.text(
            pos2(fila.left() + 147.0, centro),
            Align2::CENTER_CENTER,
            "×",
            normal(16.0),
            TEXTO_SUAVE[modo],
        );

        let (borde, grosor) = if activa { (ACENTO, 2.0) } else { (BORDE, 1.0) };
        let caja = Rect::from_center_size(pos2(fila.right() - 48.0, centro), vec2(80.0, 38.0));
        let casilla = ui.put(
            caja,
            TextEdit::singleline(&mut self.cantidades[i])
                .id(id)
                .font(negrita(17.0))
                .text_color(TEXTO[modo])
                .align(Align2::CENTER_CENTER)
                .min_size(caja.size())
                .desired_width(caja.width())
                .return_key(None)
                .frame(
                    Frame::new()
                        .fill(FONDO[modo])
                        .stroke(Stroke::new(grosor, borde[modo]))
                        .corner_radius(8.0)
                        .inner_margin(4.0),
                ),
        );
        // El valor va pintado, no es una etiqueta: sin esto la casilla no
        // tendría nombre para un lector de pantalla.
        ui.accesskit_node_builder(id, |nodo| nodo.set_label(nombre));

        // Al llegar con Tab también se selecciona, pero no al hacer clic, que
        // coloca el cursor.
        let con_raton = ui.input(|e| e.pointer.any_down() || e.pointer.any_released());
        if casilla.gained_focus() && !casilla.changed() && !con_raton {
            self.ir_a(ui.ctx(), i);
        }
    }

    fn boton_limpiar(&mut self, ui: &mut Ui, caja: Rect) {
        if self.hay_algo_escrito() {
            self.borrado = None;
        }
        let modo = usize::from(ui.visuals().dark_mode);
        let texto = if self.borrado.is_some() {
            "Deshacer"
        } else {
            "Limpiar"
        };
        let fondo = if ui.rect_contains_pointer(caja) {
            FILA_ACTIVA
        } else {
            FONDO
        };
        let texto = RichText::new(texto).font(negrita(15.0)).color(ACENTO[modo]);
        let boton = Button::new(texto)
            .fill(fondo[modo])
            .stroke(Stroke::NONE)
            .corner_radius(8.0)
            .min_size(caja.size());
        let boton = ui
            .put(caja, boton)
            .on_hover_cursor(CursorIcon::PointingHand);
        let borde = if boton.has_focus() {
            Stroke::new(2.0, ACENTO[modo])
        } else {
            Stroke::new(1.0, BORDE[modo])
        };
        ui.painter()
            .rect_stroke(caja, 8.0, borde, StrokeKind::Inside);
        if boton.clicked() {
            self.limpiar(ui.ctx());
        }
    }

    fn hay_algo_escrito(&self) -> bool {
        self.cantidades
            .iter()
            .any(|cantidad| !cantidad.0.is_empty())
    }

    /// Vacía las casillas o, si ya se vaciaron, devuelve lo que tenían.
    fn limpiar(&mut self, ctx: &Context) {
        let vaciar = self.hay_algo_escrito();
        if vaciar {
            self.borrado = Some(std::mem::take(&mut self.cantidades));
        } else if let Some(borrado) = self.borrado.take() {
            self.cantidades = borrado;
        } else {
            return;
        }
        // Se olvida el historial de cada casilla: Ctrl+Z recuperaría solo una y,
        // al haber algo escrito, se perderían las demás.
        for i in 0..DENOMINACIONES.len() {
            TextEdit::store_state(ctx, id_casilla(i), TextEditState::default());
        }
        if vaciar {
            self.ir_a(ctx, PRIMERA);
        }
        ctx.request_repaint();
    }

    fn recibo(&self, ui: &mut Ui, mesa: Rect) {
        let modo = usize::from(ui.visuals().dark_mode);
        let mut papel = mesa.shrink(24.0);
        papel.max.y -= ALTO_DIENTE;
        ui.painter().rect_filled(mesa, 0.0, MESA[modo]);
        // En oscuro no se vería, y dibujarla cuesta.
        if !ui.visuals().dark_mode {
            let sombra = Shadow {
                offset: [0, 3],
                blur: 18,
                spread: 0,
                color: Color32::from_black_alpha(45),
            };
            ui.painter().add(sombra.as_shape(papel, 0.0));
        }
        ui.painter().rect_filled(papel, 0.0, PAPEL[modo]);
        // Borde dentado de papel cortado. Cada diente empieza un píxel por
        // encima para que no se note la unión con el papel.
        let ancho = papel.width() / DIENTES as f32;
        for diente in 0..DIENTES {
            let esquina = papel.left_bottom() + vec2(ancho * diente as f32, -1.0);
            let punta = esquina + vec2(ancho / 2.0, ALTO_DIENTE + 1.0);
            let puntos = vec![esquina, esquina + vec2(ancho, 0.0), punta];
            let triangulo = Shape::convex_polygon(puntos, PAPEL[modo], Stroke::NONE);
            ui.painter().add(triangulo);
        }

        // Se coloca desde abajo: si falta alto se recorta la lista, nunca el total.
        let interior = papel.shrink2(vec2(20.0, 14.0));
        let total = Rect::from_min_max(interior.left_bottom() - vec2(0.0, 46.0), interior.max);
        ui.painter().text(
            total.left_top() - vec2(0.0, 10.0),
            Align2::LEFT_CENTER,
            "Total",
            negrita(15.0),
            TEXTO_SUAVE[modo],
        );
        let corte = total.translate(vec2(0.0, -32.0));
        ui.painter().extend(Shape::dashed_line(
            &[corte.left_top(), corte.right_top()],
            Stroke::new(1.0, BORDE[modo]),
            6.0,
            3.5,
        ));

        let lista = Rect::from_min_max(interior.min, corte.right_top() - vec2(0.0, 6.0));
        ui.scope(|ui| {
            // Con margen a los lados: justo en el borde se comía parte del último cero.
            ui.set_clip_rect(ui.clip_rect().intersect(lista.expand2(vec2(2.0, 0.0))));
            self.lista(ui, lista);
        });

        let texto = format!("${}", en_pesos(self.total()));
        // Más pequeño si es muy largo, para que quepa en el ancho del papel.
        let puntos = (480 / texto.len()).min(40) as f32;
        let texto = RichText::new(texto).font(negrita(puntos));
        etiqueta(ui, total, Align::Max, texto.color(ACENTO[modo]));
    }

    /// Una línea por cada denominación contada, o un aviso si no hay ninguna.
    fn lista(&self, ui: &mut Ui, lista: Rect) {
        let modo = usize::from(ui.visuals().dark_mode);
        if self.total() == 0 {
            let sitio = Rect::from_min_size(lista.min, vec2(lista.width(), 38.0));
            let aviso = RichText::new(AVISO).font(normal(15.0));
            etiqueta(ui, sitio, Align::Min, aviso.color(TEXTO_SUAVE[modo]));
            return;
        }

        let mut linea = Rect::from_min_size(lista.min, vec2(lista.width(), 26.0));
        for ((valor, _), texto) in DENOMINACIONES.iter().zip(&self.cantidades).rev() {
            let cantidad = parsear_cantidad(texto.as_str());
            if cantidad == 0 {
                continue;
            }
            let cuenta = format!("{} × ${}", en_pesos(cantidad), en_pesos(*valor));
            let importe = format!("${}", en_pesos(cantidad * valor));
            // Más pequeña si es muy larga, para que las dos partes no se pisen.
            let junto = format!("{cuenta}{importe}");
            let galera = ui
                .painter()
                .layout_no_wrap(junto, normal(15.0), TEXTO[modo]);
            let puntos = 15.0 * ((linea.width() - 16.0) / galera.size().x).min(1.0);
            for (parte, lado) in [(cuenta, Align::Min), (importe, Align::Max)] {
                let parte = RichText::new(parte).font(normal(puntos));
                etiqueta(ui, linea, lado, parte.color(TEXTO[modo]));
            }
            linea = linea.translate(vec2(0.0, linea.height()));
        }
    }
}

impl eframe::App for Calculadora {
    /// El fondo va aquí y no como un rectángulo: sin tarjeta gráfica, pintar la
    /// ventana entera era lo más caro de cada fotograma.
    fn clear_color(&self, visuals: &Visuals) -> [f32; 4] {
        FONDO[usize::from(visuals.dark_mode)].to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ventana = ui.max_rect();
        let (planilla, mesa) = ventana.split_left_right_at_x(ventana.right() - ANCHO_MESA);
        let ancho = 2.0 * ANCHO_GRUPO + HUECO_GRUPOS;
        let billetes = Rect::from_min_size(
            pos2(planilla.center().x - ancho / 2.0, planilla.top() + 36.0),
            vec2(ANCHO_GRUPO, 0.0),
        );
        let monedas = billetes.translate(vec2(ANCHO_GRUPO + HUECO_GRUPOS, 0.0));
        self.grupo(ui, billetes, "Billetes", |nombre| {
            nombre.starts_with("Billete de")
        });
        self.grupo(ui, monedas, "Monedas", |nombre| {
            !nombre.starts_with("Billete de")
        });
        // Antes que el botón: el Enter que limpia no debe avanzar de casilla.
        self.teclado(ui.ctx());
        // En el hueco que deja la columna de monedas, que tiene una fila menos.
        let sexta_fila = monedas.right_top() + vec2(0.0, 38.0 + 5.0 * ALTO_FILA);
        let caja = Rect::from_min_size(sexta_fila + vec2(-112.0, 9.5), vec2(104.0, 38.0));
        self.boton_limpiar(ui, caja);
        self.recibo(ui, mesa);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    fn abrir() -> Harness<'static, Calculadora> {
        let mut ventana = Harness::builder()
            .with_size(MEDIDAS)
            .build_eframe(|cc| Calculadora::new(&cc.egui_ctx));
        ventana.run();
        ventana
    }

    /// Comprueba el total, que está al pie: el mismo importe puede salir también
    /// en una línea del recibo.
    fn comprobar_total(ventana: &Harness<Calculadora>, esperado: &str) -> Rect {
        let pie = ventana.ctx.content_rect().bottom() - 100.0;
        let mut sitios = ventana.get_all_by_label(esperado).map(|nodo| nodo.rect());
        sitios.find(|sitio| sitio.top() >= pie).expect(esperado)
    }

    /// Escribe como lo haría una persona, carácter a carácter.
    fn escribir(ventana: &mut Harness<Calculadora>, casilla: &str, texto: &str) {
        ventana.get_by_label(casilla).focus();
        ventana.run();
        for caracter in texto.chars() {
            ventana
                .get_by_label(casilla)
                .type_text(&caracter.to_string());
            ventana.run();
        }
    }

    fn borrar(ventana: &mut Harness<Calculadora>, casilla: &str) {
        ventana.get_by_label(casilla).focus();
        ventana.run();
        ventana.key_press(Key::Backspace);
        ventana.run();
    }

    #[test]
    fn separador_de_miles() {
        for (cantidad, texto) in [
            (0, "0"),
            (999, "999"),
            (1000, "1.000"),
            (100_000, "100.000"),
            (1_150_000, "1.150.000"),
        ] {
            assert_eq!(en_pesos(cantidad), texto);
        }
    }

    #[test]
    fn arranca_en_cero() {
        comprobar_total(&abrir(), "$0");
    }

    #[test]
    fn cada_denominacion_tiene_su_casilla() {
        let ventana = abrir();
        for (_, nombre) in DENOMINACIONES {
            ventana.get_by_label(nombre);
        }
    }

    #[test]
    fn una_casilla_actualiza_el_total() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $10.000", "3");
        comprobar_total(&ventana, "$30.000");
    }

    #[test]
    fn varias_casillas_se_suman() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $10.000", "2");
        escribir(&mut ventana, "Moneda de $500", "4");
        comprobar_total(&ventana, "$22.000");
    }

    #[test]
    fn corregir_una_casilla_no_acumula() {
        let mut ventana = abrir();
        let mil = "Billete/Moneda de $1.000";
        escribir(&mut ventana, mil, "50");
        comprobar_total(&ventana, "$50.000");
        borrar(&mut ventana, mil);
        comprobar_total(&ventana, "$5.000");
        borrar(&mut ventana, mil);
        comprobar_total(&ventana, "$0");
    }

    #[test]
    fn total_enorme_no_pierde_precision() {
        // Por encima de 2^53 un formato de float redondearía los últimos pesos.
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $100.000", "999999999999");
        escribir(&mut ventana, "Moneda de $50", "1");
        comprobar_total(&ventana, "$99.999.999.999.900.050");
    }

    #[test]
    fn la_casilla_rechaza_lo_que_no_sea_una_cantidad() {
        let mut ventana = abrir();
        let casilla = "Billete de $2.000";
        escribir(&mut ventana, casilla, "a-1.²2");
        assert_eq!(ventana.get_by_label(casilla).value().as_deref(), Some("12"));
        escribir(&mut ventana, casilla, "34567890123");
        assert_eq!(
            ventana.get_by_label(casilla).value().as_deref(),
            Some("123456789012")
        );
    }

    #[test]
    fn la_casilla_tolera_espacios_pegados() {
        let mut ventana = abrir();
        let casilla = "Billete de $2.000";
        ventana.get_by_label(casilla).focus();
        ventana.run();
        ventana.event(eframe::egui::Event::Paste(" 12 ".into()));
        ventana.run();
        comprobar_total(&ventana, "$24.000");
        // Un pegado que no es una cantidad no entra ni a trozos.
        ventana.event(eframe::egui::Event::Paste("1.000".into()));
        ventana.run();
        comprobar_total(&ventana, "$24.000");
    }

    #[test]
    fn la_casilla_rechaza_espacios_sin_fin() {
        let mut ventana = abrir();
        let casilla = "Billete de $100.000";
        for pegado in [" ".repeat(1000), " ".repeat(1000) + "12"] {
            ventana.event(eframe::egui::Event::Paste(pegado));
            ventana.run();
            assert_eq!(valor(&ventana, casilla), "");
        }
    }

    #[test]
    fn el_total_mas_largo_cabe_en_el_papel() {
        let mut ventana = abrir();
        for (_, nombre) in DENOMINACIONES {
            escribir(&mut ventana, nombre, "999999999999");
        }
        let total = comprobar_total(&ventana, "$188.849.999.999.811.150");
        assert!(total.width() <= ANCHO_MESA - 2.0 * (24.0 + 20.0), "{total}");
    }

    fn valor(ventana: &Harness<Calculadora>, casilla: &str) -> String {
        ventana.get_by_label(casilla).value().unwrap_or_default()
    }

    fn pulsar(ventana: &mut Harness<Calculadora>, modificadores: Modifiers, tecla: Key) {
        ventana.key_press_modifiers(modificadores, tecla);
        ventana.run();
    }

    /// Nombre de la casilla con el foco.
    fn enfocada(ventana: &Harness<Calculadora>) -> Option<&'static str> {
        let nombres = DENOMINACIONES.map(|(_, nombre)| nombre);
        nombres
            .into_iter()
            .find(|n| ventana.get_by_label(n).is_focused())
    }

    #[test]
    fn teclado_empieza_en_la_primera_casilla() {
        let mut ventana = abrir();
        assert_eq!(enfocada(&ventana), Some("Billete de $100.000"));
        ventana.event(eframe::egui::Event::Text("3".into()));
        ventana.run();
        comprobar_total(&ventana, "$300.000");
    }

    #[test]
    fn teclado_enter_y_flechas_recorren_las_casillas_en_circulo() {
        let mut ventana = abrir();
        let en_pantalla = DENOMINACIONES.map(|(_, nombre)| nombre);
        for avanzar in [Key::Enter, Key::ArrowDown] {
            for nombre in en_pantalla.into_iter().rev() {
                assert_eq!(enfocada(&ventana), Some(nombre));
                pulsar(&mut ventana, Modifiers::NONE, avanzar);
            }
        }
        // Desde la última se ha vuelto a la primera.
        assert_eq!(enfocada(&ventana), Some("Billete de $100.000"));
        pulsar(&mut ventana, Modifiers::NONE, Key::ArrowUp);
        assert_eq!(enfocada(&ventana), Some("Moneda de $50"));
        pulsar(&mut ventana, Modifiers::NONE, Key::ArrowUp);
        assert_eq!(enfocada(&ventana), Some("Moneda de $100"));
    }

    #[test]
    fn teclado_al_llegar_se_sustituye_lo_que_habia() {
        for (ida, vuelta) in [
            (
                (Modifiers::NONE, Key::Enter),
                (Modifiers::NONE, Key::ArrowUp),
            ),
            ((Modifiers::NONE, Key::Tab), (Modifiers::SHIFT, Key::Tab)),
        ] {
            let mut ventana = abrir();
            escribir(&mut ventana, "Billete de $100.000", "12");
            pulsar(&mut ventana, ida.0, ida.1);
            assert_eq!(enfocada(&ventana), Some("Billete de $50.000"));
            pulsar(&mut ventana, vuelta.0, vuelta.1);
            ventana.event(eframe::egui::Event::Text("3".into()));
            ventana.run();
            assert_eq!(valor(&ventana, "Billete de $100.000"), "3");
        }
    }

    #[test]
    fn teclado_digito_y_enter_a_la_vez_no_cambian_de_casilla() {
        let mut ventana = abrir();
        ventana.event(eframe::egui::Event::Text("5".into()));
        ventana.key_press(Key::Enter);
        ventana.step();
        ventana.run();
        assert_eq!(valor(&ventana, "Billete de $100.000"), "5");
        assert_eq!(valor(&ventana, "Billete de $50.000"), "");
        assert_eq!(enfocada(&ventana), Some("Billete de $50.000"));
    }

    #[test]
    fn teclado_letra_en_medio_no_mueve_el_cursor() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $100.000", "123");
        for _ in 0..2 {
            pulsar(&mut ventana, Modifiers::NONE, Key::ArrowLeft);
        }
        for texto in ["x", "0"] {
            ventana.event(eframe::egui::Event::Text(texto.into()));
            ventana.run();
        }
        assert_eq!(valor(&ventana, "Billete de $100.000"), "1023");
    }

    #[test]
    fn teclado_un_clic_fuera_no_pierde_la_casilla() {
        let mut ventana = abrir();
        for boton in [true, false] {
            ventana.event(eframe::egui::Event::PointerButton {
                pos: pos2(5.0, 5.0),
                button: eframe::egui::PointerButton::Primary,
                pressed: boton,
                modifiers: Modifiers::NONE,
            });
            ventana.run();
        }
        assert_eq!(enfocada(&ventana), Some("Billete de $100.000"));
    }

    fn llenar(ventana: &mut Harness<Calculadora>, cantidad: &str) {
        for (_, nombre) in DENOMINACIONES {
            escribir(ventana, nombre, cantidad);
        }
    }

    #[test]
    fn recibo_muestra_solo_lo_contado() {
        let mut ventana = abrir();
        ventana.get_by_label(AVISO);
        escribir(&mut ventana, "Moneda de $50", "1200");
        escribir(&mut ventana, "Billete de $50.000", "23");
        escribir(&mut ventana, "Moneda de $200", "0");

        // De mayor a menor, aunque se haya escrito en otro orden.
        let primera = ventana.get_by_label("23 × $50.000").rect();
        let segunda = ventana.get_by_label("1.200 × $50").rect();
        assert!(primera.bottom() <= segunda.top());
        ventana.get_by_label("$1.150.000");
        ventana.get_by_label("$60.000");
        assert!(ventana.query_by_label("0 × $200").is_none());
        assert!(ventana.query_by_label(AVISO).is_none());

        // Al borrar una cantidad, su línea desaparece y las demás suben.
        ventana.get_by_label("Billete de $50.000").focus();
        ventana.run();
        pulsar(&mut ventana, Modifiers::NONE, Key::Backspace);
        assert!(ventana.query_by_label("23 × $50.000").is_none());
        let unica = ventana.get_by_label("1.200 × $50").rect();
        assert_eq!(unica.top(), primera.top());
    }

    #[test]
    fn recibo_lleno_cabe_entero() {
        let mut ventana = abrir();
        llenar(&mut ventana, "9999");
        let ultima = ventana.get_by_label("9.999 × $50").rect();
        let total = comprobar_total(&ventana, "$1.888.311.150");
        assert!(ultima.bottom() < total.top());
        assert!(total.bottom() < MEDIDAS.y - 24.0);
    }

    #[test]
    fn recibo_si_falta_alto_recorta_la_lista_y_no_el_total() {
        // Una pantalla baja recorta la ventana aunque pida más alto.
        let mut ventana = abrir();
        llenar(&mut ventana, "9999");
        let baja = vec2(400.0, 400.0);
        ventana.set_size(baja);
        ventana.run();
        let total = comprobar_total(&ventana, "$1.888.311.150");
        assert!(Rect::from_min_size(pos2(0.0, 0.0), baja).contains_rect(total));
        // Las líneas se pintan, pero nunca por encima del total.
        let lineas = ventana.output().shapes.iter().filter(|pintado| {
            matches!(&pintado.shape, Shape::Text(texto) if texto.galley.text().contains('×')
                && texto.galley.text().contains('$'))
        });
        let recortes: Vec<_> = lineas.map(|linea| linea.clip_rect.bottom()).collect();
        assert!(!recortes.is_empty());
        assert!(recortes.iter().all(|&abajo| abajo < total.top()));
    }

    #[test]
    fn recibo_las_dos_partes_de_una_linea_larga_no_se_pisan() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $100.000", "999999999999");
        escribir(&mut ventana, "Moneda de $50", "1");
        let cuenta = ventana.get_by_label("999.999.999.999 × $100.000").rect();
        let importe = ventana.get_by_label("$99.999.999.999.900.000").rect();
        assert!(cuenta.right() < importe.left(), "{cuenta} {importe}");
    }

    #[test]
    fn el_cursor_no_parpadea() {
        // Sin `abrir`: el arnés de pruebas ya apaga el parpadeo por su cuenta.
        let ctx = Context::default();
        Calculadora::new(&ctx);
        for tema in [Theme::Light, Theme::Dark] {
            assert!(!ctx.style_of(tema).visuals.text_cursor.blink);
        }
    }

    #[test]
    fn limpiar_sin_nada_escrito_no_hace_nada() {
        let mut ventana = abrir();
        ventana.get_by_label("Limpiar").click();
        ventana.run();
        ventana.get_by_label("Limpiar");
        comprobar_total(&ventana, "$0");
    }

    #[test]
    fn limpiar_se_puede_deshacer() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $20.000", "7");
        escribir(&mut ventana, "Moneda de $50", "2");
        ventana.get_by_label("Limpiar").click();
        ventana.run();
        comprobar_total(&ventana, "$0");
        assert_eq!(enfocada(&ventana), Some("Billete de $100.000"));

        ventana.get_by_label("Deshacer").click();
        ventana.run();
        comprobar_total(&ventana, "$140.100");
        ventana.get_by_label("Limpiar");
    }

    #[test]
    fn limpiar_y_empezar_otra_cuenta_descarta_lo_anterior() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $20.000", "7");
        ventana.get_by_label("Limpiar").click();
        ventana.run();
        escribir(&mut ventana, "Moneda de $50", "1");
        for boton in ["Limpiar", "Deshacer"] {
            ventana.get_by_label(boton).click();
            ventana.run();
        }
        comprobar_total(&ventana, "$50");
    }

    #[test]
    fn limpiar_no_se_deshace_a_medias_con_ctrl_z() {
        let mut ventana = abrir();
        escribir(&mut ventana, "Billete de $100.000", "7");
        // egui guarda un paso de deshacer cuando el texto lleva un rato quieto.
        ventana.run_steps(20);
        escribir(&mut ventana, "Moneda de $50", "2");
        ventana.get_by_label("Limpiar").click();
        ventana.run();
        pulsar(&mut ventana, Modifiers::COMMAND, Key::Z);
        comprobar_total(&ventana, "$0");
        ventana.get_by_label("Deshacer").click();
        ventana.run();
        comprobar_total(&ventana, "$700.100");
    }

    #[test]
    fn limpiar_con_el_teclado() {
        for tecla in [Key::Enter, Key::Space] {
            let mut ventana = abrir();
            escribir(&mut ventana, "Billete de $100.000", "7");
            for (_, nombre) in DENOMINACIONES.into_iter().rev() {
                assert_eq!(enfocada(&ventana), Some(nombre));
                pulsar(&mut ventana, Modifiers::NONE, Key::Tab);
            }
            assert!(ventana.get_by_label("Limpiar").is_focused());
            pulsar(&mut ventana, Modifiers::NONE, tecla);
            comprobar_total(&ventana, "$0");
            assert_eq!(enfocada(&ventana), Some("Billete de $100.000"));

            // Desde el botón, Tab vuelve a la primera casilla.
            pulsar(&mut ventana, Modifiers::SHIFT, Key::Tab);
            assert!(ventana.get_by_label("Deshacer").is_focused());
            pulsar(&mut ventana, Modifiers::NONE, Key::Tab);
            assert_eq!(enfocada(&ventana), Some("Billete de $100.000"));
        }
    }
}
