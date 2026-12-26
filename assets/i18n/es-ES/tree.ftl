# The opening tree panel (spec M5-2). The equivalents of the Scid's texts
# are in `english.tcl` 531-589.

pane-tree = Árbol de aperturas
action-toggle-tree-pane = Mostrar u ocultar el árbol de aperturas

tree-col-move = Jugada
tree-col-games = Partidas
tree-col-score = Punt
tree-col-draws = Tablas
tree-col-elo = Elo
tree-col-perf = Perf
tree-col-year = Año
tree-col-eco = ECO
tree-total = TOTAL

# Percentages: whole part and tenths, with the decimal separator of the language.
tree-percent = { $whole },{ $tenth }%
tree-percent-whole = { $value }%

tree-refresh = Actualizar
tree-refresh-tip = Actualizar la tabla cuando cambie la posición
tree-adjust = Ajustar el filtro
tree-adjust-tip = Hacer que la lista de partidas muestre solo las que llegan a esta posición
tree-sort = Ordenar
tree-sort-alphabetical = Alfabético
tree-sort-eco = Código ECO
tree-sort-frequency = Frecuencia
tree-sort-score = Puntuación
tree-mode = Búsqueda
tree-mode-slow = Lenta
tree-mode-fast = Rápida
tree-mode-fast-then-slow = Rápida y luego lenta
tree-short = Presentación corta
tree-close = Cerrar el árbol

tree-searching = Buscando...
tree-loading = Buscando las partidas...
tree-unavailable = Base no disponible
tree-empty = Ninguna partida llega a esta posición
tree-issue-too-many-moves = Se han jugado más de 60 jugadas desde esta posición
tree-issue-unsupported = La base de datos no admite esta posición
tree-issue-filter-size = La base de datos ha cambiado durante la búsqueda
tree-issue-internal = La búsqueda ha fallado
tree-issue-read = No se ha podido leer la base de datos: { $reason }
tree-unreadable = { $count ->
        [one] No se ha podido leer { $count } partida
       *[other] No se han podido leer { $count } partidas
    }

# Spec M5-2b and M5-2c: best games, training, lock, open base as tree.
tree-training = Entrenamiento
tree-training-tip = El árbol responde a sus jugadas con una jugada sacada de las partidas
tree-lock = Fijar
tree-lock-tip = Mantener el árbol en esta base de datos al cambiar a otra
tree-target = Base de datos: { $name }
tree-target-clipbase = Base de datos: Clipbase
tree-open-base = Abrir una base como árbol
tree-best = Mejores partidas
tree-best-result = Resultado
tree-best-sort = Ordenar
tree-best-max = Partidas
tree-best-results-all = Todos
tree-best-results-white = 1-0
tree-best-results-black = 0-1
tree-best-results-decisive = 1-0 y 0-1
tree-best-results-draw = Tablas
tree-best-results-unfinished = Sin resultado
tree-best-order-rating = Mejores (por Elo)
tree-best-order-database = Orden de la base de datos
tree-best-columns = Columnas
tree-best-load = Cargar
tree-best-browse = Examinar
tree-best-copy = Copiar
tree-best-empty = No hay partidas que mostrar
tree-best-col-moves = Jugadas
file-dialog-open-tree-base = Abrir una base de datos como árbol
file-filter-databases = Bases de datos y archivos PGN

# Spec M5-3b: the cache of the trees (the `.stc` file). Scid: TreeFile* in `english.tcl`.
tree-cache = Caché
tree-cache-save = Guardar la caché
tree-cache-fill-base = Llenar con la base de datos
tree-cache-fill-game = Llenar con la partida actual
tree-cache-fill-lines = Llenar con las líneas estándar
tree-cache-info = Información de la caché
tree-cache-size = Tamaño de la caché
tree-cache-autosave = Guardar la caché automáticamente
tree-cache-autosave-tip = Guardar la caché al cerrar el árbol y al terminar el programa
tree-cache-busy-save = Guardando la caché...
tree-cache-busy-info = Leyendo la caché...
tree-cache-busy-fill = Llenando la caché: { $done } de { $total }
tree-cache-busy-fill-unknown = Llenando la caché...
tree-cache-cancel = Cancelar
tree-cache-dismiss = Descartar
tree-cache-saved = Caché guardada ({ $bytes } bytes)
tree-cache-saved-skipped = Caché guardada ({ $bytes } bytes); { $skipped } árboles han quedado fuera
tree-cache-filled = Caché llena: { $searches } búsquedas, { $hits } ya estaban en la caché
tree-cache-info-text = Caché: { $used } de { $capacity } árboles. Copia de seguridad: { $backup } de { $backup_capacity }.
tree-cache-info-lowest = Árbol más pequeño: { $games } partidas.
tree-cache-info-file = Archivo: { $bytes } bytes.
tree-cache-info-no-file = No hay archivo.
tree-cache-failed-not-scid = Solo las bases de datos de Scid (.si4) tienen archivo de caché
tree-cache-failed-busy = Hay otra operación de caché en marcha
tree-cache-failed-discarding = Todavía se está borrando el archivo de caché antiguo; inténtelo de nuevo dentro de un momento
tree-cache-failed-no-base = No hay ninguna base de datos sobre la que trabajar
tree-cache-failed-stale = La base de datos ha cambiado; la caché se ha descartado
tree-cache-failed-cancelled = Cancelado
tree-cache-failed-illegal-line = Una de las líneas estándar no es legal
tree-cache-failed-file = No se ha podido usar el archivo de caché: { $reason }
tree-cache-failed-search = Una búsqueda ha fallado: { $reason }
tree-cache-failed-internal = La operación de caché ha fallado

