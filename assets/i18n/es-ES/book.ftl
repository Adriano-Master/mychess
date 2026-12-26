# The book window: one Polyglot book, with a second one to compare (spec M5-6,
# M5-6c). The equivalents of the Scid's texts are in `english.tcl` 148, 168,
# 333, 746-749.

pane-book = Libros de aperturas
menu-tools-book = Libros de aperturas
pane-close-book = Cerrar el panel de libros de aperturas

book-title-first = Libro 1
book-title-second = Libro 2
book-compare = Comparar
book-compare-tip = Comparar con otro libro
book-compare-close-tip = Cerrar la comparación
book-tools-title = Herramientas
book-opening-issue-badge = Problema con el libro de aperturas
book-tools-show-tip = Mostrar las herramientas (editar pesos, añadir líneas, crear y fusionar libros)
book-tools-hide-tip = Ocultar las herramientas
book-tools-hint = Ahora se puede editar la tabla: escriba un peso, duplíquelo, divídalo a la mitad o quite una jugada.
book-group-edit = Editar esta posición
book-untitled = (sin archivo)
book-changed = Modificado
book-empty-slot = Todavía no hay ningún libro. Abra un archivo o cree uno nuevo.
book-entries = { $count ->
    [one] 1 registro
   *[other] { $count } registros
}
book-read-only = Solo lectura
book-is-opening = Libro de aperturas

book-open = Abrir libro...
book-new = Nuevo libro
book-save = Guardar libro
book-save-as = Guardar libro como...
book-close-book = Cerrar el libro (el archivo se conserva)
book-use-as-opening = Usar como libro de aperturas
book-use-this = Usar este libro
book-use-first = Usar el libro 1
book-use-second = Usar el libro 2

book-col-move = Jugada
book-col-weight = Peso
book-col-percent = %
book-no-moves = El libro no tiene ninguna jugada en esta posición.
book-not-standard = Un libro Polyglot solo contiene posiciones de ajedrez estándar.
book-game-move = La partida juega: { $san }
book-others = Otras jugadas
book-others-tip = Haga clic en una jugada para añadirla al libro con peso 1
book-weight-tip = Escriba un peso de 1 a 65520 y pulse Intro
book-double = x2
book-half = /2
book-double-tip = Duplicar el peso
book-half-tip = Dividir el peso a la mitad
book-remove-move-tip = Quitar esta jugada del libro

book-add-game-move = Añadir jugada
book-add-line = Añadir línea
book-remove-line = Quitar línea
book-import-branch = Importar rama
book-copy-from-other = Copiar del otro
book-add-game-move-tip = Añadir la jugada que la partida juega a continuación, con peso 1
book-add-line-tip = Añadir la línea principal de la partida desde esta posición, con peso 1
book-remove-line-tip = Quitar la línea principal de la partida desde esta posición
book-import-branch-tip = Añadir todas las líneas de la partida desde esta posición, variantes incluidas
book-copy-tip = Sustituir las jugadas de esta posición por las del otro libro

book-confirm-close = El libro tiene cambios sin guardar. ¿Cerrarlo de todos modos?
book-confirm-yes = Cerrar y descartar
book-confirm-no = Conservar

book-create-title = Crear a partir del filtro
book-create-games = { $count ->
    [one] 1 partida en el filtro
   *[other] { $count } partidas en el filtro
}
book-create-max-ply = Medias jugadas por partida
book-create-min-games = Mínimo de partidas
book-create-min-score = Puntuación mínima (%)
book-create-only-white = Solo las blancas
book-create-only-black = Solo las negras
book-create-uniform = Mismo peso
book-create-make = Crear libro
book-create-into-first = En el libro 1
book-create-into-second = En el libro 2
book-create-stop = Parar
book-create-stop-tip = Parar la creación del libro; no se conserva nada

book-merge-title = Fusionar libros
book-merge-keep-first = Conservar el libro 1
book-merge-sum = Sumar los pesos
book-merge-button = Fusionar en el libro 1

book-opening-title = Libro de aperturas para la anotación
book-opening-none = Ninguno elegido
book-opening-clear = No usar ninguno
book-opening-loaded = { $name } (cargado)

