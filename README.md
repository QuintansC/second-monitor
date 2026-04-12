<div align="center">

# Second Monitor

### Use any computer as a second display over your local network.

**Transforme qualquer computador em um segundo monitor via rede local.**

[![Python](https://img.shields.io/badge/Python-3.10+-3776AB?logo=python&logoColor=white)](https://python.org)
[![Rust](https://img.shields.io/badge/Rust-2021_edition-orange?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux-blue)]()
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE)

---

```
  PC Principal (servidor)              Notebook (cliente)
  +-----------------------+            +-------------------+
  |  python app.py        | ---------> | Browser abre      |
  |    ou                 |   Wi-Fi    | http://IP:5000    |
  |  ./second-monitor     |            | exibe a tela!     |
  +-----------------------+            +-------------------+
```

</div>

---

## Implementacoes / Implementations

Este repositorio tem **duas implementacoes independentes** do mesmo app:

> This repository has **two independent implementations** of the same app:

| | Python | Rust |
|---|---|---|
| **Pasta / Folder** | `python/` | `rust/` |
| **Entrada / Entry** | `python app.py` | `cargo run --release` |
| **Dependencias** | Flask, mss, OpenCV, pyautogui | axum, tokio, DXGI (Windows) |
| **Captura** | mss (GDI) | DXGI Desktop Duplication |
| **Encoding** | OpenCV (libjpeg) | turbojpeg (libjpeg-turbo) |
| **Maturidade** | Estavel | Rewrite completo |

A versao Rust foi escrita para eliminar o overhead do interpretador Python, o GIL e a latencia do Flask — o resultado e menor uso de CPU, latencia mais baixa e sem dependencias externas alem do binario compilado.

> The Rust version was written to eliminate Python interpreter overhead, the GIL, and Flask latency — the result is lower CPU usage, lower latency, and no external dependencies beyond the compiled binary.

---

## Como funciona / How it works

O servidor roda no PC principal, captura a tela de um monitor (real ou virtual) e transmite como stream MJPEG via HTTP. Qualquer dispositivo na mesma rede pode abrir o browser e ver a tela em tempo real, com controle de mouse e teclado.

> The server runs on the main PC, captures a monitor's screen, and streams it as MJPEG over HTTP. Any device on the same network can open a browser and see the screen in real-time, with mouse and keyboard control.

---

## Funcionalidades / Features

| | Funcionalidade | Feature |
|---|---|---|
| **Display** | Stream da tela em tempo real via MJPEG | Real-time screen streaming via MJPEG |
| **FPS** | 5 a 60 FPS configuravel | Configurable 5-60 FPS |
| **Quality** | Qualidade JPEG ajustavel (10-95) | Adjustable JPEG quality (10-95) |
| **Resolution** | Resolucao ajustavel (800px - Nativa) | Adjustable resolution (800px - Native) |
| **Input** | Controle de mouse e teclado remoto | Remote mouse and keyboard control |
| **Cursor** | Cursor real do Windows (seta, mao, I-beam, resize...) | Real Windows cursor (arrow, hand, I-beam, resize...) |
| **Virtual Display** | Cria monitor virtual automaticamente | Auto-creates virtual monitor on startup |
| **Multi-Monitor** | Suporte a multiplos monitores | Multi-monitor support |
| **Fullscreen** | Modo tela cheia com barra auto-oculta | Fullscreen mode with auto-hiding toolbar |
| **Cross-Platform** | Windows + Linux | Windows + Linux |

---

## Instalacao rapida / Quick Install

### Pre-requisitos / Prerequisites

- **Dois computadores na mesma rede Wi-Fi**
- Para a versao Python: **Python 3.10+** ([download](https://python.org/downloads))
- Para a versao Rust: **Rust toolchain** ([download](https://rustup.rs)) — ou baixe o binario pre-compilado

### 1. Clonar o repositorio / Clone the repository

```bash
git clone https://github.com/SEU_USUARIO/second-monitor.git
cd second-monitor
```

---

## Versao Python / Python Version

### Instalar / Install

```bash
cd python
python install.py
```

O instalador faz tudo automaticamente:
- Instala dependencias Python
- Configura o firewall (porta 5000)
- Verifica/instala o Virtual Display Driver (Windows)

> The installer handles everything automatically: Python deps, firewall, and Virtual Display Driver.

### Rodar / Run

```bash
python app.py
```

```
  Segunda Tela rodando em:
  -> http://localhost:5000
  -> http://192.168.1.11:5000
```

---

## Versao Rust / Rust Version

### Compilar / Build

```bash
cd rust
cargo build --release
```

O binario gerado fica em `rust/target/release/second-monitor` (ou `.exe` no Windows).

> The binary is output to `rust/target/release/second-monitor` (or `.exe` on Windows).

### Rodar / Run

```bash
cargo run --release
# ou diretamente:
./target/release/second-monitor
```

```
  Segunda Tela rodando em:
  -> http://localhost:5000
  -> http://192.168.1.11:5000
```

> **Nota Windows:** O primeiro build requer o Visual Studio Build Tools (C++ workload) instalado, pois o crate `windows` compila bindings nativos.

> **Windows note:** The first build requires Visual Studio Build Tools (C++ workload) installed, as the `windows` crate compiles native bindings.

---

## Conectar / Connect

No **notebook/segundo PC**, abra o navegador e acesse:

```
http://192.168.1.11:5000
```
*(substitua pelo IP que apareceu no terminal)*

---

## Como usar / Usage

### Barra de controle

A barra de controle fica oculta no topo da tela. **Mova o mouse para o topo** para exibi-la.

> The control bar is hidden at the top. **Move your mouse to the top edge** to show it.

```
+--[ Monitor v ]--[ FPS: 30 ]--[ Qualidade: 50 ]--[ Res: 1280px ]--[ Iniciar ]--[ Parar ]---[ Mouse/Teclado: OFF ]--[ Fullscreen ]--+
```

| Controle | Descricao | Description |
|---|---|---|
| **Monitor** | Seleciona qual monitor transmitir | Select which monitor to stream |
| **FPS** | Slider de 5 a 60 FPS | 5-60 FPS slider |
| **Qualidade** | Qualidade do JPEG (10-95) | JPEG quality (10-95) |
| **Resolucao** | Resolucao max do stream | Max stream resolution |
| **Iniciar/Parar** | Liga/desliga o stream | Start/stop the stream |
| **Mouse/Teclado** | Ativa controle remoto de input | Enable remote input control |
| **Fullscreen** | Modo tela cheia (F11) | Fullscreen mode (F11) |

### Dicas de performance / Performance tips

| Dica | Tip |
|---|---|
| Use resolucao **960px ou 1280px** | Use **960px or 1280px** resolution |
| Qualidade **30-50** e suficiente pro stream | Quality **30-50** is enough for streaming |
| Conexao via **cabo Ethernet** reduz latencia | **Ethernet cable** reduces latency |
| Feche abas/apps pesados no notebook | Close heavy tabs/apps on the notebook |

---

## Seguranca / Security

O app exige senha para acessar. Ao iniciar o servidor, uma senha aleatoria e gerada e exibida no terminal:

> The app requires a password to access. On startup, a random password is generated and shown in the terminal:

```
  Senha de acesso: a3f2b1
```

No notebook, ao abrir o link, voce vera uma tela de login. Digite a senha do terminal para entrar.

> On the notebook, when you open the link, you'll see a login screen. Enter the terminal password to proceed.

### Senha personalizada / Custom password

Para definir uma senha fixa (util para nao precisar ver o terminal toda vez):

> To set a fixed password (useful to avoid checking the terminal every time):

```bash
# Windows (PowerShell)
$env:SM_PASSWORD="minha-senha"; python app.py      # Python
$env:SM_PASSWORD="minha-senha"; ./second-monitor   # Rust

# Linux / macOS
SM_PASSWORD="minha-senha" python app.py             # Python
SM_PASSWORD="minha-senha" ./second-monitor          # Rust
```

### Por que isso e importante? / Why does this matter?

Sem autenticacao, **qualquer pessoa na mesma rede Wi-Fi** poderia acessar e controlar seu PC. A senha garante que apenas voce (com acesso ao terminal) consiga se conectar.

> Without authentication, **anyone on the same Wi-Fi network** could access and control your PC. The password ensures only you (with terminal access) can connect.

> **Nota:** O app roda apenas na rede local. Nao e acessivel pela internet (a menos que voce configure port forwarding no roteador, o que nao e recomendado).

> **Note:** The app runs on the local network only. It's not accessible from the internet (unless you configure port forwarding on your router, which is not recommended).

---

## Monitor virtual / Virtual Display

Para usar como **extensao de tela** (arrastar janelas), voce precisa de um monitor virtual.

> To use as a **display extension** (drag windows), you need a virtual display.

### Windows

Instale o [Virtual Display Driver](https://github.com/itsmikethetech/Virtual-Display-Driver/releases) (gratuito, uma vez so). Depois disso, o servidor liga/desliga o monitor virtual automaticamente ao iniciar/encerrar.

> Install the [Virtual Display Driver](https://github.com/itsmikethetech/Virtual-Display-Driver/releases) (free, one-time). After that, the server auto-enables/disables the virtual monitor on startup/shutdown.

### Linux

Nao precisa instalar nada. O app usa `xrandr` para criar monitores virtuais automaticamente.

> No installation needed. The app uses `xrandr` to create virtual monitors automatically.

---

## Estrutura do projeto / Project Structure

```
second-monitor/
├── python/
│   ├── app.py                 # Servidor Flask + rotas + startup
│   ├── install.py             # Instalador cross-platform
│   ├── build.py               # Gera executavel com PyInstaller
│   ├── requirements.txt       # Dependencias Python
│   ├── src/
│   │   ├── capture.py         # Captura de tela (mss) + loop MJPEG
│   │   ├── encoder.py         # Screenshot -> JPEG (OpenCV)
│   │   ├── cursor.py          # Deteccao + desenho do cursor real
│   │   ├── input_handler.py   # Mouse/teclado remoto (pyautogui)
│   │   └── virtual_display.py # Liga/desliga monitor virtual
│   └── templates/
│       ├── index.html         # Interface web (controles + canvas)
│       └── login.html         # Tela de login (autenticacao)
└── rust/
    ├── Cargo.toml             # Dependencias e perfil de build
    └── src/
        ├── main.rs            # Entry point: senha, IPs, shutdown
        ├── server.rs          # axum routes + middleware de auth
        ├── capture.rs         # DXGI Desktop Duplication
        ├── encoder.rs         # turbojpeg encoding + resize
        ├── cursor.rs          # Deteccao + overlay do cursor
        ├── input.rs           # enigo mouse/teclado
        └── virtual_display.rs # PowerShell/xrandr
```

---

## Tecnologias / Tech Stack

### Python

| Tecnologia | Uso |
|---|---|
| [Flask](https://flask.palletsprojects.com) | Servidor web |
| [mss](https://github.com/BoboTiG/python-mss) | Captura de tela cross-platform |
| [OpenCV](https://opencv.org) | Encoding JPEG rapido (libjpeg-turbo) |
| [pyautogui](https://github.com/asweigart/pyautogui) | Controle de mouse/teclado |
| [NumPy](https://numpy.org) | Manipulacao de arrays de pixels |

### Rust

| Crate | Uso |
|---|---|
| [axum](https://github.com/tokio-rs/axum) | Servidor HTTP async |
| [tokio](https://tokio.rs) | Runtime async |
| [windows](https://github.com/microsoft/windows-rs) | DXGI Desktop Duplication (captura) |
| [turbojpeg](https://github.com/honzasp/rust-turbojpeg) | Encoding JPEG via libjpeg-turbo |
| [enigo](https://github.com/enigo-rs/enigo) | Controle de mouse/teclado |
| [image](https://github.com/image-rs/image) + [imageproc](https://github.com/image-rs/imageproc) | Overlay de cursor |
| [tracing](https://github.com/tokio-rs/tracing) | Logging estruturado async-aware |
| [anyhow](https://github.com/dtolnay/anyhow) | Error handling ergonomico |

---

## Troubleshooting

<details>
<summary><b>O notebook nao consegue acessar o servidor</b></summary>

1. Verifique se estao na **mesma rede Wi-Fi**
2. Teste com `ping [IP-do-PC]` no notebook
3. Verifique o firewall: `python install.py` (Python) configura automaticamente; na versao Rust adicione uma regra manual para a porta 5000
4. Se o Windows bloqueou o executavel: abra `wf.msc`, va em **Regras de Entrada**, e delete regras que bloqueiam o processo

</details>

<details>
<summary><b>Monitor virtual nao aparece no dropdown</b></summary>

1. Certifique-se que o [Virtual Display Driver](https://github.com/itsmikethetech/Virtual-Display-Driver/releases) esta instalado
2. De **F5** (refresh) na pagina do notebook para atualizar a lista
3. Verifique em **Configuracoes do Windows > Tela** se o monitor aparece

</details>

<details>
<summary><b>Stream com lag/lento</b></summary>

1. Reduza a **Resolucao** para 960px ou 800px
2. Baixe a **Qualidade** para 30-40
3. Reduza o **FPS** para 15-20
4. Use **cabo Ethernet** ao inves de Wi-Fi

</details>

<details>
<summary><b>Erro de compilacao Rust no Windows</b></summary>

O crate `windows` requer o Visual Studio Build Tools com o workload **Desktop development with C++**. Instale em [visualstudio.microsoft.com/downloads](https://visualstudio.microsoft.com/downloads/) (secao Build Tools).

</details>

<details>
<summary><b>Cores distorcidas no stream (Python)</b></summary>

Verifique se esta usando `opencv-python-headless` (e nao `Pillow`). Rode:
```bash
pip install opencv-python-headless
```

</details>

---

## Licenca / License

[MIT License](LICENSE) - Use como quiser.

> [MIT License](LICENSE) - Use it however you want.
