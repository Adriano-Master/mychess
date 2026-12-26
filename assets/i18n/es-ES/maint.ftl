# The maintenance of the databases (spec M7-1): the window, the confirmations,
# the notices and the Cleaner. The equivalents of the texts of Scid are in
# `english.tcl` (ToolsMaint*, Twin*, Compact*, Cleaner*, ...).

menu-tools-maintenance = Mantenimiento...
menu-tools-name-editor = Editor de nombres...
menu-tools-repair-base = Reparar la base de datos...
menu-db-compact = Compactar...
menu-db-sort = Ordenar...
menu-db-twins = Buscar partidas dobles...
menu-db-cleaner = Limpieza general...
menu-db-check = Revisar las partidas...
menu-db-type = Tipo de base de datos...
menu-db-description = Descripción...
menu-db-flags = Marcas personalizadas...
menu-db-tags = Etiquetas adicionales...
menu-db-spelling-file = Archivo de ortografía
maint-title = Mantenimiento de la base de datos
maint-database = Base de datos:
maint-games = Partidas:
maint-deleted = Borradas:
maint-in-filter = En el filtro:
maint-marked = Marcadas:
maint-years = Años:
maint-ratings = Elo:
maint-type = Tipo de base de datos
maint-description = Descripción
maint-custom-flags = Marcas personalizadas
maint-change = Cambiar
maint-flags = Marcas
maint-delete-current = Borrar la partida actual
maint-undelete-current = Recuperar la partida actual
maint-mark-current = Marcar la partida actual
maint-unmark-current = Desmarcar la partida actual
maint-delete-filter = Borrar las partidas del filtro
maint-undelete-filter = Recuperar las partidas del filtro
maint-mark-filter = Marcar las partidas del filtro
maint-unmark-filter = Desmarcar las partidas del filtro
maint-delete-all = Borrar todas las partidas
maint-undelete-all = Recuperar todas las partidas
maint-mark-all = Marcar todas las partidas
maint-unmark-all = Desmarcar todas las partidas
maint-spell = Revisión ortográfica
maint-operations = Operaciones de la base de datos
maint-compact = Compactar la base de datos
maint-sort = Ordenar la base de datos
maint-eco = Clasificar las partidas por ECO
maint-add-elo = Añadir el Elo
maint-duplicates = Borrar las partidas dobles
maint-autoload = Autocargar partida
maint-tags = Etiquetas adicionales
maint-tag-strip = Quitar una etiqueta
maint-check = Revisar las partidas
maint-cleaner = Limpieza general
maint-strip-comments = Quitar los comentarios
maint-strip-variations = Quitar las variantes
maint-drop-deleted = Sacar del filtro las partidas borradas
maint-cleaner-help = La limpieza general ejecuta en la base de datos actual todas las acciones elegidas. Valen los ajustes actuales de ECO y de partidas dobles.
maint-cleaner-confirm = Una vez iniciado, el mantenimiento solo se puede parar entre pasos. Puede tardar mucho. ¿Ejecutar las funciones elegidas?
maint-notice-read-only = Esta base de datos es de solo lectura
maint-notice-pgn = Un archivo PGN no se puede editar: guárdelo antes como base de datos
maint-notice-clipbase = La Clipbase no admite esta operación
maint-notice-no-current-game = No hay en el tablero ninguna partida de esta base de datos
maint-notice-nothing-to-do = No hay nada que hacer
maint-notice-invalid-value = El valor no es válido
maint-notice-bad-sort = Una ordenación necesita entre uno y quince criterios
maint-notice-repair-open = La base de datos está abierta: ciérrela antes de repararla
maint-notice-repair-not-si4 = Elija el archivo .si4 de la base de datos que quiere reparar
maint-notice-no-pair = No hay ninguna pareja de partidas dobles que mostrar
maint-notice-flags-done =
    { $changed ->
        [one] { $changed } partida cambiada
       *[other] { $changed } partidas cambiadas
    }
maint-notice-header-done = Se ha cambiado la cabecera de la base de datos
maint-notice-twins-found =
    { $marked ->
        [one] { $marked } partida doble encontrada; { $protected } conservadas por la protección
       *[other] { $marked } partidas dobles encontradas; { $protected } conservadas por la protección
    }
maint-notice-twins-none = No se ha encontrado ninguna partida doble
maint-notice-twins-marked =
    { $marked ->
        [one] { $marked } partida doble marcada para borrarla
       *[other] { $marked } partidas dobles marcadas para borrarlas
    }
