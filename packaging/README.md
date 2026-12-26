# Empacotamento (pacotes de distribuição)

`packaging/build-dist.sh` gera os pacotes que ficam versionados em `dist/` (e que o
README da raiz oferece para download). Um alvo por execução, pois o link com LTO
completo usa muita RAM.

```sh
packaging/build-dist.sh linux      # dist/MyChess-0.1.0-alpha-linux-x86_64.tar.gz
packaging/build-dist.sh windows    # dist/MyChess-0.1.0-alpha-windows-x86_64.zip
packaging/build-dist.sh sums       # reescreve dist/SHA256SUMS.txt (também é feito ao fim de cada alvo)
packaging/build-dist.sh stockfish19 DIR   # opcional: pacote do Stockfish 19 em packaging/work/ (fora do dist/)
```

## Variáveis

| Variável | Padrão | Uso |
|---|---|---|
| `VERSION` | `0.1.0-alpha` | versão no nome dos pacotes |
| `DATA_DIR` | `$HOME/chess base` | bases (`Capablanca.*`, `Carlsen.*`) e `Data Base/openings/`; nunca é alterado |
| `NAJDORF_PGN` | `SicilianNajdorf6Bg5.pgn` | PGN de abertura incluído (trocável: ponha outro nome da pasta `openings/`) |
| `SF_DIR` | `$DATA_DIR/Engines/Stockfish` | arquivos do Stockfish 10 do pacote Linux |
| `CARGO_BUILD_JOBS` | `3` | use `1` se o linker for morto por falta de memória |
| `CARGO_TARGET_DIR` | `target/rel` (Linux), `target/rel-win` (Windows) | |
| `SKIP_BUILD=1` | | reaproveita o binário já compilado |
| `NATIVE_WINDOWS=1` | | compila nativamente no Windows (MSVC); usado por `.github/workflows/release.yml` |

`CARGO_INCREMENTAL=0` é forçado. Apague `target/rel*` ao terminar (ocupam vários GB).

## Ferramentas (sem `sudo`)

- Linux: `cargo build --profile dist -p mychess-gui` (precisa dos cabeçalhos do ALSA,
  `libasound2-dev`).
- Windows a partir do Linux: alvo `x86_64-pc-windows-gnu` com
  [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild) e o Zig do pacote pip
  `ziglang`:
  ```sh
  python3 -m pip install --user ziglang
  cargo install --locked cargo-zigbuild
  rustup target add x86_64-pc-windows-gnu
  ```
  Versões usadas na geração dos pacotes atuais: ver `packaging/VERSIONS.md`. Não usa
  nenhum SDK da Microsoft. O resultado **nunca foi executado num Windows real**.

## O que cada pacote contém

Pasta raiz `MyChess-<versão>-<so>/`: executável, `portable.flag` (modo portátil: tudo
fica na pasta), `MyChess/{Databases,Engine,Books}/`, `LICENSE`,
`LICENSES-THIRD-PARTY.txt` (gerado por `third_party.py` a partir de `cargo tree`),
`LICENSES-ASSETS.md`, `CREDITS.md` e `LEIA-ME.txt`. Os textos estão em
`packaging/templates/`. O pacote Linux inclui o Stockfish 10 em
`MyChess/Engine/stockfish/`. `pack.py` gera os arquivos de forma reprodutível (ordem,
datas e modos fixos; o zip grava os textos com CRLF).

## Regenerar

1. Compile e empacote o Linux e depois o Windows (um de cada vez).
2. Confira `dist/SHA256SUMS.txt` e atualize os SHA-256 e tamanhos na tabela do
   `README.md` da raiz.
3. Cada arquivo de `dist/` precisa ter menos de 100 MB (limite do GitHub).

O fluxo `.github/workflows/release.yml` repete o mesmo script no GitHub (Linux e
Windows MSVC), extraindo as bases do pacote Linux versionado em `dist/`. Não foi
executado ainda.

## Integração com o desktop (associação de arquivos e ícones)

