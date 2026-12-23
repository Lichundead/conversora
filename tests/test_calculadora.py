import unittest

from calculadora_dinero import logica


class TestParsearCantidad(unittest.TestCase):

    def test_texto_valido(self):
        self.assertEqual(logica.parsear_cantidad("7"), 7)

    def test_espacios_alrededor(self):
        self.assertEqual(logica.parsear_cantidad("  12  "), 12)

    def test_vacio(self):
        self.assertEqual(logica.parsear_cantidad(""), 0)
        self.assertEqual(logica.parsear_cantidad("   "), 0)

    def test_no_numerico(self):
        self.assertEqual(logica.parsear_cantidad("abc"), 0)
        self.assertEqual(logica.parsear_cantidad("1.5"), 0)
        self.assertEqual(logica.parsear_cantidad("-3"), 0)

    def test_superindice_no_cuenta(self):
        # isdigit() aceptaría '²' pero int() lo rechaza; isdecimal() no.
        self.assertEqual(logica.parsear_cantidad("2²"), 0)

    def test_cantidad_absurdamente_larga(self):
        # int() rechaza cadenas de más de 4300 dígitos desde Python 3.11.
        self.assertEqual(logica.parsear_cantidad("9" * 5000), 0)

    def test_limite_de_longitud(self):
        justo = "9" * logica.LONGITUD_MAXIMA_CANTIDAD
        pasado = "9" * (logica.LONGITUD_MAXIMA_CANTIDAD + 1)
        self.assertEqual(logica.parsear_cantidad(justo), int(justo))
        self.assertEqual(logica.parsear_cantidad(pasado), 0)


class TestCalcularTotal(unittest.TestCase):

    def test_basico(self):
        self.assertEqual(logica.calcular_total({50: "2", 100: "1", 200: "0"}), 200)

    def test_entradas_vacias(self):
        self.assertEqual(logica.calcular_total({50: "", 100: ""}), 0)

    def test_entrada_invalida_ignorada(self):
        self.assertEqual(logica.calcular_total({50: "abc", 100: "2"}), 200)

    def test_cantidad_negativa_ignorada(self):
        # El validate de la GUI bloquea negativos, pero logica también los trata como 0.
        self.assertEqual(logica.calcular_total({100: "-3"}), 0)

    def test_diccionario_vacio(self):
        self.assertEqual(logica.calcular_total({}), 0)

    def test_billete_grande(self):
        self.assertEqual(logica.calcular_total({100000: "5"}), 500000)

    def test_todas_las_denominaciones(self):
        cantidades = {valor: "1" for valor, _nombre in logica.DENOMINACIONES}
        self.assertEqual(logica.calcular_total(cantidades), sum(cantidades))


if __name__ == '__main__':
    unittest.main()
