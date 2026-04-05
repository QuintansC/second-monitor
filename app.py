from flask import Flask, render_template, jsonify, request, Response
from src.capture import list_monitors, generate_frames
from src.input_handler import handle_input

app = Flask(__name__)

# Monitor ativo no momento (compartilhado entre stream e input)
_active_monitor = 1


@app.route("/")
def index():
    return render_template("index.html")


@app.route("/api/monitors")
def get_monitors():
    return jsonify(list_monitors())


@app.route("/stream")
def stream():
    """MJPEG stream — basta abrir como <img src="/stream">."""
    global _active_monitor
    monitor = int(request.args.get("monitor", 1))
    _active_monitor = monitor
    fps = min(int(request.args.get("fps", 20)), 60)
    quality = min(max(int(request.args.get("quality", 60)), 10), 95)
    max_width = int(request.args.get("max_width", 0))

    return Response(
        generate_frames(monitor_index=monitor, fps=fps, quality=quality, max_width=max_width),
        mimetype="multipart/x-mixed-replace; boundary=frame",
    )


@app.route("/api/input", methods=["POST"])
def input_event():
    """Recebe eventos de mouse/teclado do notebook."""
    event = request.get_json(silent=True)
    if event:
        handle_input(event, monitor_index=_active_monitor)
    return jsonify({"ok": True})


if __name__ == "__main__":
    import atexit
    import signal
    import socket
    from src.virtual_display import setup as vd_setup, teardown as vd_teardown

    # Liga monitor virtual automaticamente
    print("\n  Verificando monitor virtual...")
    vd_setup()

    # Desliga monitor virtual ao fechar (Ctrl+C ou fechamento)
    atexit.register(vd_teardown)
    signal.signal(signal.SIGINT, lambda *_: (vd_teardown(), exit(0)))

    print("\n  Segunda Tela rodando em:")
    print("  -> http://localhost:5000")

    hostname = socket.gethostname()
    try:
        for ip in sorted(set(socket.gethostbyname_ex(hostname)[2])):
            print(f"  -> http://{ip}:5000")
    except socket.gaierror:
        pass

    print("\n  Use o IP da sua rede local (192.168.x.x) no notebook.\n")
    app.run(host="0.0.0.0", port=5000, threaded=True, debug=False)
