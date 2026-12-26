status-ready = Listo
status-turn-white = Juegan las blancas ({ $move })
status-turn-black = Juegan las negras ({ $move })
status-check = Jaque
status-checkmate = Jaque mate
status-stalemate = Rey ahogado
status-modified = Modificada
status-notice-illegal-move = Jugada ilegal
status-notice-null-move-in-check = No se permite una jugada nula estando en jaque
status-notice-prompt-pending = Responda primero al diálogo abierto
status-notice-stale-node = Esa posición ya no existe
status-notice-no-move-here = Aquí no hay ninguna jugada
status-notice-not-a-variation = Eso no es una variante
status-notice-not-in-variation = No está dentro de una variante
status-notice-undo-disabled = Deshacer no está disponible en el modo de prueba
status-notice-unreadable-move = Jugada ilegible: { $text }
status-notice-game-too-large = La partida es demasiado grande
status-notice-other = Operación no realizada
status-file-error = { $reason } ({ $path })
file-error-not-found = Archivo no encontrado
file-error-permission-denied = Permiso denegado
file-error-already-exists = El archivo ya existe
file-error-too-large = El archivo supera el límite de { $limit } MiB
file-error-unsupported-encoding = Codificación de texto no admitida: { $encoding }
file-error-corrupt-gzip = El archivo comprimido está dañado
file-error-no-games-found = No se ha encontrado ninguna partida en el archivo
file-error-encoding-lossy = La codificación del archivo no admite todos los caracteres de la partida
file-error-io = No se ha podido leer ni escribir el archivo
clipboard-error-empty = El portapapeles está vacío
clipboard-error-too-large = El texto del portapapeles supera el límite de { $limit } MiB
clipboard-error-unavailable = No se ha podido leer el portapapeles
clipboard-error-write-failed = No se ha podido escribir en el portapapeles
paste-fen-error-empty = No hay ninguna posición que pegar
paste-fen-error-invalid = El portapapeles no contiene un FEN válido: { $excerpt }
app-notice-host-effect-not-handled = El programa no ha podido llevar a cabo esa petición
setup-chess960-unsupported = Todavía no se pueden componer a mano posiciones de Chess960
prefs-issue-invalid-value = Valor no válido de { $key } en las preferencias; se ha usado el predeterminado
prefs-issue-clamped = El valor de { $key } en las preferencias estaba fuera de rango y se ha ajustado
prefs-issue-newer-version = Las preferencias son de una versión más reciente ({ $found })
prefs-issue-unreadable = No se ha podido leer el archivo de preferencias; se usan los valores predeterminados
prefs-issue-save-failed = No se han podido guardar las preferencias
prefs-issue-no-config-dir = No hay carpeta de configuración; las preferencias no se guardan
shortcut-issue-unknown-action = Acción desconocida en los atajos: { $name }
shortcut-issue-invalid-binding = Tecla no válida para { $action }: { $text }
shortcut-issue-conflict = La tecla de { $action } ya la usa { $other }
status-move-entry = Escriba la jugada: [{ $text }] { $candidates }
status-altered = alterada
status-read-only = solo lectura
app-notice-save-in-progress = Ya hay un guardado en curso
file-error-needs-confirmation = El archivo necesita una confirmación antes de reemplazarlo
status-move-entry-no-match = Ninguna jugada legal empieza por "{ $text }"
status-comment-too-long = El comentario es demasiado largo.
status-nothing-to-strip = No hay nada que quitar.
status-nag-draft-discarded = Las anotaciones escritas no se han guardado: una de ellas no es una anotación conocida.
base-notice-no-free-slot = Hay demasiadas bases de datos abiertas; cierre una primero
base-notice-open-in-progress = Ya se está abriendo una base de datos
base-notice-already-in-clipbase = Ya está en la Clipbase
base-notice-clipbase-empty = La Clipbase no tiene partidas que pegar
base-error-si3-needs-upgrade = Esta base de datos está en el formato antiguo SI3; conviértala antes a SI4
base-error-corrupt = Los archivos de la base de datos están dañados o tienen una versión no admitida
base-error-pending-journal = La base de datos tiene una operación sin terminar y hay que repararla primero
base-error-unsupported-format = El archivo no es un texto PGN
base-error-too-many-games = El archivo tiene más partidas de las que se pueden abrir
base-error-too-large = Las partidas ocupan demasiada memoria
base-error-out-of-memory = No hay memoria suficiente para abrir la base de datos
base-error-no-games = El archivo no tiene partidas
base-error-cancelled = Se ha cancelado la apertura
base-error-game-unreadable = La partida no se puede leer
base-error-clipbase-limit = La Clipbase ha alcanzado su límite de partidas
base-error-unencodable = La partida no se puede guardar en una base de datos
base-error-unsupported-start = La partida no se puede guardar en una base de datos porque empieza desde una posición de Chess960 (o desde otra que SI4 no admite). Guárdela como PGN con Archivo > Guardar como...
base-error-internal = Error interno
base-notice-not-activated = Se ha abierto una base de datos, pero no se ha seleccionado; responda primero a la pregunta sobre la partida
base-notice-game-not-loaded = La partida no se ha cargado porque hay abierta una pregunta sobre la partida actual; inténtelo de nuevo
base-notice-list-busy = Todavía se está ejecutando una búsqueda, una ordenación o una copia; espere a que termine o cancélela
base-notice-not-found = No se ha encontrado ninguna partida; la lista ha vuelto al principio
base-notice-filtered = { $removed } partidas quitadas del filtro
base-notice-copied = { $count } partidas copiadas a la Clipbase
base-notice-read-only = Esta base de datos no se puede modificar (un archivo PGN, la Clipbase o una base de solo lectura)
base-notice-nothing-selected = Seleccione antes una o más partidas
base-notice-unreadable-entries = { $count } partidas no se han podido leer y se han quitado del filtro
base-error-already-open = La base de datos está abierta para escritura en otro sitio
base-error-read-only = La base de datos es de solo lectura
base-error-stale = La base de datos cambió en el disco; se ha vuelto a cargar y no se ha escrito nada
base-notice-stale = La base de datos cambió mientras se ejecutaba la operación; el resultado se ha descartado
base-notice-list-reset = La base de datos se ha vuelto a cargar con otro número de partidas; el filtro, la selección y la ordenación se han reiniciado
base-error-name-limit = La base de datos no admite más nombres (jugadores, eventos, lugares o rondas)
base-notice-copy-same = No se puede copiar: el origen y el destino son la misma base de datos ({ $from })
base-notice-copy-source-closed = No se puede copiar de { $from } a { $to }: la base de datos de origen no está abierta
base-notice-copy-target-closed = No se puede copiar de { $from } a { $to }: la base de datos de destino no está abierta
base-notice-copy-target-read-only = No se puede copiar de { $from } a { $to }: el destino es de solo lectura
base-notice-copy-empty-filter = No se puede copiar de { $from } a { $to }: el filtro del origen no tiene partidas
base-notice-copy-nothing-selected = No se puede copiar de { $from } a { $to }: no hay ninguna partida seleccionada
base-notice-filter-copied = { $count ->
    [one] Una partida copiada
   *[other] { $count } partidas copiadas
} de { $from } a { $to }
base-notice-copy-cancelled = Copia de { $from } a { $to } interrumpida: { $count ->
    [one] se copió una partida
   *[other] se copiaron { $count } partidas
}
base-notice-copy-failed = La copia de { $from } a { $to } falló tras { $count ->
    [one] una partida
   *[other] { $count } partidas
}: { $reason }
base-notice-filter-copied-notes = { $count ->
    [one] Una partida copiada
   *[other] { $count } partidas copiadas
} de { $from } a { $to }{ $truncated ->
    [0] {""}
    [one] ; se acortó un nombre para que cupiera en el formato
   *[other] ; se acortaron { $truncated } nombres para que cupieran en el formato
}{ $reset ->
    [0] {""}
   *[other] ; la lista del destino se reinició porque el archivo tenía otro número de partidas
}
base-notice-browser-limit = El explorador solo muestra las primeras { $shown } de { $asked } partidas