Spec: `docs/specs/m9-4-distribuicao-e-primeira-execucao.md`, §8 (D4041-D4050).

| Arquivo | Para quê |
|---|---|
| `linux/mychess.desktop`, `linux/mychess-mime.xml`, `linux/mychess.metainfo.xml` | Lançador (freedesktop), tipos MIME de `.si4` (`application/x-chess-scid4`) e `.epd` (`application/x-chess-epd`; o `.pgn` usa o `application/vnd.chess-pgn` da própria freedesktop) e AppStream |
| `linux/desktop-integration.sh` | `install [--set-default]` e `uninstall`, por usuário (`$XDG_DATA_HOME`, padrão `~/.local/share`), sem root. Vai na raiz do `.tar.gz` junto com `share/` |
| `linux/stage_desktop.py` | Monta `share/` e copia o script para a pasta do pacote (chamado por `build-dist.sh linux`); o `.deb`/AppImage futuros reaproveitam o mesmo `share/` |
| `windows/file-associations.nsh` | Trecho do instalador NSIS (por usuário, `HKCU`): ProgIDs `MyChess.si4/.pgn/.epd`, seções opcionais, `un.MyChess_RemoveAssociations`. Instruções de uso no cabeçalho do arquivo |
| `make_ico.py` | Gera `assets/brand/icon/mychess.ico` (16-256 px) a partir dos PNG; `python3 -I packaging/make_ico.py` |
| `tests/test_integration.py` | Testes de tudo isso: `cargo xtask packaging` (também roda no `cargo xtask ci`) |

No CI, o passo `cargo xtask packaging` roda no job `lint` (nos três sistemas; no Linux
instala `desktop-file-utils` e `shared-mime-info`, senão os testes que usam essas
ferramentas seriam pulados) e **falha** se não houver Python (`CI` definida ou
`MYCHESS_REQUIRE_PYTHON=1`); localmente, sem Python, só avisa. Ao fim, o resumo do
`unittest` mostra `OK (skipped=N)`.

`desktop-integration.sh uninstall` **não** desfaz `install --set-default`: as linhas
`...=mychess.desktop` ficam em `~/.config/mimeapps.list` (inofensivas; a limpeza por `sed`
fica para depois, se pedirem). O `XDG_DATA_HOME` relativo é ignorado, como manda a
especificação XDG.

Ferramentas opcionais que os testes usam se existirem: `desktop-file-validate`,
`update-mime-database`. Não validado ainda (falta a ferramenta na máquina de
desenvolvimento): `makensis` sobre o `.nsh`, `appstreamcli validate` sobre o metainfo.
O `.exe` ainda não leva o ícone embutido (D4049); a janela, os atalhos e os tipos de
arquivo mostram o ícone certo.

## Pacotes do Linux (`.tar.gz`, `.deb`, AppImage), 2026-12-24

Só Linux por enquanto (decisão do dono); o que é do Windows continua como estava.
Spec: `docs/specs/m9-4-distribuicao-e-primeira-execucao.md` §9; ADR 0019.

```sh
cargo xtask seed                 # packaging/work/seeds: base + livro de exemplo
cargo xtask dist                 # os três pacotes em target/dist/ (um build só)
cargo xtask dist deb             # só um deles: linux | deb | appimage | linux-all
# ou direto: packaging/build-dist.sh linux-all

# Para distribuir: fixa a glibc, senão os pacotes só rodam em sistemas tão
# novos quanto o que compilou (veja "glibc fixada" abaixo).
LINUX_GLIBC=2.31 packaging/build-dist.sh linux-all
```

| Variável | Padrão | Uso |
|---|---|---|
| `OUT` | `target/dist` | destino dos pacotes e do `SHA256SUMS.txt` (fora do `dist/` versionado) |
| `DATA_DIR` / `SEED_BASE` | `$HOME/chess base` / `$DATA_DIR/Carlsen` | a base SI4 (sem extensão) que vira `exemplo.si4`; nunca é alterada |
| `SEEDS_DIR` | `packaging/work/seeds` | *seeds* prontos (senão são gerados) |
| `APPIMAGETOOL`, `APPIMAGETOOL_DOWNLOAD=1` | | ver abaixo |
| `LINUX_GLIBC` | vazio (`cargo build` nativo) | versão da glibc à qual o binário é amarrado, por exemplo `2.31`; ver "glibc fixada" |
| `ASOUND_LIBDIR` | `pkg-config`, depois `ldconfig` | pasta com `libasound.so`, só no build com glibc fixada |

