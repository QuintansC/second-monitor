import numpy as np
import cv2

from src.cursor import draw_cursor


def screenshot_to_jpeg(screenshot, quality: int = 60, max_width: int = 0,
                       cursor_pos: tuple = None, monitor_rect: dict = None,
                       cursor_type: str = "arrow") -> bytes:
    """Converte screenshot mss em bytes JPEG via OpenCV (rápido)."""
    frame = np.frombuffer(screenshot.bgra, dtype=np.uint8).reshape(
        screenshot.height, screenshot.width, 4
    )
    frame = cv2.cvtColor(frame, cv2.COLOR_BGRA2BGR)

    # Desenha cursor real se estiver dentro do monitor
    if cursor_pos and monitor_rect:
        mx, my = cursor_pos
        left = monitor_rect["left"]
        top = monitor_rect["top"]
        w = monitor_rect["width"]
        h = monitor_rect["height"]

        if left <= mx < left + w and top <= my < top + h:
            draw_cursor(frame, mx - left, my - top, cursor_type)

    # Redimensiona se necessário
    if max_width and frame.shape[1] > max_width:
        ratio = max_width / frame.shape[1]
        new_size = (max_width, int(frame.shape[0] * ratio))
        frame = cv2.resize(frame, new_size, interpolation=cv2.INTER_AREA)

    encode_params = [cv2.IMWRITE_JPEG_QUALITY, quality]
    _, buf = cv2.imencode(".jpg", frame, encode_params)
    return buf.tobytes()
