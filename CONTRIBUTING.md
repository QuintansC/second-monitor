# Contributing / Contribuindo

Obrigado por querer contribuir! Aqui vai um guia rapido.

> Thanks for wanting to contribute! Here's a quick guide.

---

## Como contribuir / How to contribute

### 1. Fork + Clone

```bash
git clone https://github.com/SEU_USUARIO/second-monitor.git
cd second-monitor
python install.py
```

### 2. Crie uma branch

```bash
git checkout -b minha-feature
```

### 3. Faca suas alteracoes

- Mantenha o codigo simples e legivel
- Teste no Windows E Linux se possivel
- Siga o estilo do codigo existente (sem frameworks de lint)

### 4. Teste

```bash
python app.py
# Abra no browser e verifique se tudo funciona
```

### 5. Commit + PR

```bash
git add .
git commit -m "feat: descricao curta da mudanca"
git push origin minha-feature
```

Abra um Pull Request no GitHub.

---

## O que contribuir / What to contribute

Algumas ideias:

- **Audio streaming** - Transmitir audio do sistema junto com o video
- **Melhor performance** - WebRTC, compressao mais eficiente
- **Touch input** - Suporte a telas touch no notebook
- **Auto-discovery** - Detectar o servidor automaticamente na rede (mDNS/Zeroconf)
- **Tray icon** - Icone na bandeja do sistema ao inves de terminal
- **Drag & drop** - Arrastar arquivos entre os monitores
- **Suporte macOS** - Adaptar captura e virtual display para Mac

---

## Estrutura / Structure

```
app.py           <- ponto de entrada, rotas Flask
src/
  capture.py     <- captura de tela (mss)
  encoder.py     <- screenshot -> JPEG (OpenCV)
  cursor.py      <- detecta e desenha o cursor do Windows
  input_handler.py <- traduz eventos do browser -> pyautogui
  virtual_display.py <- liga/desliga monitor virtual
templates/
  index.html     <- toda a UI (HTML + CSS + JS inline)
```

## Regras simples

1. Sem dependencias desnecessarias
2. Cross-platform quando possivel
3. Commits em ingles com prefixo (`feat:`, `fix:`, `chore:`)
4. PRs pequenos e focados