maint-notice-interrupted = La operación se ha interrumpido; lo que ya se hizo se conserva
maint-notice-check-clean =
    { $examined ->
        [one] No se ha encontrado ningún problema en { $examined } partida
       *[other] No se ha encontrado ningún problema en { $examined } partidas
    }
maint-notice-check-problems =
    { $problems ->
        [one] { $problems } partida tiene un problema
       *[other] { $problems } partidas tienen un problema
    }
maint-notice-compacted = Compactada: se han quitado { $games_removed } partidas y { $names_removed } nombres
maint-notice-sorted =
    { $moved ->
        [one] La base de datos se ha ordenado; se ha movido { $moved } partida
       *[other] La base de datos se ha ordenado; se han movido { $moved } partidas
    }
maint-notice-filter-undeleted =
    { $removed ->
        [one] { $removed } partida borrada se ha sacado del filtro
       *[other] { $removed } partidas borradas se han sacado del filtro
    }
maint-notice-stripped = { $changed } partidas reescritas, { $skipped } sin tocar
maint-notice-tags-done = { $changed } partidas reescritas, { $skipped } sin tocar
maint-notice-tag-filtered =
    { $matched ->
        [one] El filtro queda con { $matched } partida que tiene la etiqueta
       *[other] El filtro queda con { $matched } partidas que tienen la etiqueta
    }
maint-notice-names-done = Se han cambiado { $edits } nombres en { $games } partidas
maint-notice-names-refused = El editor de nombres ha rechazado la petición
maint-notice-repaired = La base de datos se ha reparado ({ $games } partidas). Se conservan las copias de los archivos originales.
maint-notice-repair-failed = La reparación ha fallado. Los archivos originales están intactos; las copias hechas se conservan.
maint-notice-cleaner-done =
    { $failed ->
        [one] La limpieza general ha terminado; ha fallado { $failed } paso
       *[other] La limpieza general ha terminado; han fallado { $failed } pasos
    }
maint-notice-tags-shared =
    { $count ->
        [one] { $count } etiqueta compartida
       *[other] { $count } etiquetas compartidas
    }
maint-notice-nothing-to-share = Las dos partidas no tienen nada que compartir
maint-notice-backups-kept = Se copiaron { $count } archivos antes del trabajo y se conservan
maint-notice-reports-stale = Los informes abiertos muestran datos antiguos
maint-notice-busy = Hay otra operación en marcha sobre la lista de la base de datos. Inténtelo cuando termine
maint-confirm-mark-twins =
    { $count ->
        [one] Se marcará { $count } partida doble para borrarla. ¿Continuar?
       *[other] Se marcarán { $count } partidas dobles para borrarlas. ¿Continuar?
    }
maint-confirm-undelete-first =
    { $count ->
        [one] { $count } partida borrada perderá su marca de borrado antes de la búsqueda. ¿Continuar?
       *[other] { $count } partidas borradas perderán su marca de borrado antes de la búsqueda. ¿Continuar?
    }
maint-confirm-undelete-all =
    { $count ->
        [one] ¿Recuperar { $count } partida borrada de la base de datos?
       *[other] ¿Recuperar las { $count } partidas borradas de la base de datos?
    }
maint-confirm-compact =
    { $count ->
        [one] Se borrará { $count } partida de forma permanente. ¿Está seguro?
       *[other] Se borrarán { $count } partidas de forma permanente. ¿Está seguro?
    }
maint-confirm-sort =
    { $count ->
        [one] La ordenación reescribe para siempre el índice de { $count } partida. ¿Continuar?
       *[other] La ordenación reescribe para siempre el índice de { $count } partidas. ¿Continuar?
    }
maint-confirm-strip =
    { $count ->
        [one] Se cambiará { $count } partida y esto no se puede deshacer. ¿Continuar?
       *[other] Se cambiarán { $count } partidas y esto no se puede deshacer. ¿Continuar?
    }
maint-confirm-tag-add =
    { $count ->
        [one] La etiqueta se añadirá a { $count } partida. ¿Continuar?
       *[other] La etiqueta se añadirá a { $count } partidas. ¿Continuar?
    }
maint-confirm-tag-strip =
    { $count ->
        [one] ¿Quitar todas las apariciones de la etiqueta de { $count } partida? Esto no se puede deshacer.
       *[other] ¿Quitar todas las apariciones de la etiqueta de { $count } partidas? Esto no se puede deshacer.
    }