# Tree masks (spec M5-4b)
tree-mask-open-failed = No se ha podido abrir la máscara { $path }: { $reason }
tree-mask-save-failed = No se ha podido guardar la máscara { $path }: { $reason }
tree-mask-saved = Máscara guardada
tree-mask-warnings = { $count ->
        [one] La máscara se ha leído con { $count } aviso
       *[other] La máscara se ha leído con { $count } avisos
    }
tree-mask-no-mask = Abra antes un archivo de máscara
tree-mask-busy = Hay otro trabajo de la máscara en marcha; párelo antes
tree-mask-not-standard = Las máscaras solo admiten ajedrez estándar
tree-mask-filled = Máscara llenada: { $moves ->
        [one] { $moves } jugada
       *[other] { $moves } jugadas
    } de { $games ->
        [one] { $games } partida
       *[other] { $games } partidas
    } ({ $skipped } omitidas)
tree-mask-fill-cancelled = Llenado detenido: se han añadido { $moves ->
        [one] { $moves } jugada
       *[other] { $moves } jugadas
    } de { $games ->
        [one] { $games } partida
       *[other] { $games } partidas
    } ({ $skipped } omitidas)
tree-mask-fill-unavailable = No hay partidas con las que llenar la máscara
tree-mask-full = La máscara está llena: algunos datos han quedado fuera
tree-mask-cannot-show = Esa posición no se puede mostrar
tree-mask-issue-not-a-mask = el archivo no es una máscara de árbol
tree-mask-issue-foreign = el archivo contiene algo más que una máscara; no se ha ejecutado nada
tree-mask-issue-syntax = el archivo está mal formado
tree-mask-issue-too-large = el archivo es demasiado grande
tree-mask-issue-read-only = el archivo es de solo lectura
tree-mask-issue-not-found = no se ha encontrado el archivo
tree-mask-issue-denied = permiso denegado
tree-mask-issue-io = no se ha podido usar el archivo
tree-mask-issue-internal = algo ha fallado dentro del programa
tree-mask-unsaved-title = ¿Guardar la máscara?
tree-mask-unsaved-body = La máscara { $name } se ha modificado. ¿Guardarla antes?
tree-mask-unsaved-body-unnamed = La máscara nueva se ha modificado. ¿Guardarla antes?
tree-mask-game-too-large = La partida es demasiado grande para llenar la máscara con ella

# Tree masks, interface (spec M5-4c). The names of the markers follow the
# Scid (`english.tcl` 600-609).
tree-mask-menu = Máscara
tree-mask-menu-tip = Abrir, editar y llenar una máscara de árbol
tree-mask-new = Nueva
tree-mask-open = Abrir...
tree-mask-open-recent = Abrir reciente
tree-mask-remove-recent = Quitar de la lista
tree-mask-save = Guardar
tree-mask-save-as = Guardar como...
tree-mask-close = Cerrar
tree-mask-display = Mostrar la máscara
tree-mask-search = Buscar en la máscara
tree-mask-fill-line = Llenar con la línea
tree-mask-fill-game = Llenar con la partida
tree-mask-fill-filter = Llenar con el filtro
tree-mask-show-markers = Mostrar los marcadores
tree-mask-show-tooltips = Mostrar las ayudas emergentes
tree-mask-auto-load = Cargar la última máscara al abrir el árbol
tree-mask-title = Máscara: { $name }
tree-mask-title-dirty = Máscara: { $name } • modificada
tree-mask-unnamed = (máscara nueva)
tree-mask-col-comment = Comentario
tree-mask-only-row-tip = Esta jugada solo está en la máscara
tree-mask-illegal-move = (ilegal)
tree-mask-illegal-move-tip = Esta jugada es ilegal en esta posición

