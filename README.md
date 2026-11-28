# AconteseNvidia

**Fork do [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) feito para deixar o VIctory mais fácil
de usar, com foco em desempenho e melhorias.** O VIctory-NVIDIA, de trustno1-coder, é a linhagem do
[VIctory](https://github.com/Marvisak/VIctory) afinada para placas NVIDIA. Este fork mantém tudo o que ele faz e
acrescenta:

- **Um launcher de verdade** (`apps/acontese`, `AconteseNvidia.exe`): um app nativo do Windows que instala, configura e
  abre o jogo. Ele faz o seguinte:
  - escolhe a pasta do jogo;
  - baixa os arquivos oficiais do DLSS e da geração de quadros direto da NVIDIA;
  - prepara os shaders com barra de progresso;
  - guarda as mesmas configurações do menu F1 do jogo, no mesmo arquivo.

  A capa é a arte da **sua** cópia do jogo, lida da pasta dela.
- **Desempenho**: o pacote da thread de envio do VIctory Brasil, atrás de chaves que o motor deixa desligadas e o
  launcher liga. São elas:
  - `VICTORY_LAND_ASIDE`: reset e devolução das listas na thread auxiliar;
  - `VICTORY_PRELUDE_AHEAD`: prelúdio resetado junto da lista;
  - `VICTORY_LIST_CLOSED_POOL`: listas fechadas antes, fora da thread de envio.
- **Segurança**: só arquivos oficiais, do repositório da NVIDIA
  ([NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline), v2.14.16), usados só com a assinatura digital da
  NVIDIA conferida. O MFG Unlocker e os downloaders do `victory play` ficam desligados.

> **Nada do jogo é distribuído aqui** ([docs/asset-policy.md](docs/asset-policy.md)). Você precisa da **sua** cópia do
> jogo (Xbox Series, versão 1.0.2.1).

## Requisitos

- Windows 11, 64 bits.
- GPU NVIDIA RTX. Geração de quadros: 2x numa RTX 40; mais de 2x só numa RTX 50 (o motor usa o máximo que a placa
  aceita).

## Compilar

Com o Rust do `rust-toolchain.toml` e o Visual Studio Build Tools (MSVC):

```
cargo build --release -p victory -p acontese
```

Saem `target/release/victory.exe` (o motor) e `target/release/AconteseNvidia.exe` (o launcher).

## Editar o motor (código aberto)

O código inteiro do motor e do launcher está aqui, sob a GPL. Cada Release traz o da versão dela: o **Source code** da
página da Release, montado pela tag, é o mesmo dos exes do zip. O launcher abre esse código em **ATUALIZAÇÕES →
CÓDIGO ABERTO**. Onde fica cada parte:

- `apps/victory`: o motor (`victory.exe`), com a linha de comando, o `play` e o `preload`;
- `crates/victory-gpu`: os comandos e a memória da GPU do console traduzidos para o D3D12 do PC, o menu F1 e o painel F3;
- `crates/victory-shader`: a tradução dos shaders do console;
- `crates/victory-loader`, `victory-hle`, `victory-pe`: rodar o executável do jogo e a API do sistema que ele chama;
- `crates/victory-game`, `victory-formats`, `victory-pipeline`, `victory-core`: o que é específico do jogo, formatos,
  conversões em cache e a base comum;
- `apps/acontese`: o launcher.

Para testar o seu motor, compile (`cargo build --release -p victory`) e, no launcher, vá em **INSTALAÇÃO → MOTOR →
ESCOLHER PASTA** e aponte para a pasta do seu `victory.exe` (por exemplo `target\release`). Para voltar ao motor que veio
no zip, escolha a pasta do launcher.

Os shaders preparados valem enquanto o **tradutor** não muda. O cache do motor é amarrado a um hash, e não ao exe.
Esse hash é feito das fontes de `crates/victory-shader`, do `Cargo.lock` e do `rust-toolchain.toml`
(`crates/victory-gpu/build.rs`). Mexer no resto do motor não pede preparo novo; mudar dependências pede.

Para contribuir, faça um fork e mande um pull request para a branch `acontese-nvidia`. As atualizações automáticas
saem das Releases deste repositório e são assinadas pela chave de quem publica. Um fork que quiser as próprias
atualizações gera o par com `AconteseNvidia.exe --gerar-chave <pasta>` e troca `REPO` e `CHAVE_PUBLICA` em
`apps/acontese/src/atualizar.rs`.

## Usar

1. Numa pasta qualquer (pode ser a do jogo), ponha o `AconteseNvidia.exe` e, dentro dela, o `victory.exe` em `engine\`.
2. Abra o **AconteseNvidia** e vá em **INSTALAÇÃO**:
   - **ESCOLHER PASTA**: a pasta do seu jogo (a que tem `game_scarlett_master.exe`). Se o launcher estiver dentro dela,
     ele acha sozinho;
   - **BAIXAR DA NVIDIA**: ~35 MB do repositório oficial (só os arquivos usados), conferidos pela assinatura;
   - **PREPARAR SHADERS**: traduz os shaders antes de jogar (alguns minutos, uma vez por versão), com a porcentagem e o
     tempo que falta.
3. **INÍCIO** → **JOGAR**. Com o jogo aberto, o launcher fecha sozinho (fica aberto se o jogo cair logo ao abrir, para
   mostrar o erro, ou se houver um download ou preparo em andamento).

- **No jogo**: **F1** abre as mesmas configurações do launcher; **SAVE AND RESTART NOW** reabre o jogo pelo launcher;
  **F3** mostra o painel de números.
- **No launcher**: mouse, teclado (setas, Enter, Esc) ou controle de Xbox (direcional, A, B, LB/RB).
- **Arquivos**: tudo fica na pasta do launcher, que é portátil (mover ou copiar a pasta leva tudo junto):
  - configuração da instalação: `AconteseNvidia.toml`, ao lado do exe (o que está dentro da pasta é guardado relativo
    a ela);
  - motor: `engine\victory.exe`;
  - saves e logs: `acontese\dados\` (um log por partida e por preparo, em `acontese\dados\logs\`);
  - cache de shaders: `acontese\cache\`;
  - arquivos da NVIDIA: `acontese\nvidia\`;
  - configurações (as mesmas do F1): `acontese\config\acontese.txt`.

  Na **INSTALAÇÃO** cada uma pode ir para outra pasta (**ESCOLHER**). **TRAZER TUDO PARA A PASTA DO LAUNCHER** move
  para cá o que estiver fora, com os shaders preparados e os saves. Quem vem da v0.2.2 ou anterior continua com as pastas
  que já usava.

## Atualizações

Pelas [Releases](https://github.com/Rafa23xz/AconteseNvidia/releases) deste repositório no GitHub: o launcher confere a versão nova, baixa o pacote e só
instala se a assinatura do pacote bater com a chave pública embutida nele. O launcher novo entra no lugar do exe e o
motor no lugar do que o launcher usa. Os shaders preparados continuam valendo: o preparo é amarrado ao build do motor
(a data de compilação gravada no exe), não à data do arquivo, e um motor igual nem é regravado.

## Créditos

Este fork é feito do trabalho de muita gente; o histórico do Git está inteiro.

- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**, de trustno1-coder: a base deste fork, com o
  DLSS, a geração de quadros, o menu F1, o painel F3 e tudo o que o README dele conta
  ([docs/README-VIctory-NVIDIA.md](docs/README-VIctory-NVIDIA.md)). Por ele vêm:
  - **[foxhound](https://github.com/readmet3xt-lab/foxhound)**, de readmet3xt-lab: a base do VIctory-NVIDIA desde
    2026-11-26 ([docs/README-foxhound.md](docs/README-foxhound.md));
  - **[VIctory](https://github.com/Marvisak/VIctory)**, de Marvisak e contribuidores: o carregador, os serviços do
    runtime, o back end Direct3D 12 e o recompilador de shaders;
  - **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**
    ([docs/README-fxceless.md](docs/README-fxceless.md)),
    **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**,
    **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**, **[DexNom/VIctory](https://github.com/DexNom/VIctory)**,
    **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)** e os outros que o README do
    foxhound cita;
  - Leonida, Kelvaroq, Neptune e o [XCL](https://github.com/ivall/xcl), de ivall: projetos que o VIctory-NVIDIA
    comparou e dos quais trouxe o que aprendeu. O carregador traz código portado do XCL (ver Licença);
  - quem mandou pull requests ao VIctory-NVIDIA: esse trabalho está no histórico.
- **VIctory Brasil**: o launcher AconteseNvidia e o pacote da thread de envio.
- O NVIDIA Streamline, o DLSS e o Reflex são da NVIDIA, sob as licenças dela, e são baixados direto do repositório
  oficial.
- Boa parte do código, aqui e no VIctory-NVIDIA, foi escrita com [Claude Code](https://claude.com/claude-code).

## Licença

GPL-3.0-or-later ([LICENSE](LICENSE)), como o VIctory, o foxhound e o VIctory-NVIDIA. O único arquivo fora dessa
licença está indicado em [docs/asset-policy.md](docs/asset-policy.md). O carregador traz código portado do
[XCL](https://github.com/ivall/xcl) (GPL-2.0-only), declarado no cabeçalho de
`crates/victory-loader/src/console_insn.rs` e `console_insn_decode.rs`.

O AconteseNvidia não é afiliado à Rockstar Games, à Take-Two, à Microsoft nem à NVIDIA. Todas as marcas pertencem aos
seus donos.