maint-confirm-names =
    { $count ->
        [one] Los nombres de hasta { $count } partida se cambiarán para siempre. ¿Continuar?
       *[other] Los nombres de hasta { $count } partidas se cambiarán para siempre. ¿Continuar?
    }
maint-confirm-repair = Se reconstruirán el índice y el archivo de nombres. Se hacen copias de los originales junto a ellos y se conservan. ¿Continuar?
maint-confirm-cleaner = La limpieza general ejecuta los pasos elegidos y algunos no se pueden deshacer. ¿Continuar?
maint-confirm-share-tags =
    { $count ->
        [one] Se copiará { $count } etiqueta entre las dos partidas. ¿Continuar?
       *[other] Se copiarán { $count } etiquetas entre las dos partidas. ¿Continuar?
    }
maint-confirm-weak-twins = Los criterios son poco exigentes. ¿Continuar?
maint-confirm-backup = Copiar antes los tres archivos de la base de datos
maint-weak-no-moves = No se comparan las jugadas y no se exigen a la vez colores, evento, lugar, año y mes: pueden quedar marcadas muchas partidas que no son dobles.
maint-weak-few-fields = Se exige menos de dos de entre lugar, ronda y año: los criterios son poco exigentes.
maint-cleaner-step-players = Ortografía de los nombres de los jugadores
maint-cleaner-step-events = Ortografía de los nombres de los eventos
maint-cleaner-step-sites = Ortografía de los nombres de los lugares
maint-cleaner-step-rounds = Ortografía de los nombres de las rondas
maint-cleaner-step-eco = Clasificación ECO
maint-cleaner-step-elo = Añadir el Elo
maint-cleaner-step-twins = Marcar las partidas dobles
maint-cleaner-step-compact-names = Compactar el archivo de nombres
maint-cleaner-step-compact-games = Compactar el archivo de partidas
maint-cleaner-step-tree = Llenar la caché del árbol
maint-cleaner-status-done = Hecho
maint-cleaner-status-skipped = Omitido
maint-cleaner-status-interrupted = Interrumpido
maint-cleaner-status-failed = Falló
maint-cleaner-detail-no-spelling = No hay ningún archivo de ortografía cargado
maint-cleaner-detail-no-elo = El archivo de ortografía no tiene Elo
maint-cleaner-detail-no-eco-book = No hay ningún libro ECO cargado
maint-cleaner-detail-stale = Los archivos cambiaron fuera del programa
maint-cleaner-detail-failed = El paso falló
maint-cleaner-detail-stopped-before = Se interrumpió antes de este paso
maint-check-cause-index = La entrada del índice no se puede leer
maint-check-cause-record = El registro de la partida no se puede leer
maint-check-cause-decode = La partida no se puede descodificar
maint-check-cause-names = Falta un nombre de la partida
maint-check-cause-illegal-move = Una jugada de la partida no es legal
maint-repair-backup-kept = Copia del original conservada en { $path }

