"""Pruebas de humo de la interfaz.

Necesitan tkinter y un display; se saltan solas si falta alguno (por eso en
CI se ejecutan bajo xvfb en Linux).
"""

import unittest

try:
    import tkinter as tk
except ImportError:  # pragma: no cover - depende del entorno
    tk = None


def _hay_display():
    if tk is None:
        return False
    try:
        raiz = tk.Tk()
    except Exception:
        return False
    # Sin esto, Tk 9.0 en macOS se cae al procesar eventos en la siguiente ventana.
    raiz.update_idletasks()
    raiz.destroy()
    return True


@unittest.skipUnless(_hay_display(), "requiere tkinter y un display")
class TestCalculadoraDineroCOP(unittest.TestCase):

    def setUp(self):
        from calculadora_dinero.gui import CalculadoraDineroCOP

        self.root = tk.Tk()
        self.root.withdraw()
        self.app = CalculadoraDineroCOP(self.root)

    def tearDown(self):
        self.root.destroy()

    def _escribir(self, valor, texto):
        self.app.entries[valor].set(texto)

    def _total_en_pantalla(self):
        return self.app.resultado_label.cget('text')

    def _comprobar_total_entero(self):
        self.root.update()
        total = self.app.resultado_label
        # Tk conserva el alto de un widget que ha ocultado: hay que mirar ambos.
        self.assertTrue(total.winfo_ismapped())
        self.assertGreaterEqual(total.winfo_height(), total.winfo_reqheight())

    def test_arranca_en_cero(self):
        self.assertEqual(self._total_en_pantalla(), "TOTAL: $0 COP")

    def test_el_total_se_ve_entero_al_abrir(self):
        self.root.deiconify()
        self._comprobar_total_entero()

    def test_el_total_no_se_corta_si_falta_alto(self):
        # Una pantalla baja recorta la ventana aunque pida más alto.
        self.root.deiconify()
        self.root.minsize(1, 1)
        self.root.geometry("400x400")
        self._comprobar_total_entero()

    def test_una_casilla_actualiza_el_total(self):
        self._escribir(10000, "3")
        self.assertEqual(self._total_en_pantalla(), "TOTAL: $30.000 COP")

    def test_varias_casillas_se_suman(self):
        self._escribir(10000, "2")
        self._escribir(500, "4")
        self.assertEqual(self._total_en_pantalla(), "TOTAL: $22.000 COP")

    def test_corregir_una_casilla_no_acumula(self):
        self._escribir(1000, "5")
        self._escribir(1000, "50")
        self._escribir(1000, "5")
        self.assertEqual(self._total_en_pantalla(), "TOTAL: $5.000 COP")

    def test_borrar_vuelve_a_cero(self):
        self._escribir(20000, "7")
        self._escribir(20000, "")
        self.assertEqual(self._total_en_pantalla(), "TOTAL: $0 COP")

    def test_total_enorme_no_pierde_precision(self):
        # Por encima de 2**53 un formato de float redondearía los últimos pesos.
        self._escribir(100000, "9" * 12)
        self._escribir(50, "1")
        self.assertEqual(self._total_en_pantalla(), "TOTAL: $99.999.999.999.900.050 COP")

    def test_validador_tolera_espacios(self):
        self.assertTrue(self.app._validate_input(" 12 "))
        self.assertTrue(self.app._validate_input("  "))

    def test_validador_rechaza_lo_que_no_sea_digito(self):
        self.assertTrue(self.app._validate_input(""))
        self.assertTrue(self.app._validate_input("123"))
        self.assertFalse(self.app._validate_input("abc"))
        self.assertFalse(self.app._validate_input("-1"))
        self.assertFalse(self.app._validate_input("2²"))
        self.assertFalse(self.app._validate_input("9" * 99))

    def test_se_crean_todas_las_casillas(self):
        from calculadora_dinero import logica

        self.assertEqual(len(self.app.entries), len(logica.DENOMINACIONES))


if __name__ == '__main__':
    unittest.main()
