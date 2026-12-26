# Créditos do pacote MyChess 0.1.0-alpha

O MyChess é software livre sob a GPL-3.0-or-later (arquivo `LICENSE`). Código-fonte
completo: <https://github.com/Adriano-Master/mychess>. As dependências Rust e as
licenças delas estão em `LICENSES-THIRD-PARTY.txt`; as licenças das peças, fontes e
ícones embutidos estão em `LICENSES-ASSETS.md`.

## Sons (AGPL-3.0-or-later)

Os quatro pacotes de sons embutidos no executável (`sfx`, `nes`, `futuristic` e
`piano`) são do Lichess, de autoria de **Enigmahack**, sob a licença
**GNU AGPL-3.0-or-later**
(<https://github.com/lichess-org/lila/blob/master/COPYING.md>). Essa licença vale
**somente para esses arquivos de áudio**, não para o código do MyChess. Como os
arquivos são embutidos no executável, quem recebe o binário recebe também uma obra
combinada com material AGPLv3+; a combinação com a GPL-3.0-or-later é permitida pelo
§13 de ambas as licenças. Os arquivos originais e o código-fonte correspondente estão
no repositório do projeto, em `assets/sounds/`, e a decisão está registrada na ADR 0015
(`docs/adr/0015-pacotes-de-sons-e-decodificadores.md`).

## Base e livro de exemplo (copiados para `~/MyChess` na primeira execucao)

| Arquivo | Conteudo | Procedencia |
|---|---|---|
| `Databases/exemplo.si4`, `.sg4`, `.sn4` | 7818 partidas de Magnus Carlsen (so cabecalhos e lances, sem comentarios) | Compilacao fornecida pelo autor do projeto. Eventos online aparecem como `chess.com`, `chess24.com` e `lichess.org` no campo Site. |
| `Books/exemplo.bin` | Livro Polyglot gerado pelo proprio MyChess (`mychess-cli book`, 16 primeiros lances, lances vistos em pelo menos 3 partidas) | Derivado da base acima; nenhum livro de terceiros. |

**A procedencia original das partidas nao esta documentada** e nenhuma licenca foi
declarada nos arquivos. Os lances de uma partida sao fatos, mas os dados dos sites
online pertencem aos respectivos servicos e jogadores. **O dono do projeto deve
confirmar a origem antes de considerar a base livre de restricoes.** Cada arquivo
tem um `CREDITS.txt` ao lado, na pasta do usuario.

## Engine de xadrez: Stockfish 19 (baixado a pedido do usuario)

O pacote **nao** inclui engine. A tela de boas-vindas oferece baixar o **Stockfish
19** da equipe do Stockfish (<https://stockfishchess.org/>), sob a **GNU GPL v3**,
sem modificacao. Como o MyChess nao distribui o binario, a oferta de codigo-fonte
da GPL e a do projeto de origem (<https://github.com/official-stockfish/Stockfish>);
o MyChess guarda ao lado do programa baixado o texto da licenca, os autores e um
`SOURCE.txt`.

Procedencia fixada no programa (`crates/mychess-app/src/engine_download/sources.rs`),
conferida em 2026-12-24:

| Item | Valor |
|---|---|
| Origem | release `sf_19` (2026-09-05) de `github.com/official-stockfish/Stockfish` |
| Arquivo | `stockfish-linux-x86-64-universal.tar.gz`, 81 388 977 bytes |
| SHA-256 do arquivo | `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f` (igual ao `digest` que a API do GitHub lista para o arquivo; recalculado a partir de um download real) |
| Programa dentro dele | `stockfish/stockfish-linux-x86-64-universal`, 103 153 472 bytes |
| SHA-256 do programa | `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19` (igual ao arquivo que o dono do projeto ja tinha) |

A build `universal` escolhe o conjunto de instrucoes da CPU em tempo de execucao.
