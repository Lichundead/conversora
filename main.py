import customtkinter as ctk

from calculadora_dinero.gui import CalculadoraDineroCOP


def main():
    root = ctk.CTk()
    CalculadoraDineroCOP(root)
    root.mainloop()


if __name__ == "__main__":
    main()
