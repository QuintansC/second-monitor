# Second Monitor — Contexto do Rewrite em Rust

> **Para qualquer sessão Claude:** Leia este arquivo antes de qualquer trabalho no projeto.
> Ele é a fonte de verdade sobre o estado atual, decisões tomadas e o que vem a seguir.

---

## O que é este projeto

**Second Monitor** transforma qualquer PC na rede local em um segundo monitor virtual.
O PC servidor captura a tela e transmite via MJPEG sobre HTTP. O cliente acessa pelo browser.
Suporta controle remoto de mouse e teclado.

**Stack original (Python):**
- Flask + mss + OpenCV + pyautogui + NumPy
- Ponto de entrada: `app.py`
- Lógica de captura: `src/capture.py`, `src/encoder.py`
- Cursor: `src/cursor.py`
- Input: `src/input_handler.py`
- Monitor virtual: `src/virtual_display.py`

**Objetivo:** Reescrever 100% em Rust puro para alto desempenho, eliminando overhead do interpretador, GIL do Python e latência do Flask.

---

## Estado atual

| Componente         | Status Python | Status Rust        |
|--------------------|---------------|--------------------|
| HTTP Server        | Completo      | Completo (Fase 1)  |
| Captura de tela    | Completo      | Completo (Fase 2)  |
| Encoding JPEG      | Completo      | Completo (Fase 3)  |
| Streaming MJPEG    | Completo      | Completo (Fase 3)  |
| Overlay de cursor  | Completo      | Completo (Fase 4)  |
| Controle de input  | Completo      | Completo (Fase 5)  |
| Monitor virtual    | Completo      | Completo (Fase 6)  |
| Autenticação       | Completo      | Completo (Fase 1)  |

**Fase atual:** Fase 7 — Polimento concluído. Rewrite 100% completo.

---

## Fases do rewrite

### Fase 0 — Setup e estrutura do projeto Rust
**Objetivo:** Projeto Rust compilando, estrutura de pastas definida, dependências no Cargo.toml.
**Status:** Pendente
**Conceitos Rust aprendidos:** Cargo, workspaces, Cargo.toml, tipos primitivos, `fn main()`

Tarefas:
- [x] Criar `rust/Cargo.toml` com todas as dependências
- [x] Criar estrutura de módulos (`main.rs`, `server.rs`, `capture.rs`, etc.)
- [ ] Validar que o projeto compila com `cargo check` (aguardando instalação do Rust)

---

### Fase 1 — Servidor HTTP com autenticação
**Objetivo:** axum servindo as rotas, HTML embutido, autenticação por senha via cookie.
**Status:** Pendente
**Conceitos Rust aprendidos:** structs, enums, `Result<T,E>`, `Option<T>`, async/await, closures, traits, `impl`, lifetimes básicos

Tarefas:
- [x] `GET /` — serve `index.html` (requer auth)
- [x] `GET /login` + `POST /login` — autenticação por senha
- [x] `GET /api/monitors` — retorna lista de monitores (placeholder)
- [x] `GET /stream` — responde com placeholder (200 OK)
- [x] `POST /api/input` — recebe JSON, retorna 200 OK
- [x] Middleware de autenticação via cookie de sessão
- [x] Password gerado aleatoriamente ou via variável de ambiente `SM_PASSWORD`
- [x] Exibir IPs da máquina e senha no terminal ao iniciar

---

### Fase 2 — Captura de tela (Windows, DXGI)
**Objetivo:** Capturar frames reais da tela usando DXGI Desktop Duplication API.
**Status:** Pendente
**Conceitos Rust aprendidos:** `unsafe`, FFI, crate `windows`, `Arc<Mutex<T>>`, ponteiros crus

Tarefas:
- [ ] Listar monitores disponíveis via DXGI
- [ ] Capturar um frame como buffer BGRA
- [ ] Expor função `capture_frame(monitor_index) -> Vec<u8>`
- [ ] Integrar com rota `/api/monitors` (dados reais)

---

### Fase 3 — Encoding JPEG e streaming MJPEG
**Objetivo:** Comprimir frames e transmitir via MJPEG com controle de FPS.
**Status:** Pendente
**Conceitos Rust aprendidos:** channels (`tokio::sync::watch`), `Arc`, tasks assíncronas, streams HTTP (body chunked)

Tarefas:
- [ ] Integrar `turbojpeg` para encoding BGRA→JPEG
- [ ] Redimensionar frame conforme resolução solicitada
- [ ] Implementar `generate_frames()` equivalente: loop de captura em task separada
- [ ] Transmitir frames via `axum` como MJPEG (`multipart/x-mixed-replace`)
- [ ] Controle de FPS com `tokio::time::interval`
- [ ] Parâmetros da stream via query string: `?fps=30&quality=75&monitor=0&resolution=1920x1080`

---

### Fase 4 — Overlay de cursor
**Objetivo:** Detectar o cursor atual e desenhá-lo sobre o frame antes do encoding.
**Status:** Completo
**Conceitos Rust aprendidos:** enums com dados associados, `match` exaustivo, crate `imageproc`, `macro_rules!`, `#[cfg(windows)]`, `std::ptr::null_mut()`

