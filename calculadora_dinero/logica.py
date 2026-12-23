"""Lógica de cálculo, independiente de la interfaz gráfica."""

# Tope de dígitos aceptados en una cantidad. Evita que un pegado accidental
# de miles de caracteres llegue a int(), que a partir de Python 3.11 rechaza
# enteros de más de 4300 dígitos con ValueError.
LONGITUD_MAXIMA_CANTIDAD = 12


# (valor en pesos, etiqueta) — dato de dominio, no de interfaz.
DENOMINACIONES = [
    (50,     "Moneda de $50"),
    (100,    "Moneda de $100"),
    (200,    "Moneda de $200"),
    (500,    "Moneda de $500"),
    (1000,   "Billete/Moneda de $1.000"),
    (2000,   "Billete de $2.000"),
    (5000,   "Billete de $5.000"),
    (10000,  "Billete de $10.000"),
    (20000,  "Billete de $20.000"),
    (50000,  "Billete de $50.000"),
    (100000, "Billete de $100.000"),
]


def es_cantidad_valida(texto):
    """Indica si el texto es un entero no negativo que cabe en una casilla.

    Los espacios alrededor se toleran: suelen venir de un pegado.
    """
    texto = texto.strip()
    return texto.isdecimal() and len(texto) <= LONGITUD_MAXIMA_CANTIDAD


def parsear_cantidad(texto):
    """Convierte el texto de una casilla en una cantidad entera no negativa.

    Cualquier texto que no represente un entero positivo válido (vacío, con
    letras, negativo o absurdamente largo) se interpreta como 0. Nunca lanza.
    """
    return int(texto.strip()) if es_cantidad_valida(texto) else 0


def calcular_total(cantidades):
    """Suma el aporte de todas las denominaciones.

    `cantidades` es un mapa {valor_denominacion: texto}.
    """
    return sum(valor * parsear_cantidad(texto) for valor, texto in cantidades.items())
