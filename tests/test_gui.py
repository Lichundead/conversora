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
        import customtkinter as ctk

        from calculadora_dinero.gui import CalculadoraDineroCOP

        self.root = ctk.CTk()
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
        self.assertEqual(self._total_en_pantalla(), "$0")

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
        self.assertEqual(self._total_en_pantalla(), "$30.000")

    def test_varias_casillas_se_suman(self):
        self._escribir(10000, "2")
        self._escribir(500, "4")
        self.assertEqual(self._total_en_pantalla(), "$22.000")

    def test_corregir_una_casilla_no_acumula(self):
        self._escribir(1000, "5")
        self._escribir(1000, "50")
        self._escribir(1000, "5")
        self.assertEqual(self._total_en_pantalla(), "$5.000")

    def test_borrar_vuelve_a_cero(self):
        self._escribir(20000, "7")
        self._escribir(20000, "")
        self.assertEqual(self._total_en_pantalla(), "$0")

    def test_total_enorme_no_pierde_precision(self):
        # Por encima de 2**53 un formato de float redondearía los últimos pesos.
        self._escribir(100000, "9" * 12)
        self._escribir(50, "1")
        self.assertEqual(self._total_en_pantalla(), "$99.999.999.999.900.050")

    def _recibo(self):
        """Las líneas visibles del recibo, de arriba abajo."""
        return [
            tuple(etiqueta.cget("text") for etiqueta in etiquetas)
            for etiquetas in self.app.lineas.values()
            if etiquetas[0].winfo_manager()
        ]

    def test_recibo_muestra_solo_lo_contado(self):
        self.assertEqual(self._recibo(), [])
        self.assertTrue(self.app.aviso_label.winfo_manager())
        self._escribir(50, "1200")
        self._escribir(50000, "23")
        self._escribir(200, "0")
        self.assertEqual(
            self._recibo(), [("23 × $50.000", "$1.150.000"), ("1.200 × $50", "$60.000")]
        )
        self.assertFalse(self.app.aviso_label.winfo_manager())
        self._escribir(50000, "")
        self.assertEqual(self._recibo(), [("1.200 × $50", "$60.000")])

    def test_la_ventana_no_crece_al_llenar_el_recibo(self):
        self.root.deiconify()
        self.root.update()
        antes = self.root.winfo_width(), self.root.winfo_height()
        for valor in self.app.entries:
            self._escribir(valor, "9999")
        self.root.update()
        self.assertEqual((self.root.winfo_width(), self.root.winfo_height()), antes)

    def test_enter_y_flechas_recorren_las_casillas_en_circulo(self):
        self.root.deiconify()
        self.root.update()
        casillas = self.app.casillas

        def pulsar(casilla, tecla):
            interior = casilla.winfo_children()[-1]
            interior.focus_force()
            self.root.update()
            interior.event_generate(tecla)
            self.root.update()
            return self.root.nametowidget(self.root.focus_get().winfo_parent())

        self.assertIs(pulsar(casillas[0], "<Return>"), casillas[1])
        self.assertIs(pulsar(casillas[1], "<Up>"), casillas[0])
        # Desde la última se vuelve a la primera: otro Enter no debe limpiar.
        self.assertIs(pulsar(casillas[-1], "<Return>"), casillas[0])

    def test_tab_recorre_las_casillas_y_limpiar(self):
        self.root.deiconify()
        self.root.update()
        inicio = widget = self.app.casillas[0].winfo_children()[-1]
        paradas = []
        while not paradas or widget is not inicio:
            paradas.append(widget.winfo_parent())
            widget = widget.tk_focusNext()
        self.assertEqual(len(paradas), len(self.app.entries) + 1)
        self.assertEqual(self.root.nametowidget(paradas[-1]).cget("text"), "Limpiar")

    def test_limpiar_se_puede_deshacer(self):
        boton = self.app.boton_limpiar
        boton.invoke()  # Sin nada escrito no hace nada.
        self.assertEqual(boton.cget("text"), "Limpiar")

        self._escribir(20000, "7")
        self._escribir(50, "2")
        boton.invoke()
        self.assertEqual(self._total_en_pantalla(), "$0")
        self.assertEqual(boton.cget("text"), "Deshacer")
        boton.invoke()
        self.assertEqual(self._total_en_pantalla(), "$140.100")
        self.assertEqual(boton.cget("text"), "Limpiar")

    def test_empezar_otra_cuenta_descarta_deshacer(self):
        self._escribir(20000, "7")
        self.app.boton_limpiar.invoke()
        self._escribir(50, "1")
        self.assertEqual(self.app.boton_limpiar.cget("text"), "Limpiar")
        self.app.boton_limpiar.invoke()
        self.app.boton_limpiar.invoke()
        self.assertEqual(self._total_en_pantalla(), "$50")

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
