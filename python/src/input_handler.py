import pyautogui
import mss

# Desabilita o failsafe do pyautogui (mover mouse pro canto pausa tudo)
pyautogui.FAILSAFE = False
pyautogui.PAUSE = 0


def _get_monitor_rect(monitor_index: int) -> dict:
    """Retorna posição absoluta do monitor no desktop virtual."""
    with mss.mss() as sct:
        if monitor_index >= len(sct.monitors):
            monitor_index = 1
        m = sct.monitors[monitor_index]
        return {"left": m["left"], "top": m["top"], "width": m["width"], "height": m["height"]}


def handle_input(event: dict, monitor_index: int = 1):
    """Processa um evento de input vindo do notebook."""
    rect = _get_monitor_rect(monitor_index)

    event_type = event.get("type")

    if event_type in ("move", "click", "dblclick", "mousedown", "mouseup"):
        # x e y vêm como proporção (0.0 a 1.0)
        abs_x = rect["left"] + int(event["x"] * rect["width"])
        abs_y = rect["top"] + int(event["y"] * rect["height"])

        if event_type == "move":
            pyautogui.moveTo(abs_x, abs_y, _pause=False)
        elif event_type == "click":
            button = event.get("button", "left")
            pyautogui.click(abs_x, abs_y, button=button, _pause=False)
        elif event_type == "dblclick":
            pyautogui.doubleClick(abs_x, abs_y, _pause=False)
        elif event_type == "mousedown":
            button = event.get("button", "left")
            pyautogui.mouseDown(abs_x, abs_y, button=button, _pause=False)
        elif event_type == "mouseup":
            button = event.get("button", "left")
            pyautogui.mouseUp(abs_x, abs_y, button=button, _pause=False)

    elif event_type == "scroll":
        abs_x = rect["left"] + int(event.get("x", 0.5) * rect["width"])
        abs_y = rect["top"] + int(event.get("y", 0.5) * rect["height"])
        clicks = event.get("delta", 0)
        pyautogui.scroll(clicks, x=abs_x, y=abs_y, _pause=False)

    elif event_type == "keydown":
        key = event.get("key", "")
        if key:
            try:
                pyautogui.press(key, _pause=False)
            except Exception:
                pass

    elif event_type == "keypress":
        text = event.get("text", "")
        if text:
            try:
                pyautogui.write(text, interval=0, _pause=False)
            except Exception:
                pass
