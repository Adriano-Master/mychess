# Player report (spec M7-3): notices of the application, the dialog and the
# words of the exported documents. The labels `preport-label-*` are filled by
# `mychess_app::player_report::player_labels`; `{ $n }` receives the literal
# text `{n}` (the name or the moves), replaced when a document is written.
# The words shared with the opening report are the `oprep-label-*`.

preport-title = Informe del jugador
menu-tools-player-report = Informe del jugador...
preport-dialog-title = Generar el informe del jugador
preport-player = Jugador:
preport-color = Color:
preport-color-white = con las piezas blancas
preport-color-black = con las piezas negras
preport-start = Posición inicial:
preport-start-beginning = Comienzo de la partida
preport-start-position = Posición actual
preport-beginning = Empezando por
preport-after = tras { $moves }
preport-openings = Aperturas
preport-clipbase = Vaciar la Clipbase y copiar en ella las partidas encontradas
preport-clipbase-confirm = Se vaciará la Clipbase. ¿Continuar?
preport-overwrite-confirm = ¿Reemplazar el archivo “{ $name }”?
preport-change = Cambiar...
preport-matching = Coincidencia:
preport-matching-exact = Exacta
preport-matching-prefix = Empieza por
preport-matching-contains = Contiene
preport-none = No hay partidas de { $name }
preport-pov = desde el punto de vista de { $name }
preport-no-games = No hay partidas en la base de datos actual

preport-err-unavailable = La base de datos se está recargando; inténtelo de nuevo dentro de un momento
preport-err-name = Escriba el nombre de un jugador
preport-err-no-report = No hay ningún informe del jugador que usar
preport-stale = El informe no está actualizado
preport-err-busy = Hay otra operación del informe en curso
preport-err-failed = No se ha podido hacer el informe del jugador
preport-err-position = La posición tiene demasiadas piezas para la búsqueda
preport-err-line = Las jugadas del informe no son legales
preport-partial = El informe se ha interrumpido
preport-filter-set = El filtro contiene ahora las partidas elegidas
preport-saved = Informe guardado
preport-err-save = No se ha podido guardar el informe
preport-err-save-base = Ese archivo es una base de datos abierta; elija otro nombre
preport-err-view = No se ha podido arrancar el navegador
preport-err-clipbase = La Clipbase no se puede vaciar para recibir sus propias partidas
preport-err-no-name = La partida del tablero no tiene nombre de jugador

preport-label-player = Jugador
preport-label-with-white = con las piezas blancas
preport-label-with-black = con las piezas negras
preport-label-after = tras { $n }
preport-label-openings = Aperturas
preport-label-most-frequent-opponents = Rivales más frecuentes
preport-label-wins = Victorias
preport-label-draws = Tablas
preport-label-losses = Derrotas
preport-label-pov = desde el punto de vista de { $n }; las líneas de "Todas las partidas" cuentan la base de datos entera, no solo las partidas de { $n }
preport-label-none = No hay partidas de { $n }
preport-label-player-rating = Elo del jugador
preport-label-opponents-rating = Elo de los rivales
preport-label-player-perf = Rendimiento del jugador
preport-label-opponents-perf = Rendimiento de los rivales

# The window and the dialog (slice c, M7-3c).
preport-ui-recent = Jugadores recientes:
preport-ui-white-of = Blancas: { $name }
preport-ui-black-of = Negras: { $name }
preport-ui-close = Cerrar
preport-ui-update = Actualizar
preport-ui-save = Guardar
preport-ui-save-title = Guardar el informe del jugador
preport-ui-save-choose = Guardar como...
preport-ui-save-dialog = Guardar el informe del jugador
preport-ui-view-html = Ver el HTML
preport-ui-stop = Parar
preport-ui-progress = Haciendo el informe del jugador
preport-ui-part = Parte del informe
preport-ui-format = Formato
preport-ui-part-full = Informe completo
preport-ui-part-compact = Informe compacto
preport-ui-part-table = Solo la tabla de teoría
preport-ui-fmt-text = Texto
preport-ui-fmt-html = HTML
preport-ui-fmt-latex = LaTeX
preport-ui-score = { $name } ha puntuado +{ $wins } ={ $draws } -{ $losses } ({ $percent }%) en { $games } partidas
preport-ui-report-line = { $games } partidas en { $database }
preport-ui-opponents-hint = Pulse un rival para ver la información del jugador
preport-ui-opponent-row = { $games } partidas, { $percent }%
preport-ui-opponent-row-year = { $games } partidas, { $percent }% ({ $first })
preport-ui-opponent-row-years = { $games } partidas, { $percent }% ({ $first }-{ $last })
preport-ui-rating-line = { $rating }: { $average } ({ $games } partidas); { $perf }: { $performance } ({ $percent }% frente a { $against })
preport-ui-game-elo = ({ $elo })
preport-ui-game-ref = n.º{ $n }
preport-ui-eco-row = { $games } partidas, { $percent }%
preport-ui-games = Partidas del informe
preport-ui-games-shown = Se listan las primeras { $shown } de { $total } partidas
preport-ui-theory = Tabla de teoría
preport-ui-theory-row = { $count } partidas, { $percent }%
preport-ui-themes = Temas posicionales
preport-ui-endgames = Finales
preport-ui-all = Todas las partidas
preport-ui-info = Informe del jugador
preport-ui-info-tip = Hacer un informe de las partidas de este jugador
preport-ui-white = Blancas
preport-ui-black = Negras
