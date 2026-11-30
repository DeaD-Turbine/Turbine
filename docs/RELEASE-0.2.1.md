# Turbine 0.2.1 — texturas que não somem mais

Esta versão ataca o maior problema visual da 0.2.0: texturas pretas ou que sumiam (chão, barba e olhos do personagem, objetos comprados, roupas) em sessões longas numa placa de 8 GB. O carregamento de textura ficou bem melhor, com muito menos coisa preta na tela e nos personagens. **O preço, por enquanto, são mais engasgos e menos FPS**, que vamos atacar nas próximas versões.

## PC testado

| | |
|---|---|
| Placa de vídeo | NVIDIA GeForce RTX 4060 Ti 8 GB, driver 621.24 |
| Processador | AMD Ryzen 9 5900XT (16 núcleos / 32 threads) |
| Memória | 32 GB |
| Sistema | Windows 11 (build 26300) |
| Monitor | 2560x1440, 179 Hz |

Configuração jogada: a mesma da 0.2.0 (Series S, 1080p para 1440p, DLSS Desempenho, geração de quadros 3x com o MFG Unlocker, Reflex sem baixa latência, VRAM para texturas 80%, luz na água desligada).

## Resultado

Medido em partidas de 30/11, na rua:

| | 0.2.0 + margem (32 min) | 0.2.1 (15,5 min) |
|---|---|---|
| FPS base (quadros do jogo), mediana | 19,8 | **17,0** |
| FPS na tela com geração 3x, média | 54,0 | **44,8** |
| Segundos com engasgo (p95 > 1,5x a mediana) | 28% | **41%** |
| Preparo de cada quadro na CPU, mediana / p90 | 49,7 / 71,7 ms | 59,5 / 81,6 ms |
| Texturas movidas para a memória do PC | — | 169.974 (18,1 GB no total, ao longo da partida) |
| Travamentos / crashes | nenhum | **nenhum** |

**Leitura honesta:**
- Na tela, a diferença é clara: as texturas que ficavam pretas por minutos agora aparecem, e quando uma some ela volta em pouco tempo.
- O custo também é claro: perdemos cerca de 15% de FPS e os engasgos aumentaram.
- As partidas não foram no mesmo trajeto nem com a mesma duração, então os números são uma comparação aproximada.
- O contador de "texturas esperando memória" ficou maior nesta partida (mediana 59, antes 5), mesmo com menos textura preta na tela. Ainda não explicamos essa diferença; ela entra na próxima investigação.

## O que mudou

### Textura nova não espera mais a placa ter espaço
- **Antes:** com a placa cheia, uma textura nova ficava esperando enquanto a placa continuasse cheia. Numa sessão de 33 min isso aconteceu em 92% do tempo, e o resultado eram objetos e roupas sem textura.
- **Agora:** se não há espaço na placa, a textura é criada na memória do PC, que a placa lê pela porta PCIe. É o que ports de PC fazem: mostrar a textura mais devagar em vez de não mostrar nada.
- A memória do PC só é usada enquanto estiver abaixo de 70% do que o Windows reserva para a placa.
- `VICTORY_TEXTURE_SPILL=0` desliga.

### Texturas frias saem da placa
- **O que medimos:** cerca de 16 mil texturas, 1,6 GB da placa, estavam lá sem que nenhum shader as lesse.
- **O que o motor faz agora:** com a placa acima de 85%, ele move essas texturas para a memória do PC. A cópia nova é criada numa thread própria, a cópia placa→PC roda na própria placa antes do primeiro comando do quadro, e as vagas são apontadas para a cópia nova.
- **Por que é seguro:** nenhuma vaga fica vazia. A tentativa antiga (`VICTORY_SAMPLED_EVICT`) apagava vagas e causava piscadas e travamentos.
- `VICTORY_TEXTURE_DEMOTE=0` desliga.

### Buracos dos blocos com margem segura
- A margem dos buracos ficou em 512 MB abaixo do orçamento da placa.
- Com 64 MB, a placa passava do orçamento e o chão e a barba ficavam pretos.

### Vigia de travamento
- Se o motor ficar 5 s sem enviar quadro, o log registra em que etapa ele estava.
- Isso serve para acharmos a causa se o jogo voltar a travar.

## Testes feitos

**Deu certo e ficou:**
- Texturas criadas na memória do PC: a fila parou de ficar presa (texturas devidas há até 24 mil quadros passaram a entrar em ~15 quadros).
- Texturas frias movidas para a memória do PC: muito menos textura preta, segundo a avaliação em jogo.
- Teste de placa: a cópia placa→PC roda até o fim, sem erro no dispositivo.

**Deu errado e foi corrigido:**
- **O jogo fechava ao abrir:** a placa recusa barreiras de aliasing em texturas da memória do PC (`E_INVALIDARG`). Agora essas texturas pulam a barreira, e um teste de placa prova o erro.
- **Margem de 64 MB:** estourava o orçamento. Subiu para 512 MB.
- **Primeira versão da troca de texturas:**
  - criava as cópias na thread de envio, o que levou a 40% de segundos com engasgo;
  - o jogo travou depois de 11 min: ficou 30 s sem quadro e o vigia do próprio jogo o derrubou;
  - foi o mesmo padrão dos dois crashes de 29/11 com o `SAMPLED_EVICT`;
  - a criação das cópias foi para uma thread própria, e a partida de teste (15,5 min) não teve travamento.

## Problemas conhecidos
- **Engasgos e FPS menor:** o custo atual de manter as texturas carregadas. Vai ser melhorado mais para frente.
- **Às vezes uma textura ainda fica preta por instantes** (a barba, por exemplo), mas aparece logo.
- **Carros verdes** em algumas sessões (o mesmo bug existe em outros forks, sem solução).
- **Iluminação bugada** em algumas cenas.
- O log do Streamline repete "Reflex not detected" (só barulho, a geração continua).
- Dois shaders de computação não traduzem (wave64), como antes.

## Para quem já tem o Turbine
- A configuração salva continua valendo.
- Na primeira vez, o Turbine pede uma preparação de shaders, porque a versão mudou.
- Se preferir FPS a texturas, coloque `VICTORY_TEXTURE_DEMOTE=0` na configuração. A textura criada na memória do PC (`VICTORY_TEXTURE_SPILL`) continua ligada.
