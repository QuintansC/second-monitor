import time
import mss
import pyautogui
from src.encoder import screenshot_to_jpeg
from src.cursor import get_cursor_type


def list_monitors():
    """Retorna lista de monitores disponíveis."""
    with mss.mss() as sct:
        return [
            {"index": i, "width": m["width"], "height": m["height"]}
            for i, m in enumerate(sct.monitors)
            if i > 0
        ]


def generate_frames(monitor_index: int = 1, fps: int = 20, quality: int = 60, max_width: int = 0):
    """Generator que produz frames JPEG para MJPEG streaming."""
    interval = 1.0 / fps

    with mss.mss() as sct:
        monitors = sct.monitors
        if monitor_index >= len(monitors):
            monitor_index = 1
        monitor = monitors[monitor_index]
        monitor_rect = {
            "left": monitor["left"],
            "top": monitor["top"],
            "width": monitor["width"],
            "height": monitor["height"],
        }

        while True:
            start = time.monotonic()

            screenshot = sct.grab(monitor)
            cursor_pos = pyautogui.position()
            cursor_type = get_cursor_type()

            frame = screenshot_to_jpeg(
                screenshot,
                quality=quality,
                max_width=max_width,
                cursor_pos=(cursor_pos.x, cursor_pos.y),
                monitor_rect=monitor_rect,
                cursor_type=cursor_type,
            )

            yield (
                b"--frame\r\n"
                b"Content-Type: image/jpeg\r\n"
                b"Content-Length: " + str(len(frame)).encode() + b"\r\n"
                b"\r\n" + frame + b"\r\n"
            )

            elapsed = time.monotonic() - start
            sleep_time = interval - elapsed
            if sleep_time > 0:
                time.sleep(sleep_time)
