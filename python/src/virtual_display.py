"""Gerencia o monitor virtual: liga ao iniciar, desliga ao fechar."""
import subprocess
import sys

_device_id = None


def _find_device_windows() -> str | None:
    try:
        result = subprocess.run(
            ["powershell", "-Command",
             "Get-PnpDevice | Where-Object { $_.FriendlyName -like '*Virtual Display*' -and $_.Class -eq 'Display' } "
             "| Select-Object -ExpandProperty InstanceId"],
            capture_output=True, text=True, timeout=10,
        )
        device_id = result.stdout.strip()
        return device_id if device_id else None
    except Exception:
        return None


def _set_device_windows(device_id: str, enable: bool) -> bool:
    action = "Enable" if enable else "Disable"
    cmd = f"{action}-PnpDevice -InstanceId '{device_id}' -Confirm:$false"
    try:
        result = subprocess.run(
            ["powershell", "-Command",
             f"Start-Process powershell -ArgumentList '-Command', '{cmd}' -Verb RunAs -Wait"],
            capture_output=True, text=True, timeout=30,
        )
        return result.returncode == 0
    except Exception:
        return False


def _get_status_windows(device_id: str) -> str | None:
    try:
        result = subprocess.run(
            ["powershell", "-Command",
             f"(Get-PnpDevice -InstanceId '{device_id}').Status"],
            capture_output=True, text=True, timeout=10,
        )
        return result.stdout.strip()
    except Exception:
        return None


def _setup_linux() -> bool:
    """No Linux, cria monitor virtual via xrandr (sem driver)."""
    try:
        # Verifica se já existe
        check = subprocess.run(["xrandr", "--listmonitors"], capture_output=True, text=True)
        if "VIRTUAL" in check.stdout:
            print("  [Virtual Display] Ja ativo via xrandr")
            return True

        # Cria modeline para 1280x720
        subprocess.run(
            ["xrandr", "--newmode", "1280x720_60",
             "74.50", "1280", "1344", "1472", "1664", "720", "723", "728", "748",
             "-hsync", "+vsync"],
            capture_output=True,
        )

        # Encontra uma saída virtual disponível (VIRTUAL1, VIRTUAL2, etc.)
        outputs = subprocess.run(["xrandr"], capture_output=True, text=True)
        virtual_output = None
        for line in outputs.stdout.split("\n"):
            if "VIRTUAL" in line and "disconnected" in line:
                virtual_output = line.split()[0]
                break

        if not virtual_output:
            print("  [Virtual Display] Nenhuma saida virtual disponivel no xrandr")
            return False

        subprocess.run(["xrandr", "--addmode", virtual_output, "1280x720_60"], capture_output=True)
        subprocess.run(["xrandr", "--output", virtual_output, "--mode", "1280x720_60", "--right-of",
                        subprocess.run(["xrandr", "--listmonitors"], capture_output=True, text=True)
                        .stdout.split("\n")[1].split()[-1]],
                       capture_output=True)
        print(f"  [Virtual Display] Monitor virtual criado em {virtual_output}")
        return True
    except Exception as e:
        print(f"  [Virtual Display] Erro no xrandr: {e}")
        return False


def _teardown_linux():
    try:
        outputs = subprocess.run(["xrandr"], capture_output=True, text=True)
        for line in outputs.stdout.split("\n"):
            if "VIRTUAL" in line and "connected" in line and "disconnected" not in line:
                virtual_output = line.split()[0]
                subprocess.run(["xrandr", "--output", virtual_output, "--off"], capture_output=True)
                print(f"  [Virtual Display] {virtual_output} desligado")
    except Exception:
        pass


def setup() -> bool:
    """Detecta e liga o monitor virtual."""
    global _device_id

    if sys.platform == "win32":
        _device_id = _find_device_windows()
        if not _device_id:
            print("  [Virtual Display] Driver nao encontrado.")
            print("  Instale em: https://github.com/itsmikethetech/Virtual-Display-Driver/releases")
            print("  Ou rode: python install.py")
            return False

        status = _get_status_windows(_device_id)
        if status == "OK":
            print(f"  [Virtual Display] Ja ativo")
            return True

        print("  [Virtual Display] Ativando monitor virtual...")
        if _set_device_windows(_device_id, enable=True):
            print("  [Virtual Display] Monitor virtual ligado!")
            return True
        else:
            print("  [Virtual Display] Falha ao ativar (precisa de admin)")
            return False

    elif sys.platform == "linux":
        return _setup_linux()

    return False


def teardown():
    """Desliga o monitor virtual."""
    if sys.platform == "win32" and _device_id:
        status = _get_status_windows(_device_id)
        if status == "OK":
            print("\n  [Virtual Display] Desligando monitor virtual...")
            _set_device_windows(_device_id, enable=False)
    elif sys.platform == "linux":
        _teardown_linux()
