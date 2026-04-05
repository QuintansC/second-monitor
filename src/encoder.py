import numpy as np
import cv2


# Cursor em formato de seta (pontos do polígono)
_CURSOR_ARROW = np.array([(0, 0), (0, 16), (4, 12), (7, 18), (9, 17), (6, 11), (11, 11)], dtype=np.int32)


def _draw_cursor(frame: np.ndarray, cx: int, cy: int):
    """Desenha um cursor de seta na posição (cx, cy)."""
    h, w = frame.shape[:2]
    scale = max(1, w // 800)
    points = _CURSOR_ARROW * scale + np.array([cx, cy])

    # Sombra
    shadow = points + scale
    cv2.fillPoly(frame, [shadow], (0, 0, 0))
    # Cursor branco com borda preta
    cv2.fillPoly(frame, [points], (255, 255, 255))
    cv2.polylines(frame, [points], isClosed=True, color=(0, 0, 0), thickness=1)


def screenshot_to_jpeg(screenshot, quality: int = 60, max_width: int = 0,
                       cursor_pos: tuple = None, monitor_rect: dict = None) -> bytes:
    """Converte screenshot mss em bytes JPEG via OpenCV (rápido)."""
    # mss retorna BGRA — converter pra numpy array direto sem Pillow
    # Usa BGRA do mss e converte pra BGR (formato nativo do OpenCV)
    frame = np.frombuffer(screenshot.bgra, dtype=np.uint8).reshape(
        screenshot.height, screenshot.width, 4
    )
    frame = cv2.cvtColor(frame, cv2.COLOR_BGRA2BGR)

    # Desenha cursor se estiver dentro do monitor
    if cursor_pos and monitor_rect:
        mx, my = cursor_pos
        left = monitor_rect["left"]
        top = monitor_rect["top"]
        w = monitor_rect["width"]
        h = monitor_rect["height"]

        if left <= mx < left + w and top <= my < top + h:
            _draw_cursor(frame, mx - left, my - top)

    # Redimensiona se necessário
    if max_width and frame.shape[1] > max_width:
        ratio = max_width / frame.shape[1]
        new_size = (max_width, int(frame.shape[0] * ratio))
        frame = cv2.resize(frame, new_size, interpolation=cv2.INTER_AREA)

    # Encoda JPEG — cv2 usa libjpeg-turbo, muito mais rápido que Pillow
    encode_params = [cv2.IMWRITE_JPEG_QUALITY, quality]
    _, buf = cv2.imencode(".jpg", frame, encode_params)
    return buf.tobytes()
