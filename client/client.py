import socket
import sys
import traceback

import numpy as np
import sounddevice as sd
from PyQt6 import uic
from PyQt6.QtCore import QTimer, pyqtSignal
from PyQt6.QtWidgets import QApplication, QMainWindow


HOST = "127.0.0.1"
PORT = 4321
SAMPLE_RATE = 44100


class App(QMainWindow):
    got = pyqtSignal(object)
    failed = pyqtSignal(str)

    def __init__(self):
        super().__init__()
        uic.loadUi("mainwindow.ui", self)

        self.sock = None
        self.stream = None
        self.last = None
        self.playing = False

        self.got.connect(self.on_result)
        self.failed.connect(self.on_error)
        self.send.clicked.connect(self.on_send)
        self.play.clicked.connect(self.on_play)

    def exchange(self, cmd, mode, root, bpm, alpha, seed, length):
        print("EXCHANGE START", cmd, mode, root, bpm, alpha, seed, length, flush=True)

        if self.sock is None:
            self.sock = socket.create_connection((HOST, PORT), timeout=10)
            self.stream = self.sock.makefile("rb")
            print("CONNECTED", flush=True)

        body = cmd.encode()
        req = f"T|{mode}|{root}|{bpm}|{alpha}|{seed}|{length}|{len(body)}|".encode() + body
        self.sock.sendall(len(req).to_bytes(4, "big") + req)
        print("SENT", len(req), flush=True)

        head = self.stream.read(4)
        print("HEAD", head, "len", len(head), flush=True)
        size = int.from_bytes(head, "big")
        print("SIZE", size, flush=True)

        raw = self.stream.read(size).decode()
        print("RAW", repr(raw), flush=True)

        parts = raw.split("|", 8)
        if len(parts) != 9:
            raise ValueError(f"Malformed response: {raw[:100]!r}")

        kind, _, _, _, _, _, _, count, body = parts
        if kind == "T":
            return {"type": "text", "text": body}

        samples = np.clip(np.array(body.split(), dtype=np.float32), -1.0, 1.0)
        return {"type": "audio", "samples": samples, "count": int(count)}

    def on_send(self):
        self.send.setEnabled(False)
        self.play.setEnabled(False)
        self.log.setPlainText("Waiting")

        command = self.command.currentText()
        mode = {"Major": "J", "Minor": "N"}.get(self.mode.currentText(), "J")
        root  = self.root.value()
        bpm = self.bpm.value()
        alpha = self.alpha.value()
        seed = self.seed.value()
        length = self.length.value()

        try:
            data = self.exchange(command, mode, root, bpm, alpha, seed, length)
            self.got.emit(data)
        except Exception as e:
            traceback.print_exc()
            self._close()
            self.failed.emit(str(e))

    def on_result(self, data):
        if data["type"] == "text":
            self.log.setPlainText(data["text"])
            self.last = None
            self.play.setEnabled(False)
            self.play.setText("Play")
        else:
            self.last = data["samples"]
            self.log.setPlainText(f"Received {data['count']} samples")
            self.play.setEnabled(True)
            self.start_playback()
        self.send.setEnabled(True)

    def on_error(self, msg):
        self.log.setPlainText(f"Error: {msg}")
        self.send.setEnabled(True)
        self.play.setEnabled(self.last is not None)

    def on_play(self):
        if self.playing:
            sd.stop()
            self.playing = False
            self.play.setText("Play")
        elif self.last is not None:
            self.start_playback()

    def start_playback(self):
        sd.stop()
        sd.play(self.last, SAMPLE_RATE)
        self.playing = True
        self.play.setText("Stop")
        QTimer.singleShot(100, self.watch)

    def watch(self):
        if self.playing and not sd.get_stream().active:
            self.playing = False
            self.play.setText("Play")
        elif self.playing:
            QTimer.singleShot(100, self.watch)

    def _close(self):
        if self.stream:
            try:
                self.stream.close()
            finally:
                self.stream = None
        if self.sock:
            try:
                self.sock.close()
            finally:
                self.sock = None

    def closeEvent(self, event):
        sd.stop()
        self._close()
        super().closeEvent(event)


if __name__ == "__main__":
    app = QApplication(sys.argv)
    win = App()
    win.show()
    sys.exit(app.exec())