**O Stockfish não está nos pacotes** (103 MB): o programa o baixa quando o usuário
aperta o botão das boas-vindas, conferindo o SHA-256. A tabela (URL, tamanhos, hashes)
fica em `crates/mychess-app/src/engine_download/sources.rs`.

Ferramentas, todas sem `sudo`:

| Formato | Ferramenta | Rede? |
|---|---|---|
| `.tar.gz` | Python 3 (`pack.py`) | não |
| `.deb` | Python 3 (`make_deb.py`: `ar` + `tar.xz` à mão; **não** precisa de `dpkg-deb`, `fakeroot` nem root) | não |
| AppImage | `appimagetool` (`$APPIMAGETOOL`, ou no `PATH`, ou baixado com `APPIMAGETOOL_DOWNLOAD=1`; fixado por SHA-256 em `make_appimage.sh`, roda com `--appimage-extract-and-run`, sem FUSE) | **só para baixar o `appimagetool`** (~15 MB, github.com/AppImage); sem ele o script para e diz |
| *seeds* | `mychess-cli` (compilado por `cargo xtask seed`) | não |

## glibc fixada (`LINUX_GLIBC`)

Sem essa variável, o *linker* escolhe os símbolos mais novos da glibc da máquina que
compilou, e o programa **morre ao iniciar** em qualquer sistema mais antigo:

```
mychess: /lib/x86_64-linux-gnu/libm.so.6: version `GLIBC_2.44' not found
```

Aconteceu de verdade em 2026-12-26: a máquina de desenvolvimento compila dentro do
runtime Flatpak do VS Code (Freedesktop SDK 26.08, glibc 2.44) e bastavam 9 funções de
`libm` (`sinh`, `cosh`, `acosf`, `asinf`, `atan2f`, `log10f`, `acoshf`, `sinhf`,
`coshf`, cujos símbolos a glibc versionou de novo em 2.43 e 2.44) para o AppImage e o
`.deb` não servirem para nada fora dali.

Com `LINUX_GLIBC=2.31` (Ubuntu 20.04; serve para qualquer distribuição de 2020 em
diante) o build passa pelo `cargo zigbuild --target x86_64-unknown-linux-gnu.2.31`,
que amarra cada símbolo à versão daquela glibc. É o mesmo `cargo-zigbuild` do pacote
do Windows; precisa do Zig:

```sh
python3 -m pip install --user ziglang   # ~100 MB
cargo install --locked cargo-zigbuild
```

Dois detalhes do `build_pinned_glibc` em `build-dist.sh`: o Zig não procura nas pastas
de biblioteca do sistema, então o script passa `-L` da pasta do `libasound.so`
(`ASOUND_LIBDIR`); e o `libasound.so` da máquina que compila cita símbolos que os
*stubs* da glibc antiga não têm, daí o `-Wl,--allow-shlib-undefined` (não são símbolos
nossos: eles se resolvem em tempo de execução contra o `libasound.so.2` de quem roda).

O `.deb` declara `libc6 (>= X)` com o maior símbolo que sobrou no binário
(`objdump -T`), então essa dependência se ajusta sozinha.

O `release.yml` compila no `ubuntu-latest` (hoje glibc 2.39) **sem** `LINUX_GLIBC`:
melhor que a máquina de desenvolvimento, mas ainda deixa de fora o Ubuntu 22.04 (2.35)
e o Debian 12 (2.36). Para cobri-los, o fluxo precisaria instalar o Zig e o
`cargo-zigbuild` e passar `LINUX_GLIBC` — decisão do dono, ainda não tomada.
