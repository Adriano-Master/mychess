# Glossário do Scid vs PC para as traduções do MyChess

Vocabulário de xadrez e de banco de dados extraído do próprio Scid vs PC 4.27,
para que termos como *abertura*, *lance*, *empate* ou *filtro* fiquem no
MyChess como já estão consagrados para quem usa o Scid naquele idioma
(spec `docs/specs/m9-10-idiomas.md`, D4891).

**Este glossário não é a tradução.** As ~1 500 entradas por idioma do Scid
nomeiam a interface Tcl/Tk dele, não as chaves Fluent do MyChess, e cobrem no
máximo 29 % das 5 114 mensagens daqui (D4881). Ele serve para consultar uma
palavra, não para preencher um arquivo `.ftl`.

## Os arquivos

| Arquivo | O que é |
|---|---|
| `glossario-scid.tsv` | 852 termos × 6 idiomas, separados por tabulação, para consulta (`grep -P "^Bishop\t" assets/i18n/glossario-scid.tsv`) |
| este arquivo | a procedência, os avisos e o núcleo de xadrez |

A primeira coluna é a *tag* do Scid; depois vêm en-US, es-ES, fr-FR, de-DE,
it-IT e ru-RU. Só entraram as entradas `translate` que existem nos seis
idiomas e cujo texto em inglês tem no máximo quatro palavras: são as que de
fato são vocabulário, e não frases de ajuda.

## Procedência e licença

Origem: `reference/scid_vs_pc-4.27/tcl/lang/{english,spanish,francais,deutsch,italian,russian}.tcl`.
O Scid vs PC é GPL-2.0, compatível com a GPL-3.0-or-later do MyChess; os
tradutores estão creditados no cabeçalho de cada um desses arquivos.

**Os arquivos do Scid não são todos UTF-8.** O próprio `tcl/lang/langList.tcl`
declara o encoding de cada um, e ler o errado estraga as acentuadas em
silêncio (`Español` vira `Espa?ol`):

| Idioma | Encoding declarado |
|---|---|
| espanhol, francês | `iso8859-1` |
| alemão, italiano, russo | `utf-8` |
| tcheco, húngaro | `iso8859-2` |
| sérvio | `cp1250` |

## Avisos antes de confiar num termo

1. **Cobertura desigual.** Medida sobre estes 852 termos, a parte que o Scid
   deixou em inglês é: alemão 3 %, espanhol 5 %, francês 7 %, russo 12 % e
   **italiano 29 %**. No TSV esses casos aparecem com o texto inglês repetido.
   Para o italiano, o glossário ajuda menos da metade do que ajuda nos outros.
2. **O Scid erra às vezes.** `translate S Opening` é `Abriendo` — o gerúndio de
   *abrir*, não a abertura do xadrez; o próprio Scid escreve `Apertura` em
   outras 24 linhas. Quando um termo destoar do vocabulário enxadrístico do
   idioma, vale mais o vocabulário.
3. **Maiúsculas e dois-pontos vêm junto.** Alguns termos trazem a pontuação do
   rótulo original (`Comentario:`). No MyChess a pontuação é da mensagem, não
   do termo.
4. **O Scid é de 2008 a 2017.** Termos de coisas que ele não tem (Lichess,
   Arena, *premove*, tablebase on-line) não estão aqui.

## Núcleo de xadrez

| en-US | es-ES | fr-FR | de-DE | it-IT | ru-RU |
|---|---|---|---|---|---|
| King | Rey | Roi | König | Re | Король |
| Queen | Dama | Dame | Dame | Donna | Ферзь |
| Rook | Torre | Tour | Turm | Torre | Ладья |
| Bishop | Alfil | Fou | Läufer | Alfiere | Слон |
| Knight | Caballo | Cavalier | Springer | Cavallo | Конь |
| Pawn | Peón | Pion | Bauer | Pedone | Пешка |
| White | Blancas | Blancs | Weiß | Bianco | Белые |
| Black | Negras | Noirs | Schwarz | Nero | Чёрные |
| game | partida | partie | Partie | partita | партия |
| games | partidas | parties | Partien | partite | партии |
| moves | movimientos | coups | Züge | mosse | ходы |
| Draw | Tablas | Nulle | Remis | Patta | Ничья |
| stalemate | rey ahogado | pat | Patt | stallo | пат |
| Castling | Enroque | Roque | Rochade | Arrocco | Рокировка |
| Opening | Apertura (1) | Ouverture | Eröffnung | Apertura (2) | Дебют |
| Database | Base de datos | Base | Datenbank | Database | База данных |
| Filter | Filtro | Filtre | Filter | Filtro | Фильтр |
| Player | Jugador | Joueur | Spieler | Giocatore (3) | Игрок |
| Event | Evento | Événement | Turnier | Evento | Событие |
| Site | Lugar | Lieux | Ort | Sito | Место |
| Round | Ronda | Ronde | Runde | Turno | Раунд |
| Date | Fecha | Date | Datum | Data | Дата |
| Result | Resultado | Résultat | Ergebnis | Risultato | Результат |
| Comment | comentario | commentaire | Kommentar | commento | комментарий |
| Book | Libro | Bibliothèque | Eröffnungsbuch | Libro | Книга |
| Engine | Motor | Moteur | Engine | Motore (2) | Движок |
| Depth | Profundidad | Profondeur | Tiefe | Profondità | Глубина |
| Time | Tiempo | Temps | Zeit | Tempo | Время |

(1) Corrigido: o Scid diz `Abriendo`, que é o gerúndio de *abrir*.
(2) Corrigido: o Scid deixou em inglês.
(3) Corrigido: o Scid diz `Giocatori`, no plural.
