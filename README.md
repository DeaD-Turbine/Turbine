# Turbine

**Um launcher e um motor para jogar no PC, com placa NVIDIA RTX, a cópia de Xbox Series que você tem, com foco em
desempenho.** O motor é o do [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), atualizado. O launcher
nasceu do [AconteseNvidia](https://github.com/Rafa23xz/AconteseNvidia). O que o Turbine muda está em
[O que é nosso](#o-que-é-nosso).

> **Nada do jogo é distribuído aqui** ([docs/asset-policy.md](docs/asset-policy.md)). Você precisa da **sua** cópia do
> jogo (Xbox Series, versão 1.0.2.1).

## Requisitos

- Windows 11, 64 bits.
- GPU NVIDIA RTX. Geração de quadros 2x numa RTX 40; mais de 2x só numa RTX 50.

## O que é nosso

- **Motor atualizado.** É o VIctory-NVIDIA até f4608f0, de 28/11/2026, com o tradutor de shaders novo, a pilha de
  memória e o mouse e teclado. Por cima vai o pacote da thread de envio do VIctory Brasil:
  - `VICTORY_LAND_ASIDE`: as listas que pousam são resetadas pela thread auxiliar.
  - `VICTORY_LIST_CLOSED_POOL`: as listas são fechadas antes, fora da thread de envio.

  O `VICTORY_PRELUDE_AHEAD` saiu, porque o motor novo reaproveita os prelúdios entre listas.
- **O launcher passa o que o `victory play` novo liga.** São estas chaves:
  - `VICTORY_TEXSPK_PASS_MS` e `VICTORY_PASSES_HOT`;
  - `VICTORY_HELPER_PRIORITY`;
  - a pilha de memória: `VICTORY_SLOT_EVICT`, `VICTORY_ALLOCATOR_TRIM` e `VICTORY_BUDGET_PACK`.
- **Partida de aquecimento.** Com a geração de quadros pronta, a primeira partida de um motor novo fica presa em 14
  fps. Por isso ela joga 10 segundos no mundo e reinicia sozinha uma vez. A marca fica em `<dados>\warmed`.
- **Nome, ícone e atualizações próprios.** Enquanto o Turbine não tiver Releases próprias, o launcher não procura nem
  instala versão nova.
- **Compatível com uma instalação do AconteseNvidia na mesma pasta.** Sem `Turbine.toml`, o launcher lê o
  `AconteseNvidia.toml`, com os caminhos que ele guarda. Assim os shaders, os saves e as configurações continuam onde
  estão.

## Compilar

Com o Rust do `rust-toolchain.toml` e o Visual Studio Build Tools (MSVC):

```
cargo build --release -p victory -p turbine
```

Saem `target/release/victory.exe` (o motor) e `target/release/Turbine.exe` (o launcher).

O cache de shaders é amarrado a um hash das fontes de `crates/victory-shader`, do `Cargo.lock` e do
`rust-toolchain.toml` (`crates/victory-gpu/build.rs`). Mudar o tradutor ou as dependências pede um novo preparo de
shaders. Mexer no resto do motor não pede.

## Onde fica cada parte

- `apps/victory`: o motor (`victory.exe`), com a linha de comando, o `play` e o `preload`.
- `crates/victory-gpu`: os comandos e a memória da GPU do console traduzidos para o D3D12 do PC, o menu F1 e o
  painel F3.
- `crates/victory-shader`: a tradução dos shaders do console.
- `crates/victory-loader`, `victory-hle` e `victory-pe`: rodam o executável do jogo e a API do sistema que ele chama.
- `crates/victory-game`, `victory-formats`, `victory-pipeline` e `victory-core`: o que é específico do jogo, os
  formatos, as conversões em cache e a base comum.
- `apps/turbine`: o launcher.

## Usar

1. Ponha o `Turbine.exe` numa pasta qualquer (pode ser a do jogo) e, dentro dela, o `victory.exe` em `engine\`.
2. Abra o **Turbine** e vá em **INSTALAÇÃO**:
   - **ESCOLHER PASTA**: a pasta do jogo, a que tem `game_scarlett_master.exe`.
   - **BAIXAR DA NVIDIA**: os arquivos oficiais do DLSS e da geração de quadros, conferidos pela assinatura.
   - **PREPARAR SHADERS**: traduz os shaders antes de jogar.
3. **INÍCIO → JOGAR**. No jogo, **F1** abre as configurações e **F3** mostra os números.

Tudo fica na pasta do launcher:
- a configuração da instalação: `Turbine.toml`;
- o motor: `engine\victory.exe`;
- saves, logs, cache de shaders, arquivos da NVIDIA e as configurações do F1: em `turbine\`.

## Créditos

O Turbine é feito do trabalho de muita gente. O histórico do Git está inteiro.

- **[AconteseNvidia](https://github.com/Rafa23xz/AconteseNvidia)**, de Rafa23xz (VIctory Brasil): o launcher de que o
  do Turbine nasceu e o pacote da thread de envio.
- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**, de trustno1-coder: o motor, com o DLSS, a
  geração de quadros, o menu F1 e o painel F3. Por ele vêm:
  - **[foxhound](https://github.com/readmet3xt-lab/foxhound)**, de readmet3xt-lab
    ([docs/README-foxhound.md](docs/README-foxhound.md));
  - **[VIctory](https://github.com/Marvisak/VIctory)**, de Marvisak e contribuidores: o carregador, os serviços do
    runtime, o back end Direct3D 12 e o recompilador de shaders;
  - a pilha de memória de skornuta
    ([skornuta/victory-memory-stack](https://github.com/skornuta/victory-memory-stack));
  - o mouse e teclado de ItsMK1 (ItsMK1/VIctory-MnK-patches);
  - **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**
    ([docs/README-fxceless.md](docs/README-fxceless.md)),
    **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**,
    **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**, **[DexNom/VIctory](https://github.com/DexNom/VIctory)**,
    **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)** e os outros que o README do
    foxhound cita;
  - Leonida, Kelvaroq, Neptune e o [XCL](https://github.com/ivall/xcl), de ivall. O carregador traz código portado do
    XCL (ver Licença).
- O NVIDIA Streamline, o DLSS e o Reflex são da NVIDIA, sob as licenças dela, e são baixados direto do repositório
  oficial.
- Boa parte do código foi escrita com [Claude Code](https://claude.com/claude-code).

## Licença

GPL-3.0-or-later ([LICENSE](LICENSE)), como o VIctory, o foxhound, o VIctory-NVIDIA e o AconteseNvidia. O único
arquivo fora dessa licença está indicado em [docs/asset-policy.md](docs/asset-policy.md). O carregador traz código
portado do [XCL](https://github.com/ivall/xcl) (GPL-2.0-only), declarado no cabeçalho de
`crates/victory-loader/src/console_insn.rs` e `console_insn_decode.rs`.

O Turbine não é afiliado à Rockstar Games, à Take-Two, à Microsoft nem à NVIDIA. Todas as marcas pertencem aos seus
donos.
