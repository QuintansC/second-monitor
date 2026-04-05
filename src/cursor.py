"""Detecta o tipo de cursor atual do Windows e desenha no frame."""
import sys
import numpy as np
import cv2

# ── Detecção do tipo de cursor (Windows) ─────────────────────────────────────
_cursor_type_fn = None

if sys.platform == "win32":
    import ctypes
    import ctypes.wintypes as wt

    class _CURSORINFO(ctypes.Structure):
        _fields_ = [
            ("cbSize", ctypes.c_uint),
            ("flags", ctypes.c_uint),
            ("hCursor", ctypes.c_void_p),
            ("ptScreenPos", wt.POINT),
        ]

    _user32 = ctypes.windll.user32

    # Mapeia handles dos cursores padrão → nomes
    _STANDARD_CURSORS = {}
    for _name, _idc in [
        ("arrow", 32512), ("ibeam", 32513), ("wait", 32514),
        ("cross", 32515), ("sizeNWSE", 32642), ("sizeNESW", 32643),
        ("sizeWE", 32644), ("sizeNS", 32645), ("sizeAll", 32646),
        ("no", 32648), ("hand", 32649), ("appstarting", 32650),
    ]:
        h = _user32.LoadCursorW(0, _idc)
        if h:
            _STANDARD_CURSORS[h] = _name

    def _get_cursor_type_win():
        ci = _CURSORINFO()
        ci.cbSize = ctypes.sizeof(ci)
        _user32.GetCursorInfo(ctypes.byref(ci))
        return _STANDARD_CURSORS.get(ci.hCursor, "arrow")

    _cursor_type_fn = _get_cursor_type_win


def get_cursor_type() -> str:
    if _cursor_type_fn:
        return _cursor_type_fn()
    return "arrow"


# ── Desenho dos cursores ─────────────────────────────────────────────────────