bookmark-notice-added = Favorito añadido
bookmark-notice-cannot-add = Solo se puede añadir a favoritos una partida de una base de datos abierta
bookmark-notice-path-not-utf8 = La ruta de esta base de datos no se puede guardar en un favorito
bookmark-notice-tree-full = Los favoritos están llenos o las carpetas están demasiado anidadas
bookmark-notice-base-unavailable = No se puede abrir la base de datos del favorito «{ $title }»
bookmark-notice-game-not-found = No hay ninguna partida a la que ir para el favorito «{ $title }»
bookmark-notice-dropped = { $count ->
    [one] Se ha dejado fuera un favorito no válido
   *[other] Se han dejado fuera { $count } favoritos no válidos
}
bookmark-notice-file-unreadable = No se ha podido leer el archivo de favoritos y se ha apartado
bookmark-notice-newer-version = El archivo de favoritos es de una versión más reciente; se ha conservado una copia de seguridad
bookmark-notice-save-failed = No se han podido guardar los favoritos
base-error-exists = Ya existe una base de datos con ese nombre; no se ha creado nada
base-error-import-self = Un archivo de origen es uno de los archivos de la base de datos y se ha omitido
base-error-export-self = El destino es el archivo de una base de datos abierta: elija otro nombre
status-chess960 = Chess960
status-chess960-number = Chess960 n.º { $n }