tree-mask-marker-include = Incluir
tree-mask-marker-exclude = Excluir
tree-mask-marker-main-line = Línea principal
tree-mask-marker-bookmark = Favorito
tree-mask-marker-white = Blancas
tree-mask-marker-black = Negras
tree-mask-marker-new-line = Línea nueva
tree-mask-marker-to-verify = Por verificar
tree-mask-marker-to-train = Por entrenar
tree-mask-marker-dubious = Dudosa
tree-mask-marker-to-remove = Por quitar
tree-mask-marker-other = Otro marcador
tree-mask-marker-none = Sin marcador
tree-mask-color-white = Blanco
tree-mask-color-green = Verde
tree-mask-color-yellow = Amarillo
tree-mask-color-blue = Azul
tree-mask-color-red = Rojo
tree-mask-color-other = Otro color
tree-mask-nag-brilliant = !! Brillante
tree-mask-nag-good = ! Buena
tree-mask-nag-interesting = !? Interesante
tree-mask-nag-dubious = ?! Dudosa
tree-mask-nag-poor = ? Floja
tree-mask-nag-blunder = ?? Error grave
tree-mask-nag-unclear = ~ Poco clara
tree-mask-nag-none = Sin NAG

tree-mask-ctx-add = Añadir a la máscara: { $move }
tree-mask-ctx-remove = Quitar de la máscara: { $move }
tree-mask-ctx-comment-move = Comentar la jugada
tree-mask-ctx-comment-position = Comentar la posición
tree-mask-ctx-add-move = Añadir esta jugada a la máscara
tree-mask-ctx-no-moves = No hay jugadas legales
tree-mask-ctx-marker-1 = Marcador 1
tree-mask-ctx-marker-2 = Marcador 2
tree-mask-ctx-color = Color
tree-mask-ctx-nag = NAG
tree-mask-ctx-apply-line = Aplicar a la línea

tree-mask-fill-line-title = Llenar la máscara con la línea
tree-mask-fill-line-body = Añade a la máscara las jugadas de la línea, desde el comienzo de la partida hasta el cursor. ¿Qué jugadas?
tree-mask-side-all = Todas las jugadas
tree-mask-side-white = Las jugadas de las blancas
tree-mask-side-black = Las jugadas de las negras

tree-mask-progress-open = Abriendo la máscara...
tree-mask-progress-save = Guardando la máscara...
tree-mask-progress-fill = Llenando la máscara: partida { $done } de { $total }
tree-mask-progress-fill-unknown = Llenando la máscara: { $done } partidas
tree-mask-progress-search = Buscando en la máscara...
tree-mask-progress-outline = Construyendo el esquema...
tree-mask-stop = Parar
tree-mask-stopping = Parando...

tree-mask-comment-move-title = Comentario sobre la jugada { $move }
tree-mask-comment-position-title = Comentario sobre la posición
tree-mask-comment-hint = { $shortcut } guarda; Esc cancela.
tree-mask-comment-placeholder = Escriba un comentario...
tree-mask-comment-ok = Aceptar

tree-mask-search-title = Buscar en la máscara
tree-mask-search-nag = NAG
tree-mask-search-marker-1 = Marcador 1
tree-mask-search-marker-2 = Marcador 2
tree-mask-search-color = Color
tree-mask-search-move-text = Texto en el comentario de la jugada
tree-mask-search-position-text = Texto en el comentario de la posición
tree-mask-search-run = Buscar
tree-mask-search-close = Cerrar
tree-mask-search-go = Ir a la posición
tree-mask-search-col-move = Jugada
tree-mask-search-col-comment = Comentario
tree-mask-search-col-fen = FEN
tree-mask-search-position-row = (posición)
tree-mask-search-summary = Posiciones { $positions_found }/{ $positions_total }, jugadas { $moves_found }/{ $moves_total }
tree-mask-search-truncated = Solo se listan las primeras { $limit } filas.
tree-mask-search-empty = No se ha encontrado nada.
tree-mask-search-hint = Haga doble clic en una fila para abrir una partida nueva en esa posición.

tree-mask-outline-title = Máscara
tree-mask-outline-expand = Desplegar todo
tree-mask-outline-collapse = Plegar todo
tree-mask-outline-nags = Mostrar los NAG y los marcadores
tree-mask-outline-comments = Mostrar los comentarios
tree-mask-outline-refresh = Actualizar
tree-mask-outline-truncated = El esquema se ha cortado: hay demasiadas líneas para mostrarlas todas.
tree-mask-outline-empty = La máscara no tiene jugadas desde esta posición.
tree-mask-outline-building = Construyendo el esquema...
tree-mask-outline-hint = Haga doble clic en una línea para abrir una partida nueva en esa posición.
tree-mask-outline-toggle = Desplegar o plegar
