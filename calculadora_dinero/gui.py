import sys
import tkinter as tk
from pathlib import Path

import customtkinter as ctk

from . import logica

# Los pares son (modo claro, modo oscuro): CustomTkinter elige según el sistema.
FONDO = ("#FFFFFF", "#1A1F1D")
FILA_ACTIVA = ("#E3F0E8", "#24382D")
TEXTO = ("#16201B", "#F0F4F2")
TEXTO_SUAVE = ("#56635C", "#A3ADA8")
LINEA = ("#DCE2DF", "#303834")
BORDE = ("#7C8782", "#7D8883")
ACENTO = ("#14532D", "#6FCB93")
MESA = ("#DDE3DF", "#0F1311")
PAPEL = ("#FFFFFF", "#262D2A")


def en_pesos(cantidad):
    return f"{cantidad:,}".replace(",", ".")


class CalculadoraDineroCOP:
    """Planilla para escribir las cantidades y recibo que las va sumando."""

    def __init__(self, root):
        self.root = root

        # valor_denominacion -> StringVar
        self.entries = {}
        # En el orden en que se recorren con el teclado.
        self.casillas = []
        # valor_denominacion -> (texto izquierdo, texto derecho) en el recibo
        self.lineas = {}
        # Cantidades que «Deshacer» devolvería, o None.
        self._borrado = None

        self.root.title("Calculadora de Dinero COP")
        self.root.configure(fg_color=FONDO)
        self._poner_icono()

        self._validate_cmd = self.root.register(self._validate_input)
        self.root.grid_rowconfigure(0, weight=1)
        self.root.grid_columnconfigure(0, weight=1)
        self._crear_planilla()
        self._crear_recibo()

        # Se mide con el recibo lleno, para que la ventana no crezca al contar.
        # wm_minsize y no minsize: CustomTkinter volvería a escalar estas
        # medidas, que ya vienen en píxeles de pantalla.
        self.root.update_idletasks()
        self.root.wm_minsize(self.root.winfo_reqwidth(), self.root.winfo_reqheight())
        self._mostrar_recibo()
        self.casillas[0].focus()

    def _poner_icono(self):
        carpeta = Path(__file__).parent
        if sys.platform == "win32":
            self.root.iconbitmap(carpeta / "icono.ico")
        else:
            self.root.iconphoto(True, tk.PhotoImage(master=self.root, file=carpeta / "icono.png"))

    def _validate_input(self, P):
        # Solo espacios también vale: si no, no se podría borrar el 12 de " 12 ".
        return not P.strip() or logica.es_cantidad_valida(P)

    def _crear_planilla(self):
        planilla = ctk.CTkFrame(self.root, fg_color=FONDO, corner_radius=0)
        planilla.grid(row=0, column=0, padx=28, pady=24, sticky="n")

        # De mayor a menor, que es como se cuenta el efectivo.
        denominaciones = logica.DENOMINACIONES[::-1]
        billetes = [d for d in denominaciones if d[1].startswith("Billete de")]
        monedas = [d for d in denominaciones if d not in billetes]
        self._crear_grupo(planilla, "Billetes", billetes).grid(row=0, column=0, sticky="n")
        self._crear_grupo(planilla, "Monedas", monedas).grid(
            row=0, column=1, padx=(32, 0), sticky="n"
        )

        self.boton_limpiar = ctk.CTkButton(
            planilla, text="Limpiar", command=self._limpiar, width=104, height=38,
            fg_color=FONDO, hover_color=FILA_ACTIVA, text_color=ACENTO,
            border_width=2, border_color=BORDE, font=ctk.CTkFont(size=15, weight="bold"),
        )
        # En el hueco que deja la columna de monedas, que tiene una fila menos.
        self.boton_limpiar.grid(row=0, column=1, pady=(0, 9), sticky="se")
        # CustomTkinter no atiende el teclado en sus botones. Con estas teclas
        # enlazadas, Tk ya incluye el botón en el recorrido de Tab.
        for tecla in ("<Return>", "<space>"):
            self.boton_limpiar.bind(tecla, lambda _evento: self._limpiar())
        self._marcar_foco(self.boton_limpiar)

    def _crear_grupo(self, planilla, titulo, denominaciones):
        grupo = ctk.CTkFrame(planilla, fg_color=FONDO, corner_radius=0)
        ctk.CTkLabel(
            grupo, text=titulo, text_color=TEXTO, font=ctk.CTkFont(size=17, weight="bold")
        ).pack(anchor="w", padx=8, pady=(0, 8))
        ctk.CTkFrame(grupo, height=2, fg_color=TEXTO, corner_radius=0).pack(fill="x")
        for valor, nombre in denominaciones:
            self._crear_fila(grupo, valor, nombre)
            ctk.CTkFrame(grupo, height=1, fg_color=LINEA, corner_radius=0).pack(fill="x")
        return grupo

    def _crear_fila(self, grupo, valor, nombre):
        fila = ctk.CTkFrame(grupo, fg_color=FONDO, corner_radius=0)
        fila.pack(fill="x")
        fila.grid_rowconfigure((0, 1), weight=1)

        # La de $1.000 existe en billete y en moneda: es la única que lo aclara.
        tipo = nombre.partition(" de ")[0]
        doble = "/" in tipo
        ctk.CTkLabel(
            fila, text=f"${en_pesos(valor)}", text_color=TEXTO, width=104, height=20, anchor="e",
            font=ctk.CTkFont(size=17, weight="bold"),
        ).grid(row=0, column=0, rowspan=1 if doble else 2, sticky="s" if doble else "")
        if doble:
            ctk.CTkLabel(
                fila, text=tipo.replace("/", " o ").lower(), text_color=TEXTO_SUAVE, height=14,
                font=ctk.CTkFont(size=12),
            ).grid(row=1, column=0, sticky="ne")
        ctk.CTkLabel(
            fila, text="×", text_color=TEXTO_SUAVE, font=ctk.CTkFont(size=16)
        ).grid(row=0, column=1, rowspan=2, padx=10)

        variable = tk.StringVar(master=self.root, value="")
        casilla = ctk.CTkEntry(
            fila, width=80, height=38, corner_radius=4, justify="center",
            font=ctk.CTkFont(size=17, weight="bold"),
            text_color=TEXTO, fg_color=FONDO, border_color=BORDE,
            textvariable=variable, validate="key", validatecommand=(self._validate_cmd, "%P"),
        )
        casilla.grid(row=0, column=2, rowspan=2, padx=(0, 8), pady=9)
        self._marcar_foco(casilla, fila)

        posicion = len(self.casillas)
        for tecla, paso in (("<Return>", 1), ("<Down>", 1), ("<Up>", -1)):
            casilla.bind(tecla, lambda _evento, destino=posicion + paso: self._ir_a(destino))
        self.casillas.append(casilla)

        # Un trace sobre la variable cubre teclado, pegado con el ratón y
        # cambios programáticos; <KeyRelease> solo cubría el teclado.
        variable.trace_add("write", lambda *_args: self._mostrar_recibo())
        self.entries[valor] = variable

    def _ir_a(self, posicion):
        casilla = self.casillas[posicion % len(self.casillas)]
        casilla.focus()
        casilla.select_range(0, "end")

    def _marcar_foco(self, widget, fila=None):
        def marcar(borde, fondo):
            widget.configure(border_color=borde)
            if fila:
                fila.configure(fg_color=fondo)

        widget.bind("<FocusIn>", lambda _evento: marcar(ACENTO, FILA_ACTIVA))
        widget.bind("<FocusOut>", lambda _evento: marcar(BORDE, FONDO))

    def _crear_recibo(self):
        mesa = ctk.CTkFrame(self.root, fg_color=MESA, corner_radius=0)
        mesa.grid(row=0, column=1, sticky="ns")
        mesa.grid_rowconfigure(0, weight=1)
        # El marco da el margen: CustomTkinter lo escala, y a un Canvas de Tk no.
        recibo = ctk.CTkFrame(mesa, fg_color=MESA, corner_radius=0)
        recibo.grid(row=0, column=0, padx=24, pady=24, sticky="ns")
        recibo.grid_rowconfigure(0, weight=1)
        papel = ctk.CTkFrame(recibo, fg_color=PAPEL, bg_color=PAPEL, corner_radius=0)
        papel.grid(row=0, column=0, sticky="nsew")
        papel.grid_columnconfigure(0, weight=1)
        # Solo la lista tiene peso: si falta alto se recorta ella, nunca el total.
        papel.grid_rowconfigure(0, weight=1)

        lista = ctk.CTkFrame(papel, fg_color=PAPEL, corner_radius=0)
        lista.grid(row=0, column=0, padx=18, pady=(14, 6), sticky="new")
        lista.grid_columnconfigure(1, weight=1)
        for fila, valor in enumerate(self.entries):
            self.lineas[valor] = tuple(
                ctk.CTkLabel(lista, text="", height=25, text_color=TEXTO, font=ctk.CTkFont(size=15))
                for _lado in range(2)
            )
            self._poner_linea(fila, valor)
        self.aviso_label = ctk.CTkLabel(
            lista, text="Escribe cuántos tienes de cada uno\ny aquí verás la cuenta.",
            justify="left", text_color=TEXTO_SUAVE, font=ctk.CTkFont(size=15),
        )

        # Esta raya fija el ancho del recibo.
        ctk.CTkFrame(papel, width=276, height=2, fg_color=TEXTO, corner_radius=0).grid(
            row=1, column=0, padx=18, sticky="ew"
        )
        ctk.CTkLabel(
            papel, text="Total", text_color=TEXTO_SUAVE, height=20,
            font=ctk.CTkFont(size=15, weight="bold"),
        ).grid(row=2, column=0, padx=18, pady=(10, 0), sticky="w")
        self._fuente_total = ctk.CTkFont(weight="bold")
        self.resultado_label = ctk.CTkLabel(
            papel, text="", text_color=ACENTO, height=50, font=self._fuente_total
        )
        self.resultado_label.grid(row=3, column=0, padx=18, pady=(0, 8), sticky="e")

        self.borde_papel = tk.Canvas(recibo, height=8, width=1, highlightthickness=0)
        self.borde_papel.grid(row=1, column=0, sticky="ew")
        self.borde_papel.bind("<Configure>", self._dibujar_borde)
        # Un Canvas de Tk no cambia solo al pasar el sistema a modo oscuro.
        ctk.AppearanceModeTracker.add(self._dibujar_borde, self.root)

    def _dibujar_borde(self, _evento=None):
        """Borde dentado de papel cortado, al pie del recibo."""
        modo = ctk.AppearanceModeTracker.get_mode()
        ancho, alto = self.borde_papel.winfo_width(), self.borde_papel.winfo_height()
        dientes = max(1, ancho // (2 * alto))
        # Empieza un píxel por encima para que no se note la unión con el papel.
        puntos = [
            (ancho * i / (2 * dientes), alto if i % 2 else -1) for i in range(2 * dientes + 1)
        ]
        self.borde_papel.configure(bg=MESA[modo])
        self.borde_papel.delete("all")
        self.borde_papel.create_polygon(puntos, fill=PAPEL[modo], outline=PAPEL[modo])

    def _poner_linea(self, fila, valor):
        izquierda, derecha = self.lineas[valor]
        izquierda.grid(row=fila, column=0, sticky="w")
        derecha.grid(row=fila, column=1, padx=(16, 0), sticky="e")

    def _limpiar(self):
        cantidades = {valor: variable.get() for valor, variable in self.entries.items()}
        if any(cantidades.values()):
            nuevas, borrado = dict.fromkeys(cantidades, ""), cantidades
        elif self._borrado:
            nuevas, borrado = self._borrado, None
        else:
            return
        for valor, texto in nuevas.items():
            self.entries[valor].set(texto)
        self._borrado = borrado
        self._mostrar_recibo()
        if borrado:
            self.casillas[0].focus()

    def _mostrar_recibo(self):
        cantidades = {valor: variable.get() for valor, variable in self.entries.items()}
        if any(cantidades.values()):
            self._borrado = None
        self.boton_limpiar.configure(text="Deshacer" if self._borrado else "Limpiar")

        for fila, (valor, etiquetas) in enumerate(self.lineas.items()):
            cantidad = logica.parsear_cantidad(cantidades[valor])
            if cantidad:
                etiquetas[0].configure(text=f"{en_pesos(cantidad)} × ${en_pesos(valor)}")
                etiquetas[1].configure(text=f"${en_pesos(cantidad * valor)}")
                self._poner_linea(fila, valor)
            else:
                for etiqueta in etiquetas:
                    etiqueta.grid_forget()

        total = logica.calcular_total(cantidades)
        if total:
            self.aviso_label.grid_forget()
        else:
            self.aviso_label.grid(row=0, column=0, columnspan=2, sticky="w")
        texto = f"${en_pesos(total)}"
        # Más pequeño si es muy largo, para que quepa en el ancho del papel.
        self._fuente_total.configure(size=min(46, 480 // len(texto)))
        self.resultado_label.configure(text=texto)
