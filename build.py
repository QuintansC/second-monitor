"""
Gera executável standalone do Second Monitor usando PyInstaller.

Uso:
    python build.py

Gera:
    dist/second-monitor/second-monitor.exe  (Windows)
    dist/second-monitor/second-monitor      (Linux)
"""
import subprocess
import sys
import os


def main():
    print("\n  === Build Second Monitor ===\n")

    # Verifica PyInstaller
    try:
        import PyInstaller
        print(f"  PyInstaller {PyInstaller.__version__} encontrado")
    except ImportError:
        print("  Instalando PyInstaller...")
        subprocess.run([sys.executable, "-m", "pip", "install", "pyinstaller"], check=True)

    # Monta comando PyInstaller
    cmd = [
        sys.executable, "-m", "PyInstaller",
        "--name", "second-monitor",
        "--noconfirm",
        "--add-data", f"templates{os.pathsep}templates",
        "--add-data", f"static{os.pathsep}static",
        "--hidden-import", "src.capture",
        "--hidden-import", "src.encoder",
        "--hidden-import", "src.cursor",
        "--hidden-import", "src.input_handler",
        "--hidden-import", "src.virtual_display",
        "app.py",
    ]

    print(f"  Gerando executavel...\n")
    result = subprocess.run(cmd)

    if result.returncode == 0:
        print(f"\n  === Build concluido! ===")
        print(f"  Executavel em: dist/second-monitor/")
    else:
        print(f"\n  === Build falhou ===")
        sys.exit(1)


if __name__ == "__main__":
    main()
