import socket
import sys
import threading

from PyQt6 import uic
from PyQt6.QtWidgets import QApplication, QMainWindow

HOST = "127.0.0.1"
PORT = 4321
SAMPLE_RATE = 44100


class App(QMainWindow):
    def __init__(self):
        super().__init__()
        uic.loadUi("mainwindow.ui", self)

        self.sock = None
        self.lock = threading.Lock()


if __name__ == "__main__":
    app = QApplication(sys.argv)
    win = App()
    win.show()
    sys.exit(app.exec())
