# Rust Rewrite — Log de Decisões Técnicas

> Registra o **porquê** de cada decisão de arquitetura.
> Atualizar sempre que uma decisão for tomada, revisada ou descartada.

---

## Formato de entrada

```
### [FASE X] Título da decisão
**Data:** YYYY-MM-DD
**Status:** Aceita | Revisada | Descartada
**Alternativas consideradas:** ...
**Decisão:** ...
**Motivo:** ...
**Impacto:** ...
```

---

## Decisões registradas

### [GERAL] Rewrite completo em Rust (sem híbrido Python/Rust via PyO3)
**Data:** 2026-04-11
**Status:** Aceita
**Alternativas consideradas:**
- Manter Flask + reescrever só captura/encoding em Rust via PyO3 (extensão Python)
- Usar Go (boa performance, mais fácil que Rust)
- Manter Python com otimizações (Cython, asyncio, multiprocessing)

**Decisão:** Rewrite 100% em Rust puro.

**Motivo:**
- Objetivo duplo: máxima performance E aprender Rust
- PyO3 esconderia os mecanismos do Rust (ownership, lifetimes) que o usuário quer aprender
- Rust elimina GIL, overhead do interpretador e pausas de GC de uma vez
- Binário único sem dependência de runtime Python

**Impacto:** Maior esforço inicial, mas resultado final é um único executável de ~5MB sem dependências externas.

---

### [FASE 1] axum como servidor HTTP
**Data:** 2026-04-11
**Status:** Aceita
**Alternativas consideradas:**
- `actix-web` — mais maduro, melhor em benchmarks brutos
- `warp` — combinators funcionais, menos ergonômico
- `hyper` direto — muito low-level para este projeto

**Decisão:** `axum` v0.8

**Motivo:**
- Ergonomia superior: extractors tipados, sem macros de procedimento
- Baseado em `tower` — middleware reutilizável (auth, logging, timeout)
- Desenvolvido pelo time tokio — mantido e com bom ecossistema
- Para esta aplicação (streaming + poucos endpoints), a diferença de throughput vs actix é irrelevante

**Impacto:** Código de rotas mais limpo, onboarding mais suave para quem está aprendendo Rust.

---

### [FASE 2] DXGI Desktop Duplication API para captura no Windows
**Data:** 2026-04-11
**Status:** Aceita
**Alternativas consideradas:**
- GDI BitBlt (como o `mss` original usa) — simples, mas lento
- `scap` crate — cross-platform, mas ainda imaturo
- `screenshots` crate — wrapper sobre GDI, mesma limitação
- `win-screenshot` crate — GDI também

**Decisão:** Implementar DXGI Desktop Duplication via crate `windows`

**Motivo:**
- DXGI acessa o framebuffer diretamente da GPU, sem cópia extra pela CPU
- Suporta HDR, múltiplos monitores, e alta taxa de refresh nativamente
- ~3x mais rápido que GDI BitBlt em benchmarks de captura 1080p
- A crate `windows` da Microsoft tem bindings gerados diretamente do SDK

**Impacto:** Código mais complexo (unsafe, COM objects), mas é o caminho de aprendizado mais valioso de FFI em Rust.

**Nota para implementação:** Usar `IDXGIOutputDuplication::AcquireNextFrame()` em loop, mapear textura com `D3D11_MAP_READ`, copiar buffer BGRA.

---

### [FASE 3] Crate `image` para encoding JPEG
**Data:** 2026-04-11
**Status:** Aceita (revisada — turbojpeg descartado por complexidade no Windows)
**Alternativas consideradas:**
- `turbojpeg` (libjpeg-turbo) — 3–5× mais rápido, mas requer instalação manual de libjpeg-turbo no Windows ou cmake/nasm para build from source
- `mozjpeg` — performance similar ao turbojpeg, compila from source via `cc` + cmake
- `zune-jpeg` — puro Rust, ainda em desenvolvimento ativo

**Decisão:** Crate `image` 0.25 (usa `jpeg-encoder` internamente — puro Rust, SIMD via `wide` crate)

**Motivo:**
- Zero dependências de sistema: compila em qualquer Windows sem setup adicional
- Performance adequada para 30fps em 1080p (~15–30ms/frame dependendo da CPU)
- Para atingir 60fps confiável, migrar para turbojpeg/mozjpeg na Fase 7