book-notice-saved = El libro se guardó.
book-notice-created = Libro creado: { $used } partidas usadas, { $skipped } dejadas fuera, { $entries } registros.
book-notice-merged = Libros fusionados: { $written } registros escritos, { $skipped } dejados fuera.
book-notice-added = { $count ->
    [one] 1 jugada añadida.
   *[other] { $count } jugadas añadidas.
}
book-notice-removed = { $count ->
    [one] 1 jugada quitada.
   *[other] { $count } jugadas quitadas.
}
book-notice-copied = Las jugadas se copiaron.
book-notice-opening-loaded = El libro de aperturas se leyó.
book-notice-create-cancelled = Detenido. No se creó ningún libro.
book-dismiss = Descartar

book-issue-not-found = El archivo no existe.
book-issue-unreadable = El archivo no se puede leer como libro Polyglot.
book-issue-too-short = El archivo es demasiado corto para ser un libro.
book-issue-too-large = El archivo es demasiado grande para un libro.
book-issue-read-only = El libro es de solo lectura.
book-issue-no-path = El libro todavía no tiene archivo. Use Guardar como.
book-issue-write-failed = No se pudo escribir el libro.
book-issue-unsupported = Las posiciones de Chess960 y las posiciones preparadas no pueden estar en un libro Polyglot.
book-issue-illegal-move = La jugada no es legal aquí.
book-issue-zero-weight = El peso no puede ser cero. Quite la jugada en su lugar.
book-issue-weight-too-large = El peso no puede pasar de 65520.
book-issue-too-many-moves = Una posición puede tener como mucho 100 jugadas en un libro.
book-issue-not-a-number = El peso debe ser un número entero.
book-issue-already-there = La jugada ya está en el libro.
book-issue-nothing-to-add = No hay nada después de esta posición que se pueda usar.
book-issue-branch-too-big = La rama tiene demasiadas líneas para importarla.
book-issue-unsaved-changes = El libro tiene cambios sin guardar.
book-issue-no-book = Abra o cree un libro primero.
book-issue-no-games = La base de datos actual no tiene ninguna partida en su filtro.
book-issue-busy = El libro está ocupado con otra operación.
book-issue-cancelled = La operación se detuvo.
book-issue-internal = La operación falló.

book-dialog-open-title = Abrir un libro de aperturas
book-dialog-save-title = Guardar el libro de aperturas
book-dialog-filter = Libros de aperturas (*.bin)

action-toggle-book-pane = Mostrar u ocultar el panel de libros de aperturas

book-quit-title = Libros de aperturas con cambios sin guardar
book-quit-message = Algunos libros de aperturas tienen cambios sin guardar. ¿Guardarlos antes de salir?
book-quit-save = Guardar
book-quit-discard = Descartar
book-quit-cancel = Cancelar

book-export-title = Exportar la rama a PGN
book-export-hint = Escribe las líneas del libro que empiezan en la posición actual, una partida por línea, primero las jugadas de más peso.
book-export-max-plies = Medias jugadas por línea
book-export-max-lines = Máximo de líneas
book-export-min-weight = Peso mínimo (0: todas)
book-export-make = Exportar la rama a PGN…
book-export-first = Exportar el libro 1…
book-export-second = Exportar el libro 2…
book-export-tip = Exportar a un archivo PGN las líneas de este libro que empiezan en la posición actual
book-export-stop = Parar
book-export-stop-tip = Parar la exportación; el archivo no se escribe
book-export-dialog-title = Exportar la rama a PGN
book-export-dialog-filter = Archivos PGN (*.pgn)
book-notice-exported = { $count ->
    [0] No se exportó ninguna línea.
    [one] 1 línea exportada.
   *[other] { $count } líneas exportadas.
}
book-notice-exported-truncated = { $count ->
    [0] No se exportó ninguna línea.
    [one] 1 línea exportada; el límite de líneas cortó la rama.
   *[other] { $count } líneas exportadas; el límite de líneas cortó la rama.
}
book-notice-export-cancelled = Detenido. No se escribió ningún archivo.
book-issue-empty-branch = El libro no tiene ninguna jugada en esta posición.
book-issue-protected-file = Ese archivo pertenece a una base de datos o a un libro que están abiertos. Elija otro nombre.
book-issue-file-exists = Ya existe un archivo con ese nombre. Elija otro nombre.
book-notice-export-stopping = Deteniendo la exportación…
book-notice-export-finished = { $count ->
    [0] La exportación ya había terminado; no se escribió ninguna línea.
    [one] Demasiado tarde para parar: el archivo se escribió con 1 línea.
   *[other] Demasiado tarde para parar: el archivo se escribió con { $count } líneas.
}
book-issue-bad-name = El nombre del archivo no es texto válido. Elija otro nombre.