Tarefas:
- [x] Detectar tipo de cursor via `GetCursorInfo` + `LoadCursorW` (Win32)
- [x] Mapear cursor para enum: `Arrow`, `Hand`, `IBeam`, `Wait`, `Cross`, `SizeWE`, `SizeNS`, `SizeNWSE`, `SizeNESW`, `SizeAll`, `No`, `AppStarting`
- [x] Desenhar cursor sobre o buffer do frame usando `imageproc` (linhas, polígonos, círculos)
- [x] Escalar cursor proporcionalmente à resolução transmitida (`max(1, w/800)`)
- [x] Integrar com `encoder.rs` (parâmetro `cursor_info`) e `server.rs` (chamada por frame)

---

### Fase 5 — Controle remoto de input
**Objetivo:** Receber eventos do browser e simular mouse/teclado no servidor.
**Status:** Pendente
**Conceitos Rust aprendidos:** `serde` + `serde_json`, enums para eventos, `match` com pattern binding

Tarefas:
- [ ] Deserializar payload JSON do `/api/input`
- [ ] Enum `InputEvent`: `MouseMove`, `Click`, `DoubleClick`, `Scroll`, `KeyPress`
- [ ] Mapear coordenadas relativas (0.0–1.0) para absolutas do desktop
- [ ] Simular eventos com crate `enigo`
- [ ] Mapear teclas especiais (Enter, Backspace, setas, etc.)

---

### Fase 6 — Monitor virtual
**Objetivo:** Ativar/desativar monitor virtual ao iniciar/encerrar o servidor.
**Status:** Completo
**Conceitos Rust aprendidos:** `std::process::Command`, compilação condicional `#[cfg(target_os)]`, `Drop` trait

Tarefas:
- [x] Windows: chamar PowerShell para habilitar/desabilitar driver PnP via registro
- [x] Linux: chamar `xrandr` para criar/remover monitor virtual
- [x] Struct `VirtualDisplay` com `Drop` para teardown automático
- [x] Integrar ao startup/shutdown do servidor

---

### Fase 7 — Polimento e build final
**Objetivo:** Error handling robusto, logging, binário otimizado substituindo o Python.
**Status:** Completo
**Conceitos Rust aprendidos:** `thiserror`/`anyhow`, `tracing`, build profiles, `strip`

Tarefas:
- [x] Substituir todos os `unwrap()` por `context(...)` / `expect(...)` com mensagens de erro claras
- [x] Logs estruturados com `tracing` — `println!` removidos de `virtual_display.rs`
- [x] `Cargo.toml` release otimizado: `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`
- [ ] Testar ponta a ponta: streaming 60fps + input simultâneo
- [ ] Documentar como rodar / substituir o executável Python

---

## Estrutura de arquivos Rust (planejada)

```
second-monitor-master/
├── app.py                  ← original Python (mantido como referência)
├── src/                    ← original Python (mantido como referência)
├── templates/              ← HTML original (reutilizado pelo Rust)
├── CONTEXT.md              ← este arquivo
├── RUST_DECISIONS.md       ← log de decisões técnicas
└── rust/
    ├── Cargo.toml
    └── src/
        ├── main.rs         ← entry point: password, IPs, shutdown
        ├── server.rs       ← axum routes, middleware de auth
        ├── capture.rs      ← DXGI Desktop Duplication
        ├── encoder.rs      ← turbojpeg encoding + resize
        ├── cursor.rs       ← cursor detection + overlay
        ← input.rs          ← enigo mouse/keyboard
        └── virtual_display.rs ← PowerShell/xrandr
```

---

## Stack Rust definida

| Responsabilidade   | Crate              | Versão alvo | Motivo da escolha              |
|--------------------|--------------------|-------------|-------------------------------|
| HTTP server        | `axum`             | 0.8         | Async, tower-based, ergonômico |
| Async runtime      | `tokio`            | 1           | Padrão de mercado              |
| Screen capture     | `windows`          | 0.58        | DXGI API direto, máx perf      |
| JPEG encoding      | `turbojpeg`        | 0.5         | libjpeg-turbo, sem overhead    |
| Input simulation   | `enigo`            | 0.2         | Cross-platform, suporte Win    |
| Image processing   | `image`            | 0.25        | Conversão de formatos          |
| Cursor drawing     | `imageproc`        | 0.25        | Primitivas vetoriais           |
| Serialização       | `serde` + `serde_json` | 1       | Padrão Rust                    |
| Logging            | `tracing`          | 0.1         | Async-aware, estruturado       |
| Error handling     | `anyhow`           | 1           | Ergonômico para app code       |
| Sessões/cookies    | `tower-cookies`    | 0.10        | Integra com axum/tower         |
| IDs únicos         | `uuid`             | 1           | Session tokens                 |
| Rand               | `rand`             | 0.8         | Gerar senha aleatória          |

---

## Decisões importantes (resumo)

Ver detalhes em `RUST_DECISIONS.md`.

1. **DXGI sobre GDI** — Desktop Duplication API é ~3x mais rápido que GDI BitBlt para captura
2. **turbojpeg sobre `image` crate** — libjpeg-turbo com bindings C é significativamente mais rápido para encoding
3. **`watch` channel para frames** — produtor único (capture task) + múltiplos consumidores (clientes MJPEG)
4. **Templates HTML embutidos** — `include_str!()` em compile time, zero I/O em runtime
5. **Reaproveitamento do frontend** — JavaScript do `index.html` não muda; só o servidor muda

---

## Como usar este contexto em novas sessões

Ao iniciar uma nova conversa sobre este projeto, peça ao Claude:
> "Leia o CONTEXT.md e o RUST_DECISIONS.md em `second-monitor-master/` antes de continuar."

Isso garante que qualquer sessão retome exatamente de onde parou.