# ---- window M7-1c: labels of the forms and the window ----
maint-ui-refresh = Actualizar
maint-ui-close = Cerrar
maint-ui-stop = Parar
maint-ui-working = Trabajando...
maint-ui-counting = Contando la base de datos...
maint-ui-no-base = No hay ninguna base de datos abierta. La reparación de una base de datos cerrada está disponible abajo.
maint-ui-info = Base de datos
maint-ui-edit = Editar
maint-ui-apply = Aplicar
maint-ui-confirm = Confirme, por favor
maint-ui-state = Estado
maint-ui-state-rw = lectura y escritura
maint-ui-state-ro = solo lectura (en esta sesión)
maint-clipbase = Clipbase
maint-count-percent = { $count } ({ $percent }%)
maint-range = { $low }-{ $high } ({ $mean })
maint-range-empty = -
maint-flag-entry = { $letter }: { $name }
maint-more = { $count } más
maint-scope-all = Todas las partidas
maint-scope-filter = Partidas del filtro
maint-open-checker = Verificador de partidas dobles
maint-repair = Reparar la base de datos
maint-names-editor = Editor de nombres
maint-spell-players = Jugadores
maint-spell-events = Eventos
maint-spell-sites = Lugares
maint-spell-rounds = Rondas
maint-flag-delete = Borrada
maint-flag-white-opening = Apertura de las blancas
maint-flag-black-opening = Apertura de las negras
maint-flag-middlegame = Medio juego
maint-flag-endgame = Final
maint-flag-novelty = Novedad
maint-flag-pawn-structure = Estructura de peones
maint-flag-tactics = Tácticas
maint-flag-kingside = Flanco de rey
maint-flag-queenside = Flanco de dama
maint-flag-brilliancy = Genialidad
maint-flag-blunder = Error
maint-flag-user = Usuario
maint-flag-custom = Personalizada { $number }
maint-flag-custom-described = { $description } ({ $number })
maint-compact-name-file = Archivo de nombres
maint-compact-game-file = Archivo de partidas
maint-compact-players = Jugadores
maint-compact-events = Eventos
maint-compact-sites = Lugares
maint-compact-rounds = Rondas
maint-compact-names-col = Nombres
maint-compact-unused = Sin usar
maint-compact-games-col = Partidas
maint-compact-size = Tamaño (kb)
maint-compact-current = Estado actual
maint-compact-after = Después de la compactación
maint-compact-names = Compactar el archivo de nombres
maint-compact-games = Compactar el archivo de partidas
maint-compact-names-clean = No hay nombres sin usar: el archivo de nombres ya está del todo compacto.
maint-compact-games-clean = El archivo de partidas ya está del todo compacto.
maint-sort-criteria = Criterios
maint-sort-none = (ninguno)
maint-sort-add = Añadir criterio
maint-sort-common = Ordenaciones comunes
maint-sort-common-1 = Año, mes, lugar, evento, fecha, ronda
maint-sort-common-2 = Año, evento, fecha, ronda
maint-sort-common-3 = ECO, Elo
maint-sort-remove-last = Quitar el último
maint-sort-clear = Limpiar
maint-sort-reverse = Invertir el orden
maint-sort-compact-after = Compactar las partidas después
maint-sort-note = La ordenación reescribe el índice para siempre. El archivo de partidas queda desordenado hasta que se compacta, lo que hace más lentas las búsquedas.
maint-sort-go = Ordenar
maint-sort-key-date = Fecha
maint-sort-key-year = Año
maint-sort-key-event = Evento
maint-sort-key-site = Lugar
maint-sort-key-round = Ronda
maint-sort-key-white = Blancas
maint-sort-key-black = Negras
maint-sort-key-eco = ECO
maint-sort-key-result = Resultado
maint-sort-key-length = Longitud
maint-sort-key-rating = Elo
maint-sort-key-welo = Elo de las blancas
maint-sort-key-belo = Elo de las negras
maint-sort-key-country = País
maint-sort-key-month = Mes
maint-sort-key-deleted = Borrada
maint-sort-key-eventdate = Fecha del evento
maint-sort-key-variations = Variantes
maint-sort-key-comments = Comentarios
maint-twins-note = Para ser dobles, las partidas deben tener los mismos jugadores y cumplir los demás criterios de abajo. Conviene corregir antes la ortografía de los nombres.
maint-twins-criteria = Criterios
maint-twins-names-exact = Nombres de jugador exactos
maint-twins-names-four = Solo las cuatro primeras letras
maint-twins-colors = Los mismos colores
maint-twins-event = El mismo evento
maint-twins-site = El mismo lugar
maint-twins-round = La misma ronda
maint-twins-year = El mismo año
maint-twins-month = El mismo mes
maint-twins-day = El mismo día
maint-twins-result = El mismo resultado
maint-twins-eco = El mismo código ECO
maint-twins-moves = Las mismas jugadas
maint-twins-which-games = Qué partidas
maint-twins-scope-all = Todas las partidas
maint-twins-scope-filter = Partidas del filtro
maint-twins-when-deleting = Al borrar
maint-twins-skip-short = Omitir las partidas cortas (menos de 5 jugadas)
maint-twins-undelete-first = Recuperar antes todas las partidas (esto borra sus propias marcas de borrado)
maint-twins-set-filter = Poner en el filtro las partidas dobles que se van a borrar
maint-twins-keep-commented = Conservar siempre las partidas con comentarios
maint-twins-keep-variations = Conservar siempre las partidas con variantes
maint-twins-which-delete = Cuál se borra
maint-twins-delete-shorter = La partida más corta
maint-twins-delete-lower = El número de partida menor
maint-twins-delete-higher = El número de partida mayor
maint-twins-defaults = Por defecto
maint-twins-go = Buscar partidas dobles
maint-checker-title = Verificador de partidas dobles
maint-checker-position = Pareja { $position } de { $total }
maint-checker-game = Partida { $game }
maint-checker-deleted = Borrada
maint-checker-comparing = Comparando las partidas...
maint-checker-too-large = Las partidas son demasiado grandes para compararlas.
maint-checker-share = Compartir etiquetas...
maint-checker-undelete-all = Recuperar todas las partidas
maint-checker-delete-twins = Borrar las partidas dobles...
maint-cleaner-go = Ejecutar
maint-cleaner-report = Informe
maint-cleaner-step-unknown = Paso desconocido
maint-check-all = Revisar todas las partidas
maint-check-filter = Revisar las partidas del filtro
maint-check-summary = { $examined } partidas revisadas, { $problems } con algún problema
maint-check-item = Partida { $game }: { $cause }
maint-strip-title = Quitar comentarios o variantes
maint-strip-note = Quitar comentarios o variantes no se puede deshacer.
maint-strip-go = Quitar
maint-tags-list = Enumerar las etiquetas
maint-tags-filter = Filtrar por la etiqueta
maint-tags-interrupted = La búsqueda se ha interrumpido: la lista y los recuentos no son correctos.
maint-tags-add = Añadir una etiqueta
maint-tags-name = Nombre de la etiqueta
maint-tags-value = Valor
maint-tags-add-go = Añadir la etiqueta
maint-tags-note = El nombre solo admite letras, dígitos y guiones bajos. Añadir etiquetas hace crecer el archivo de partidas: el espacio solo se recupera al compactarlo.
maint-names-type = Clase de nombre que se edita
maint-names-kind-player = Jugador
maint-names-kind-event = Evento
maint-names-kind-site = Lugar
maint-names-kind-round = Ronda
maint-names-kind-rating = Elo
maint-names-kind-date = Fecha
maint-names-kind-event-date = Fecha del evento
maint-names-games = Partidas que se editan
maint-names-scope-tournament = Solo las partidas del torneo actual
maint-names-replace = Reemplazar
maint-names-with = Por
maint-names-player = Jugador
maint-names-elo = Elo
maint-names-old-date = Reemplazar (AAAA.MM.DD, * para cualquiera)
maint-names-new-date = Por (AAAA.MM.DD)
maint-names-pattern = Buscar por patrón (* y ?)
maint-names-go = Reemplazar
maint-autoload-number = Número de partida (0 para ninguna)
maint-autoload-none = Ninguna
maint-autoload-first = Primera
maint-autoload-current = Actual
maint-autoload-last = Última
maint-repair-note = Elija el archivo .si4 de una base de datos que no esté abierta. Se reconstruyen el índice y el archivo de nombres; se hacen copias de los originales y se conservan.
maint-repair-none = No se ha elegido ningún archivo
maint-repair-choose = Elegir archivo...
maint-repair-dialog-title = Elegir la base de datos que se repara
maint-repair-file-filter = Bases de datos Scid (.si4)
maint-repair-drop = Descartar también las entradas cuya partida no se puede leer
maint-repair-go = Reparar
maint-type-0 = Desconocido
maint-type-1 = Base de datos temporal
maint-type-2 = Clipbase
maint-type-3 = Archivo PGN
maint-type-4 = Mis partidas
maint-type-5 = Base de datos grande
maint-type-6 = Ajedrez por correspondencia
maint-type-7 = Ajedrez por ordenador
maint-type-8 = Índice de partidas
maint-type-9 = Colección de un jugador
maint-type-10 = Torneo
maint-type-11 = Internet
maint-type-12 = Partidas de GM
maint-type-13 = Partidas de MI
maint-type-14 = Partidas de blitz
maint-type-15 = Tácticas
maint-type-16 = Finales
maint-type-17 = Aperturas para las blancas
maint-type-18 = Aperturas para las negras
maint-type-19 = Aperturas para ambos colores
maint-type-20 = Teoría: 1.c4
maint-type-21 = Teoría: 1.d4
maint-type-22 = Teoría: 1.d4 d5
maint-type-23 = Teoría: Gambito de dama rehusado
maint-type-24 = Teoría: Defensa eslava
maint-type-25 = Teoría: 1.d4 Nf6
maint-type-26 = Teoría: 1.e4
maint-type-27 = Teoría: Defensa siciliana
maint-type-28 = Teoría: Siciliana 1.e4 c5 2.Nf3 d6 3.d4
maint-type-29 = Teoría: Defensa Caro-Kann
maint-type-30 = Teoría: Defensa francesa
maint-type-31 = Teoría: Aperturas abiertas
maint-custom-note = Cada marca tiene una descripción de hasta 8 caracteres; su primera letra aparece en la lista de partidas.
