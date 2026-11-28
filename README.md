# AconteseNvidia

Fork do [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) (trustno1-coder), a linhagem do
[VIctory](https://github.com/Marvisak/VIctory) para placas NVIDIA, com:

- **Launcher AconteseNvidia** (`apps/acontese`): um executável que faz a instalação, as configurações (as mesmas do
  menu F1 do jogo, no mesmo arquivo), o DLSS e a geração de quadros oficiais da NVIDIA, o preparo dos shaders e abre o
  jogo. Interface própria em WebView2.
- **Pacote da thread de envio do VIctory Brasil**, atrás de chaves que o motor deixa desligadas e o launcher liga:
  `VICTORY_LAND_ASIDE` (reset e devolução das listas na thread auxiliar), `VICTORY_PRELUDE_AHEAD` (prelúdio resetado
  junto da lista) e `VICTORY_LIST_CLOSED_POOL` (listas fechadas antes, fora da thread de envio).
- **Downloads só oficiais**: os arquivos de DLSS e geração de quadros vêm do repositório oficial da NVIDIA
  ([NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline), v2.14.16) e só são usados com a assinatura
  digital da NVIDIA conferida. O MFG Unlocker e os downloaders do `victory play` ficam desligados neste fork.

> **Nada do jogo é distribuído aqui.** Você precisa da **sua** cópia do jogo (Xbox Series, versão 1.0.2.1).

## Requisitos

- Windows 10 ou 11, 64 bits.
- GPU NVIDIA. DLSS: RTX. Geração de quadros: 2x numa RTX 40; mais de 2x só numa RTX 50.
- [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) (já vem no Windows 11).

## Compilar

Com o Rust do `rust-toolchain.toml` e o Visual Studio Build Tools (MSVC):

```
cargo build --release -p victory -p acontese
```

Saem `target/release/victory.exe` (o motor) e `target/release/AconteseNvidia.exe` (o launcher).

## Usar

1. Crie uma pasta, ponha o `AconteseNvidia.exe` nela e o `victory.exe` em `engine\` dentro dela.
2. Abra o **AconteseNvidia** → **INSTALAÇÃO**:
   - **ESCOLHER PASTA**: a pasta do seu jogo (a que tem `game_scarlett_master.exe`);
   - **BAIXAR DA NVIDIA**: ~35 MB do repositório oficial (só os arquivos usados), conferidos pela assinatura;
   - **PREPARAR SHADERS**: traduz os shaders e monta as pipelines antes de jogar (alguns minutos, uma vez por versão).
3. **JOGAR** → **INICIAR**.

No jogo, **F1** abre as mesmas configurações do launcher; **SAVE AND RESTART NOW** reabre o jogo pelo launcher.
**F3** mostra o painel de números.

- Configuração do launcher: `%LOCALAPPDATA%\AconteseNvidia\launcher.toml`.
- Saves e logs: `data\` ao lado do launcher (um log por partida em `data\logs\`).
- Cache de shaders: `cache\`.

## Licença e créditos

GPL-3.0-or-later ([LICENSE](LICENSE)), como o VIctory e o VIctory-NVIDIA. O carregador traz código portado do
[XCL](https://github.com/ivall/xcl) (GPL-2.0-only), declarado no cabeçalho de `crates/victory-loader/src/console_insn.rs`
e `console_insn_decode.rs`.

Créditos: o VIctory e seus contribuidores; AvatarManz (VIctory-7900XTX); codec-d (cool_fox); readmet3xt-lab (foxhound);
trustno1-coder (VIctory-NVIDIA); Belobug; e o VIctory Brasil. O NVIDIA Streamline é da NVIDIA, sob as licenças dela, e é
baixado direto do repositório oficial.

O AconteseNvidia não é afiliado à Rockstar Games, à Take-Two, à Microsoft nem à NVIDIA. Todas as marcas pertencem aos
seus donos.

O README original do VIctory-NVIDIA está em [`docs/README-VIctory-NVIDIA.md`](docs/README-VIctory-NVIDIA.md).
