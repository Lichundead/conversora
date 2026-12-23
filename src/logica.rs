//! Lógica de cálculo, independiente de la interfaz gráfica.

/// Tope de dígitos aceptados en una cantidad. Con él, el total de todas las
/// denominaciones cabe de sobra en un `u64`.
const LONGITUD_MAXIMA_CANTIDAD: usize = 12;

/// (valor en pesos, etiqueta): dato de dominio, no de interfaz.
pub const DENOMINACIONES: [(u64, &str); 11] = [
    (50, "Moneda de $50"),
    (100, "Moneda de $100"),
    (200, "Moneda de $200"),
    (500, "Moneda de $500"),
    (1000, "Billete/Moneda de $1.000"),
    (2000, "Billete de $2.000"),
    (5000, "Billete de $5.000"),
    (10000, "Billete de $10.000"),
    (20000, "Billete de $20.000"),
    (50000, "Billete de $50.000"),
    (100000, "Billete de $100.000"),
];

/// Indica si el texto es un entero no negativo que cabe en una casilla.
///
/// Los espacios alrededor se toleran: suelen venir de un pegado.
pub fn es_cantidad_valida(texto: &str) -> bool {
    let texto = texto.trim();
    (1..=LONGITUD_MAXIMA_CANTIDAD).contains(&texto.len())
        && texto.bytes().all(|b| b.is_ascii_digit())
}

/// Convierte el texto de una casilla en una cantidad.
///
/// Cualquier texto que no represente un entero no negativo válido (vacío, con
/// letras, negativo o absurdamente largo) se interpreta como 0.
pub fn parsear_cantidad(texto: &str) -> u64 {
    if es_cantidad_valida(texto) {
        texto.trim().parse().unwrap_or(0)
    } else {
        0
    }
}

/// Suma el aporte de cada par (valor de la denominación, texto de su casilla).
pub fn calcular_total<'a>(cantidades: impl IntoIterator<Item = (u64, &'a str)>) -> u64 {
    cantidades
        .into_iter()
        .map(|(valor, texto)| valor * parsear_cantidad(texto))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_valido() {
        assert_eq!(parsear_cantidad("7"), 7);
    }

    #[test]
    fn espacios_alrededor() {
        assert_eq!(parsear_cantidad("  12  "), 12);
    }

    #[test]
    fn vacio() {
        assert_eq!(parsear_cantidad(""), 0);
        assert_eq!(parsear_cantidad("   "), 0);
    }

    #[test]
    fn no_numerico() {
        for texto in ["abc", "1.5", "-3", "+3", "1 2"] {
            assert_eq!(parsear_cantidad(texto), 0, "{texto}");
        }
    }

    #[test]
    fn solo_digitos_ascii() {
        assert_eq!(parsear_cantidad("2²"), 0);
        assert_eq!(parsear_cantidad("٣"), 0);
    }

    #[test]
    fn cantidad_absurdamente_larga() {
        assert_eq!(parsear_cantidad(&"9".repeat(5000)), 0);
    }

    #[test]
    fn limite_de_longitud() {
        assert_eq!(parsear_cantidad("999999999999"), 999_999_999_999);
        assert_eq!(parsear_cantidad("9999999999999"), 0);
    }

    #[test]
    fn total_basico() {
        assert_eq!(calcular_total([(50, "2"), (100, "1"), (200, "0")]), 200);
    }

    #[test]
    fn total_entradas_vacias() {
        assert_eq!(calcular_total([(50, ""), (100, "")]), 0);
    }

    #[test]
    fn total_entrada_invalida_ignorada() {
        assert_eq!(calcular_total([(50, "abc"), (100, "2")]), 200);
    }

    #[test]
    fn total_cantidad_negativa_ignorada() {
        assert_eq!(calcular_total([(100, "-3")]), 0);
    }

    #[test]
    fn total_sin_casillas() {
        assert_eq!(calcular_total([]), 0);
    }

    #[test]
    fn total_billete_grande() {
        assert_eq!(calcular_total([(100_000, "5")]), 500_000);
    }

    #[test]
    fn total_todas_las_denominaciones() {
        let total = calcular_total(DENOMINACIONES.map(|(valor, _)| (valor, "1")));
        assert_eq!(total, 188_850);
    }

    #[test]
    fn total_maximo_exacto() {
        let total = calcular_total(DENOMINACIONES.map(|(valor, _)| (valor, "999999999999")));
        assert_eq!(total, 188_849_999_999_811_150);
    }
}
