"""
Instalador cross-platform do Second Monitor.

Uso:
    python install.py          # Instala tudo
    python install.py --help   # Mostra ajuda

Windows: instala dependências, Virtual Display Driver e regra de firewall.
Linux:   instala dependências (xrandr já vem incluso na maioria das distros).
"""
import os
import platform
import subprocess
import sys
import urllib.request
import zipfile
import tempfile


def print_step(msg):
    print(f"\n  [*] {msg}")


def print_ok(msg):
    print(f"  [OK] {msg}")


def print_err(msg):
    print(f"  [!] {msg}")


def install_pip_deps():
    print_step("Instalando dependencias Python...")
    req_file = os.path.join(os.path.dirname(__file__), "requirements.txt")
    result = subprocess.run(
        [sys.executable, "-m", "pip", "install", "-r", req_file],
        capture_output=True, text=True,
    )
    if result.returncode == 0:
        print_ok("Dependencias instaladas")
    else:
        print_err("Erro ao instalar dependencias:")
        print(result.stderr)
        return False
    return True


def setup_firewall_windows():
    print_step("Configurando firewall (porta 5000)...")
    # Verifica se regra já existe
    check = subprocess.run(
        ["netsh", "advfirewall", "firewall", "show", "rule", "name=second-monitor"],
        capture_output=True, text=True,
    )
    if "second-monitor" in check.stdout:
        print_ok("Regra de firewall ja existe")
        return True

    # Cria regra via PowerShell elevado
    cmd = (
        "netsh advfirewall firewall add rule "
        "name=second-monitor dir=in action=allow protocol=TCP localport=5000"
    )
    result = subprocess.run(
        ["powershell", "-Command",
         f"Start-Process cmd -ArgumentList '/c', '{cmd}' -Verb RunAs -Wait"],
        capture_output=True, text=True,
    )
    if result.returncode == 0:
        print_ok("Regra de firewall criada (porta 5000)")
    else:
        print_err("Falha ao criar regra. Rode como admin:")
        print(f"    {cmd}")
    return True


def check_vdd_windows():
    """Verifica se o Virtual Display Driver está instalado."""
    result = subprocess.run(
        ["powershell", "-Command",
         "Get-PnpDevice | Where-Object { $_.FriendlyName -like '*Virtual Display*' -and $_.Class -eq 'Display' } "
         "| Select-Object -ExpandProperty InstanceId"],
        capture_output=True, text=True, timeout=10,
    )
    return bool(result.stdout.strip())


def install_vdd_windows():
    print_step("Verificando Virtual Display Driver...")

    if check_vdd_windows():
        print_ok("Virtual Display Driver ja instalado")
        return True

    print("  O Virtual Display Driver precisa ser instalado manualmente.")
    print("  Baixe em: https://github.com/itsmikethetech/Virtual-Display-Driver/releases")
    print("")

    answer = input("  Deseja abrir a pagina de download agora? [S/n]: ").strip().lower()
    if answer != "n":
        os.startfile("https://github.com/itsmikethetech/Virtual-Display-Driver/releases")
        print_ok("Pagina aberta no navegador")
        print("  Instale o driver e rode este script novamente para verificar.")
    return False


def setup_firewall_linux():
    print_step("Configurando firewall (porta 5000)...")
    # Tenta ufw (Ubuntu/Debian)
    ufw = subprocess.run(["which", "ufw"], capture_output=True)
    if ufw.returncode == 0:
        subprocess.run(["sudo", "ufw", "allow", "5000"], capture_output=True)
        print_ok("Porta 5000 liberada no ufw")
        return True

    # Tenta firewalld (Fedora/RHEL)
    fwd = subprocess.run(["which", "firewall-cmd"], capture_output=True)
    if fwd.returncode == 0:
        subprocess.run(
            ["sudo", "firewall-cmd", "--add-port=5000/tcp", "--permanent"],
            capture_output=True,
        )
        subprocess.run(["sudo", "firewall-cmd", "--reload"], capture_output=True)
        print_ok("Porta 5000 liberada no firewalld")
        return True

    print_ok("Nenhum firewall detectado (ufw/firewalld)")
    return True


def main():
    system = platform.system()
    print(f"\n  === Second Monitor - Instalador ({system}) ===")

    # 1. Dependências Python
    if not install_pip_deps():
        return

    # 2. Firewall
    if system == "Windows":
        setup_firewall_windows()
    elif system == "Linux":
        setup_firewall_linux()

    # 3. Virtual Display Driver (Windows only)
    if system == "Windows":
        install_vdd_windows()
    elif system == "Linux":
        print_step("No Linux, o monitor virtual eh criado via xrandr (sem driver)")
        print_ok("Nenhuma instalacao adicional necessaria")

    # Pronto
    print("\n  === Instalacao concluida! ===")
    print("  Para iniciar:")
    print(f"    {sys.executable} app.py")
    print("")


if __name__ == "__main__":
    main()