**Impacto:** Gargalo de performance é o encoder JPEG. Se o usuário precisar de 60fps, o passo seguinte é turbojpeg com libjpeg-turbo instalado via https://libjpeg-turbo.org/Documentation/OfficialBinaries

---

### [FASE 3/4] `spawn_blocking` para encode no stream
**Data:** 2026-04-11
**Status:** Aceita
**Decisão:** `tokio::task::spawn_blocking` envolve `encoder::encode_jpeg` no handler do /stream

**Motivo:**
- `encode_jpeg` é CPU-intensivo (~15–30ms) — executar no thread async bloqueia o runtime tokio
- `spawn_blocking` delega para um thread pool dedicado a trabalho bloqueante
- Os threads async ficam livres para aceitar conexões e transmitir dados

**Impacto:** Melhor throughput com múltiplos clientes simultâneos. Essencial para uso correto do tokio.

---

### [FASE 3] `tokio::sync::watch` para distribuição de frames
**Data:** 2026-04-11
**Status:** Aceita
**Alternativas consideradas:**
- `tokio::sync::broadcast` — múltiplos produtores/consumidores, mantém histórico
- `tokio::sync::mpsc` — fila, consumidor único
- `Arc<Mutex<Option<Frame>>>` com notificação manual

**Decisão:** `tokio::sync::watch`

**Motivo:**
- Semântica perfeita para streaming de vídeo: produtor único (capture task), N consumidores (clientes browser)
- Sempre entrega o frame MAIS RECENTE — se o cliente demorar, ele pula frames em vez de acumular lag
- Zero cópia extra: `watch::Receiver::borrow()` acessa o valor sem clonar

**Impacto:** Clientes lentos não travam a captura. Comportamento natural de streaming ao vivo.

---

### [GERAL] Templates HTML embutidos via `include_str!()`
**Data:** 2026-04-11
**Status:** Aceita
**Alternativas consideradas:**
- Servir arquivos HTML do disco em runtime
- Template engine (`tera`, `askama`) — desnecessário para 2 páginas estáticas
- `rust-embed` crate — para múltiplos assets

**Decisão:** `include_str!("../../templates/index.html")` em compile time

**Motivo:**
- Binário único, sem dependência de arquivos externos
- Templates não mudam em runtime — nenhum motivo para I/O
- Zero overhead: string estática em memória

**Impacto:** Ao modificar o HTML, precisa recompilar. Aceitável para este projeto.

---

### [GERAL] Frontend JavaScript não muda
**Data:** 2026-04-11
**Status:** Aceita

**Decisão:** Reutilizar `templates/index.html` e `templates/login.html` sem alterações.

**Motivo:**
- O frontend se comunica via HTTP padrão (MJPEG + JSON POST)
- A API do servidor Rust mantém os mesmos endpoints e formatos
- Sem necessidade de reescrever ~350 linhas de JS que já funcionam

**Impacto:** Menos trabalho. O valor do rewrite está no servidor, não no cliente.

---

### [FASE 4] OnceLock para cache de handles de cursor
**Data:** 2026-04-11
**Status:** Aceita
**Decisão:** `std::sync::OnceLock<Vec<SendCursor>>` carrega os 12 handles de cursor padrão uma única vez na primeira chamada

**Motivo:**
- `LoadCursorW` para cursores do sistema retorna handles cacheados pelo SO, mas são 12 chamadas por frame
- `OnceLock` elimina as chamadas repetidas; o handle é armazenado no processo
- `HCURSOR` não é `Send/Sync` (wraps `*mut c_void`) → wrapper `SendCursor` com `unsafe impl Send/Sync` é correto porque handles de cursor de sistema são imutáveis durante a vida do processo

**Impacto:** Reduz overhead por frame de 12 syscalls Win32 para uma busca em Vec.

---

## Decisões pendentes (a discutir)

- [ ] **Fase 7 — JPEG performance:** Se necessário 60fps, migrar para `turbojpeg` (instalar libjpeg-turbo) ou `mozjpeg` (compila from source com cmake)
- [ ] **Fase 6 — Monitor virtual no Linux:** Decidir se implementamos xrandr ou focamos só em Windows por ora
- [ ] **Distribuição do binário:** `cargo-bundle`, self-extracting, ou zip manual?
- [ ] **macOS:** Captura requer ScreenCaptureKit (diferente do DXGI)
- [ ] **Autenticação:** Cookie simples com token UUID ou usar `tower-sessions` completo?
