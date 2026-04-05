<div align="center">

# Second Monitor

### Use any computer as a second display over your local network.

**Transforme qualquer computador em um segundo monitor via rede local.**

[![Python](https://img.shields.io/badge/Python-3.10+-3776AB?logo=python&logoColor=white)](https://python.org)
[![Flask](https://img.shields.io/badge/Flask-Web_Server-000000?logo=flask)](https://flask.palletsprojects.com)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux-blue)]()
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE)

---

```
  PC Principal (servidor)              Notebook (cliente)
  +-----------------------+            +-------------------+
  |  python app.py        | ---------> | Browser abre      |
  |  captura a tela       |   Wi-Fi    | http://IP:5000    |
  |  envia via MJPEG      |            | exibe a tela!     |
  +-----------------------+            +-------------------+
```

</div>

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

- **Python 3.10+** ([download](https://python.org/downloads))
- **Dois computadores na mesma rede Wi-Fi**

### 1. Clonar o repositorio / Clone the repository

```bash
git clone https://github.com/SEU_USUARIO/second-monitor.git
cd second-monitor
```

### 2. Instalar / Install

```bash
python install.py
```

O instalador faz tudo automaticamente:
- Instala dependencias Python
- Configura o firewall (porta 5000)
- Verifica/instala o Virtual Display Driver (Windows)

> The installer handles everything automatically: Python deps, firewall, and Virtual Display Driver.

### 3. Rodar / Run

```bash
python app.py
```

```
  Segunda Tela rodando em:
  -> http://localhost:5000
  -> http://192.168.1.11:5000

  Use o IP da sua rede local (192.168.x.x) no notebook.
```

### 4. Conectar / Connect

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
$env:SM_PASSWORD="minha-senha"; python app.py

# Linux / macOS
SM_PASSWORD="minha-senha" python app.py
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

Instale o [Virtual Display Driver](https://github.com/itsmikethetech/Virtual-Display-Driver/releases) (gratuito, uma vez so). Depois disso, o `python app.py` liga/desliga o monitor virtual automaticamente.

> Install the [Virtual Display Driver](https://github.com/itsmikethetech/Virtual-Display-Driver/releases) (free, one-time). After that, `python app.py` auto-enables/disables the virtual monitor.

### Linux

Nao precisa instalar nada. O app usa `xrandr` para criar monitores virtuais automaticamente.

> No installation needed. The app uses `xrandr` to create virtual monitors automatically.

---

## Estrutura do projeto / Project Structure

```
second-monitor/
├── app.py                 # Servidor Flask + rotas + startup
├── install.py             # Instalador cross-platform
├── build.py               # Gera executavel com PyInstaller
├── requirements.txt       # Dependencias Python
├── src/
│   ├── capture.py         # Captura de tela (mss) + loop MJPEG
│   ├── encoder.py         # Screenshot -> JPEG (OpenCV)
│   ├── cursor.py          # Deteccao + desenho do cursor real
│   ├── input_handler.py   # Mouse/teclado remoto (pyautogui)
│   └── virtual_display.py # Liga/desliga monitor virtual
├── templates/
│   ├── index.html         # Interface web (controles + canvas)
│   └── login.html         # Tela de login (autenticacao)
└── static/
    └── js/                # (assets estaticos)
```

---

## Gerar executavel / Build Standalone

Para distribuir sem precisar de Python instalado:

```bash
python build.py
```

Gera em `dist/second-monitor/` um executavel standalone.

> Generates a standalone executable in `dist/second-monitor/`.

---

## Arquitetura / Architecture

```
                          rede local / LAN
                               |
  +----------------------------+----------------------------+
  |                                                         |
  |  PC Principal (servidor)                                |
  |  +----------------------------------------------------+ |
  |  | app.py (Flask)                                     | |
  |  |                                                    | |
  |  |  GET /           -> index.html                     | |
  |  |  GET /stream     -> MJPEG (capture.py + encoder.py)| |
  |  |  GET /api/monitors -> lista de monitores           | |
  |  |  POST /api/input -> input_handler.py -> pyautogui  | |
  |  |                                                    | |
  |  |  capture.py:  mss.grab() -> screenshot             | |
  |  |  encoder.py:  cv2.imencode() -> JPEG               | |
  |  |  cursor.py:   GetCursorInfo() -> desenha cursor    | |
  |  +----------------------------------------------------+ |
  |                                                         |
  +---------------------------------------------------------+
                               |
                          HTTP / Wi-Fi
                               |
  +---------------------------------------------------------+
  |                                                         |
  |  Notebook (cliente)                                     |
  |  +----------------------------------------------------+ |
  |  | Browser                                            | |
  |  |                                                    | |
  |  |  <img src="/stream">     <- recebe frames MJPEG    | |
  |  |  fetch("/api/input")    -> envia mouse/teclado     | |
  |  |  mousemove/click/keydown -> captura eventos        | |
  |  +----------------------------------------------------+ |
  |                                                         |
  +---------------------------------------------------------+
```

---

## Tecnologias / Tech Stack

| Tecnologia | Uso |
|---|---|
| [Flask](https://flask.palletsprojects.com) | Servidor web |
| [mss](https://github.com/BoboTiG/python-mss) | Captura de tela cross-platform |
| [OpenCV](https://opencv.org) | Encoding JPEG rapido (libjpeg-turbo) |
| [pyautogui](https://github.com/asweigart/pyautogui) | Controle de mouse/teclado |
| [NumPy](https://numpy.org) | Manipulacao de arrays de pixels |

---

## Troubleshooting

<details>
<summary><b>O notebook nao consegue acessar o servidor</b></summary>

1. Verifique se estao na **mesma rede Wi-Fi**
2. Teste com `ping [IP-do-PC]` no notebook
3. Verifique o firewall: `python install.py` configura automaticamente
4. Se o Windows bloqueou o Python: abra `wf.msc`, va em **Regras de Entrada**, e delete regras que bloqueiam `python.exe`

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
<summary><b>Cores distorcidas no stream</b></summary>

Verifique se esta usando `opencv-python-headless` (e nao `Pillow`). Rode:
```bash
pip install opencv-python-headless
```

</details>

---

## Licenca / License

[MIT License](LICENSE) - Use como quiser.

> [MIT License](LICENSE) - Use it however you want.
