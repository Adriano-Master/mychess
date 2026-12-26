"""Builds the seeds directory of a package (spec M9-4, D4003, D4016, D4019).

    make_seeds.py --out DIR --base STEM --cli PATH

The result, which the program copies into ~/MyChess on the first run
(crates/mychess-app/src/seed):

    DIR/manifest.toml
    DIR/exemplo/{exemplo.si4, exemplo.sg4, exemplo.sn4, CREDITS.txt}
    DIR/book/{exemplo.bin, CREDITS.txt}

The Stockfish engine is NOT a seed: it is 103 MB and is downloaded when the
user asks for it (crates/mychess-app/src/engine_download), so the packages
stay small.

Inputs (nothing here is in the git repository, ADR 0018):
  --base           an SI4 database without extension (STEM.si4/.sg4/.sn4).
  --cli            the mychess-cli executable; it builds the Polyglot book from
                   the games of the base (D4019: depth 16, at least 3 games).

Only the standard library.
"""
import argparse
import os
import shutil
import subprocess

BOOK_PLIES = 16
BOOK_MIN_GAMES = 3


EXAMPLE_CREDITS = """Base de exemplo (exemplo.si4, .sg4, .sn4)
=======================================

7818 partidas de Magnus Carlsen (so cabecalhos e lances, sem comentarios), em
formato SI4 do Scid vs PC. Compilacao fornecida pelo dono do projeto MyChess.

A procedencia original das partidas nao esta documentada: os eventos online
aparecem como chess.com, chess24.com e lichess.org no campo Site. Os lances de
uma partida sao fatos, mas os dados dos sites pertencem aos respectivos servicos
e jogadores; respeite os termos de cada site ao reutilizar. O dono do projeto
deve confirmar a origem antes de considerar a base livre de restricoes.

Este arquivo e o exemplo.* nunca sao sobrescritos pelo MyChess; pode apagar ou
renomear a vontade.
"""

BOOK_CREDITS = """Livro de aberturas de exemplo (exemplo.bin)
==========================================

Livro no formato Polyglot (.bin) gerado pelo proprio MyChess
("mychess-cli book", as {plies} primeiros lances, lances vistos em pelo menos
{games} partidas) a partir das partidas da base de exemplo em
Databases/exemplo.si4. Nenhum livro de terceiros e usado. As ressalvas sobre a
procedencia das partidas estao em Databases/CREDITS.txt.

Carregue-o em Livros de abertura > Abrir livro.
""".format(plies=BOOK_PLIES, games=BOOK_MIN_GAMES)


def write_text(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)


def file_entry(folder, name, executable=False):
    size = os.path.getsize(os.path.join(folder, name))
    extra = "executable = true\n" if executable else ""
    return f'[[seed.file]]\nname = "{name}"\nsize = {size}\n{extra}'


def manifest_text(seeds):
    """seeds: list of dicts id, version, kind, dest, folder (absolute), files."""
    parts = ["# Written by packaging/make_seeds.py. Read by mychess-app::seed.\nformat = 1\n"]
    for seed in seeds:
        parts.append(
            "\n[[seed]]\n"
            f'id = "{seed["id"]}"\nversion = "{seed["version"]}"\nkind = "{seed["kind"]}"\n'
            f'dest = "{seed["dest"]}"\nsource = "{os.path.basename(seed["folder"])}"\n'
        )
        for name, executable in seed["files"]:
            parts.append(file_entry(seed["folder"], name, executable))
    return "".join(parts)


def default_make_book(cli, base, book):
    result = subprocess.run(
        [cli, "-q", "book", "--force", "--max-ply", str(BOOK_PLIES),
         "--min-games", str(BOOK_MIN_GAMES), base, book],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, check=False,
    )
    if result.returncode != 0 or not os.path.isfile(book) or os.path.getsize(book) == 0:
        raise SystemExit(f"make_seeds: mychess-cli book failed ({result.returncode}): {result.stderr}")


def build_seeds(out, base, cli, make_book=default_make_book):
    """Builds `out` (removed first) and returns the manifest text."""
    for ext in ("si4", "sg4", "sn4"):
        if not os.path.isfile(f"{base}.{ext}"):
            raise SystemExit(f"make_seeds: not found: {base}.{ext}")
    shutil.rmtree(out, ignore_errors=True)
    db_out = os.path.join(out, "exemplo")
    bk_out = os.path.join(out, "book")
    for d in (db_out, bk_out):
        os.makedirs(d)
    for ext in ("si4", "sg4", "sn4"):
        shutil.copyfile(f"{base}.{ext}", os.path.join(db_out, f"exemplo.{ext}"))
    write_text(os.path.join(db_out, "CREDITS.txt"), EXAMPLE_CREDITS)
    make_book(cli, base, os.path.join(bk_out, "exemplo.bin"))
    write_text(os.path.join(bk_out, "CREDITS.txt"), BOOK_CREDITS)
    text = manifest_text([
        {"id": "exemplo", "version": "1", "kind": "database", "dest": "Databases",
         "folder": db_out,
         "files": [("exemplo.si4", False), ("exemplo.sg4", False), ("exemplo.sn4", False),
                   ("CREDITS.txt", False)]},
        {"id": "livro", "version": "1", "kind": "book", "dest": "Books",
         "folder": bk_out, "files": [("exemplo.bin", False), ("CREDITS.txt", False)]},
    ])
    write_text(os.path.join(out, "manifest.toml"), text)
    return text


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--out", required=True)
    parser.add_argument("--base", required=True, help="SI4 database without extension")
    parser.add_argument("--cli", required=True, help="the mychess-cli executable")
    args = parser.parse_args(argv)
    build_seeds(os.path.abspath(args.out), args.base, args.cli)
    print(f"seeds: {args.out}")


if __name__ == "__main__":
    main()