def draw_cursor(frame: np.ndarray, cx: int, cy: int, cursor_type: str = "arrow"):
    """Desenha o cursor apropriado no frame."""
    h, w = frame.shape[:2]
    s = max(1, w // 800)  # escala proporcional à resolução

    if cursor_type == "hand":
        _draw_hand(frame, cx, cy, s)
    elif cursor_type == "ibeam":
        _draw_ibeam(frame, cx, cy, s)
    elif cursor_type == "sizeWE":
        _draw_resize_h(frame, cx, cy, s)
    elif cursor_type == "sizeNS":
        _draw_resize_v(frame, cx, cy, s)
    elif cursor_type in ("sizeNWSE", "sizeNESW"):
        _draw_resize_diag(frame, cx, cy, s, cursor_type)
    elif cursor_type == "sizeAll":
        _draw_move(frame, cx, cy, s)
    elif cursor_type == "no":
        _draw_no(frame, cx, cy, s)
    elif cursor_type in ("wait", "appstarting"):
        _draw_wait(frame, cx, cy, s)
    elif cursor_type == "cross":
        _draw_cross(frame, cx, cy, s)
    else:
        _draw_arrow(frame, cx, cy, s)


def _draw_arrow(frame, cx, cy, s):
    pts = np.array([(0,0),(0,16),(4,12),(7,18),(9,17),(6,11),(11,11)], dtype=np.int32) * s + [cx, cy]
    shadow = pts + s
    cv2.fillPoly(frame, [shadow], (0, 0, 0))
    cv2.fillPoly(frame, [pts], (255, 255, 255))
    cv2.polylines(frame, [pts], True, (0, 0, 0), 1)


def _draw_hand(frame, cx, cy, s):
    # Dedo apontando
    finger = np.array([(5,0),(7,0),(8,4),(8,9),(6,9),(5,4)], dtype=np.int32) * s + [cx, cy]
    palm = np.array([(2,9),(2,6),(4,4),(5,4),(6,9),(10,9),(10,15),(2,15)], dtype=np.int32) * s + [cx, cy]
    cv2.fillPoly(frame, [palm], (0, 0, 0))
    cv2.fillPoly(frame, [finger], (255, 255, 255))
    cv2.fillPoly(frame, [palm], (255, 255, 255))
    cv2.polylines(frame, [finger], True, (0, 0, 0), 1)
    cv2.polylines(frame, [palm], True, (0, 0, 0), 1)


def _draw_ibeam(frame, cx, cy, s):
    # I-beam / text cursor
    top = cy - 8 * s
    bot = cy + 8 * s
    # Barra vertical
    cv2.line(frame, (cx, top + 2*s), (cx, bot - 2*s), (0, 0, 0), 3*s)
    cv2.line(frame, (cx, top + 2*s), (cx, bot - 2*s), (255, 255, 255), s)
    # Serifas em cima e embaixo
    cv2.line(frame, (cx - 3*s, top), (cx + 3*s, top), (0, 0, 0), 3*s)
    cv2.line(frame, (cx - 3*s, top), (cx + 3*s, top), (255, 255, 255), s)
    cv2.line(frame, (cx - 3*s, bot), (cx + 3*s, bot), (0, 0, 0), 3*s)
    cv2.line(frame, (cx - 3*s, bot), (cx + 3*s, bot), (255, 255, 255), s)


def _draw_resize_h(frame, cx, cy, s):
    # ↔ seta horizontal dupla
    length = 8 * s
    cv2.line(frame, (cx - length, cy), (cx + length, cy), (0,0,0), 3*s)
    cv2.line(frame, (cx - length, cy), (cx + length, cy), (255,255,255), s)
    # Pontas
    for dx, d in [(-length, 1), (length, -1)]:
        for dy in [-3*s, 3*s]:
            cv2.line(frame, (cx + dx, cy), (cx + dx + d*4*s, cy + dy), (0,0,0), 3*s)
            cv2.line(frame, (cx + dx, cy), (cx + dx + d*4*s, cy + dy), (255,255,255), s)


def _draw_resize_v(frame, cx, cy, s):
    # ↕ seta vertical dupla
    length = 8 * s
    cv2.line(frame, (cx, cy - length), (cx, cy + length), (0,0,0), 3*s)
    cv2.line(frame, (cx, cy - length), (cx, cy + length), (255,255,255), s)
    for dy, d in [(-length, 1), (length, -1)]:
        for dx in [-3*s, 3*s]:
            cv2.line(frame, (cx, cy + dy), (cx + dx, cy + dy + d*4*s), (0,0,0), 3*s)
            cv2.line(frame, (cx, cy + dy), (cx + dx, cy + dy + d*4*s), (255,255,255), s)


def _draw_resize_diag(frame, cx, cy, s, cursor_type):
    # ↗↙ ou ↘↖
    length = 6 * s
    if cursor_type == "sizeNWSE":
        p1, p2 = (cx - length, cy - length), (cx + length, cy + length)
    else:
        p1, p2 = (cx + length, cy - length), (cx - length, cy + length)
    cv2.line(frame, p1, p2, (0,0,0), 3*s)
    cv2.line(frame, p1, p2, (255,255,255), s)
    # Pontas (triângulos pequenos)
    for pt in [p1, p2]:
        cv2.circle(frame, pt, 2*s, (0,0,0), -1)
        cv2.circle(frame, pt, s, (255,255,255), -1)


def _draw_move(frame, cx, cy, s):
    # ✥ cruz com setas nos 4 lados
    length = 7 * s
    cv2.line(frame, (cx - length, cy), (cx + length, cy), (0,0,0), 3*s)
    cv2.line(frame, (cx - length, cy), (cx + length, cy), (255,255,255), s)
    cv2.line(frame, (cx, cy - length), (cx, cy + length), (0,0,0), 3*s)
    cv2.line(frame, (cx, cy - length), (cx, cy + length), (255,255,255), s)
    # 4 pontas
    arrow_s = 3 * s
    for (dx, dy) in [(-length,0),(length,0),(0,-length),(0,length)]:
        px, py = cx + dx, cy + dy
        if dx < 0:
            pts = np.array([(px, py), (px+arrow_s, py-arrow_s), (px+arrow_s, py+arrow_s)], np.int32)
        elif dx > 0:
            pts = np.array([(px, py), (px-arrow_s, py-arrow_s), (px-arrow_s, py+arrow_s)], np.int32)
        elif dy < 0:
            pts = np.array([(px, py), (px-arrow_s, py+arrow_s), (px+arrow_s, py+arrow_s)], np.int32)
        else:
            pts = np.array([(px, py), (px-arrow_s, py-arrow_s), (px+arrow_s, py-arrow_s)], np.int32)
        cv2.fillPoly(frame, [pts], (255, 255, 255))
        cv2.polylines(frame, [pts], True, (0,0,0), 1)


def _draw_no(frame, cx, cy, s):
    # 🚫 círculo com barra
    r = 8 * s
    cv2.circle(frame, (cx, cy), r, (0, 0, 0), 3*s)
    cv2.circle(frame, (cx, cy), r, (255, 50, 50), s + 1)
    offset = int(r * 0.7)
    cv2.line(frame, (cx - offset, cy - offset), (cx + offset, cy + offset), (0,0,0), 3*s)
    cv2.line(frame, (cx - offset, cy - offset), (cx + offset, cy + offset), (255, 50, 50), s + 1)


def _draw_wait(frame, cx, cy, s):
    # ⏳ ampulheta simples
    r = 7 * s
    top = np.array([(cx-r, cy-r), (cx+r, cy-r), (cx, cy)], np.int32)
    bot = np.array([(cx-r, cy+r), (cx+r, cy+r), (cx, cy)], np.int32)
    cv2.fillPoly(frame, [top], (0,0,0))
    cv2.fillPoly(frame, [bot], (0,0,0))
    cv2.fillPoly(frame, [top], (255, 200, 50))
    cv2.fillPoly(frame, [bot], (255, 200, 50))
    cv2.polylines(frame, [top], True, (0,0,0), s)
    cv2.polylines(frame, [bot], True, (0,0,0), s)


def _draw_cross(frame, cx, cy, s):
    # + crosshair
    length = 8 * s
    cv2.line(frame, (cx - length, cy), (cx + length, cy), (0,0,0), 3*s)
    cv2.line(frame, (cx - length, cy), (cx + length, cy), (255,255,255), s)
    cv2.line(frame, (cx, cy - length), (cx, cy + length), (0,0,0), 3*s)
    cv2.line(frame, (cx, cy - length), (cx, cy + length), (255,255,255), s)
