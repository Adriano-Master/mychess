# The tournament between engines (spec M8-2b). The Scid's texts are in
# `comp.tcl` (Computer Tournament) and `english.tcl`.

action-tournament-engines = Torneo entre motores
menu-play-tournament = Torneo entre motores...
menu-play-tournament-resume = Reanudar un torneo...
menu-play-tournament-panel = Panel del torneo
pane-tournament = Torneo

tournament-title = Torneo entre motores
tournament-yes = Sí
tournament-no = No
tournament-start = Empezar
tournament-resume = Reanudar un torneo...
tournament-new = Nuevo torneo...
tournament-none = No hay ningún torneo. Empiece uno nuevo o reanude uno guardado.

tournament-section-participants = Participantes
tournament-section-tournament = Torneo
tournament-section-time = Tiempo
tournament-section-opening = Aperturas
tournament-section-engines = Motores
tournament-section-adjudication = Adjudicación
tournament-section-failures = Fallos
tournament-section-recording = Grabación

tournament-add = Añadir motor
tournament-duplicate = Duplicar
tournament-remove = Quitar
tournament-configure-engines = Configurar motores...
tournament-no-engine = No hay ningún motor registrado. Añada motores en el diálogo Motores.
tournament-engine-gone = (falta el motor)
tournament-options-hint = Opciones: Nombre=Valor; Nombre=Valor

tournament-name = Nombre
tournament-site = Lugar
tournament-scheduling = Formato
tournament-sched-round-robin = Todos contra todos
tournament-sched-carousel = Carrusel
tournament-sched-gauntlet = Uno contra todos
tournament-tested = Motor probado
tournament-cycles = Partidas por pareja

tournament-time-mode = Límite
tournament-time-clock = Reloj con incremento
tournament-time-movetime = Tiempo por jugada
tournament-time-depth = Profundidad fija
tournament-time-nodes = Nodos fijos
tournament-base = Tiempo base
tournament-increment = Incremento
tournament-movetime = Tiempo por jugada
tournament-leeway = Tolerancia
tournament-depth = Profundidad
tournament-nodes = Nodos
tournament-depth-limit = Tope por jugada
tournament-margin = Margen del watchdog
tournament-unit-seconds = segundos
tournament-unit-percent = %
tournament-unit-plies = medias jugadas
tournament-unit-cp = centipeones
tournament-unit-mb = MB
tournament-estimate = { $games ->
    [one] { $games } partida, como mucho { $time }
   *[other] { $games } partidas, como mucho { $time }
}

tournament-opening = Las partidas empiezan desde
tournament-open-initial = La posición inicial
tournament-open-current = La posición actual
tournament-open-current-first = La posición actual, solo la primera partida
tournament-open-book = Un libro
tournament-open-suite = Una colección de aperturas
tournament-book-file = Archivo del libro
tournament-book-pick = Jugada del libro
tournament-book-weighted = Al azar, según el peso
tournament-book-best = La mejor jugada
tournament-book-limit = Medias jugadas del libro (vacío: sin límite)
tournament-suite-file = Archivo de la colección
tournament-suite-order = Orden
tournament-suite-sequential = En orden
tournament-suite-random = Al azar
tournament-suite-plies = Medias jugadas que se toman de cada partida
tournament-pair-openings = La misma apertura para las dos partidas de una pareja
tournament-seed = Semilla (0: una nueva)
tournament-choose-file = Elegir archivo...
tournament-clear-file = Limpiar
tournament-no-file = No se ha elegido ningún archivo
tournament-suite-dialog-title = Elegir una colección de aperturas
tournament-suite-filter = Archivos EPD y PGN

tournament-ponder = Pensar en el tiempo del rival (ponder)
tournament-restart-each = Volver a iniciar los motores antes de cada partida
tournament-hash = Hash (vacío: como esté guardado)
tournament-threads = Hilos (vacío: como esté guardado)

tournament-adj-resign = Adjudicar una partida ganada
tournament-adj-draw = Adjudicar unas tablas
tournament-adj-max-plies = Tablas a un número de medias jugadas
tournament-adj-cp = Valoración
tournament-adj-moves = Jugadas seguidas
tournament-adj-after = Después de la jugada
tournament-adj-plies = Medias jugadas
tournament-adj-both = Los dos motores deben estar de acuerdo
tournament-adj-tablebase = Adjudicar con la tablebase Syzygy
tournament-adj-tb-pieces = Hasta este número de piezas
tournament-unit-pieces = piezas

tournament-time-loss = Partida perdida por tiempo
tournament-time-loss-loss = Cuenta como derrota
tournament-time-loss-replay = Se vuelve a jugar
tournament-retries = Veces que se vuelve a jugar una partida estropeada
tournament-max-failures = Fallos antes de que el torneo espere una decisión

tournament-comment-score = Comentario de valoración
tournament-score-eval = [%eval]
tournament-score-pct = Entre corchetes
tournament-score-text = Texto simple
tournament-score-none = Ninguno
tournament-comment-clock = Reloj en cada jugada
tournament-comment-time = Tiempo de cada jugada
tournament-claim-draws = Tablas por repetición y por 50 jugadas

tournament-resume-title = Reanudar un torneo
tournament-resume-none = No hay ningún torneo sin terminar.
tournament-resume-progress = { $played } de { $total } partidas

tournament-tab-live = En directo
tournament-tab-pairings = Emparejamientos
tournament-tab-standings = Clasificación
tournament-tab-cross = Cruzada
tournament-tab-log = Registro

tournament-pause = Pausa
tournament-continue = Continuar
tournament-stop-after = Parar después de esta partida
tournament-abort = Terminar
tournament-leave = Salir
tournament-close = Cerrar
tournament-restart = Nuevo torneo...
tournament-open-pgn = Abrir el PGN como base de datos
tournament-skip-current = Omitir la partida
tournament-adj-white = Ganan las blancas
tournament-adj-black = Ganan las negras
tournament-adj-draw-result = Tablas
tournament-progress = { $done } de { $total } partidas
tournament-summary-winners = Ganadores: { $winners }

tournament-phase-running = Jugando
tournament-phase-pausing = Pausando después de la jugada
tournament-phase-paused = En pausa
tournament-phase-decision = Esperando una decisión
tournament-phase-stopped = Parado después de una partida
tournament-phase-finished = Concluido
tournament-phase-aborted = Terminado

tournament-live-none = No se está jugando ninguna partida.
tournament-live-preparing = Iniciando los motores...
tournament-live-game = Partida { $number }, intento { $attempt }

tournament-to-front = Adelantar
tournament-skip = Omitir
tournament-redo = Volver a jugar
tournament-status-pending = Pendiente
tournament-status-playing = Jugando
tournament-status-played = { $result } ({ $how })
tournament-status-replaced = Sustituida: { $result }
tournament-status-skipped = Omitida
tournament-status-withdrawn = Retirado

tournament-term-normal = normal
tournament-term-time = pérdida por tiempo
tournament-term-rules = infracción de las reglas
tournament-term-abandoned = abandonada
tournament-term-adjudication = adjudicación
tournament-term-unterminated = sin terminar

tournament-col-rank = #
tournament-col-name = Nombre
tournament-col-played = J
tournament-col-wins = V
tournament-col-draws = T
tournament-col-losses = D
tournament-col-points = Pts
tournament-col-percent = %
tournament-col-sb = SB
tournament-col-withdrawn = retirado

tournament-export = Exportar
tournament-export-csv = CSV
tournament-export-text = Texto
tournament-export-markdown = Markdown
tournament-export-html = HTML
tournament-export-save = Guardar...
tournament-export-copy = Copiar
tournament-file-standings = clasificacion
tournament-file-cross = cruzada
tournament-save-dialog-title = Guardar la tabla

tournament-confirm-abort-title = ¿Terminar el torneo?
tournament-confirm-abort = La partida en curso se descarta sin resultado. Las partidas ya jugadas se conservan, y el torneo se puede reanudar más adelante.
tournament-confirm-adjudicate-title = ¿Decidir la partida?
tournament-confirm-adjudicate = La partida en curso termina ahora: { $result }.
tournament-confirm-skip-title = ¿Omitir la partida?
tournament-confirm-skip = La partida en curso se descarta sin resultado y se vuelve a jugar más adelante.
tournament-confirm-close-title = ¿Salir del torneo?
tournament-confirm-close = Los motores se cierran. El torneo queda guardado y se puede reanudar más adelante.
tournament-confirm-quit-title = ¿Salir con un torneo en curso?
tournament-confirm-quit = Los motores se cierran y la partida en curso se pierde. El torneo queda guardado y se puede reanudar más adelante.

tournament-decision-title = Un motor falla una y otra vez
tournament-decision-body = { $name } falló demasiadas veces. ¿Y ahora qué?
tournament-decision-retry = Volver a intentarlo
tournament-decision-withdraw = Retirarlo
tournament-decision-replace = Sustituirlo
tournament-decision-replace-with = Sustituir por
tournament-decision-later = Más tarde
tournament-decision-reopen = Responder...

tournament-status-progress = Torneo { $name }: { $done } de { $total } partidas

tournament-fail-start = no pudo iniciarse
tournament-fail-died = se detuvo
tournament-fail-hung = no respondió
tournament-fail-time = perdió por tiempo

tournament-log-started = El torneo empezó.
tournament-log-game-started = La partida { $number } empezó (intento { $attempt }).
tournament-log-game-finished = Partida { $number }: { $result } ({ $how }).
tournament-log-engine-failed = { $name } falló: { $reason }.
tournament-log-discarded = La partida { $number } se descartó.
tournament-log-withdrawn = { $name } dejó el torneo.
tournament-log-replaced = Otro motor ocupó el puesto de { $name }.
tournament-log-suite-wrapped = La colección de aperturas volvió a empezar (partida { $number }).
tournament-log-skipped = La partida { $number } se omitió.
tournament-log-redo = La partida { $number } se volverá a jugar.
tournament-log-paused = En pausa.
tournament-log-resumed = Continúa.
tournament-log-stopped = Parado después de una partida.
tournament-log-aborted = El torneo se terminó.
tournament-log-finished = El torneo ha concluido.

tournament-notice-started = Torneo empezado.
tournament-notice-finished = Torneo concluido. Ganadores: { $winners }
tournament-notice-paused = Torneo en pausa.
tournament-notice-resumed = El torneo continúa.
tournament-notice-stopped = Torneo parado después de la partida.
tournament-notice-aborted = Torneo terminado.
tournament-notice-engine-failed = { $name } falló: { $reason }.
tournament-notice-too-many-failures = { $name } falló demasiadas veces: el torneo espera una decisión.
tournament-notice-not-applicable = Eso ahora no se aplica.
tournament-notice-game-not-saved = No se pudo escribir una partida en el PGN del torneo.
tournament-notice-state-not-saved = No se pudo guardar el estado del torneo.
tournament-notice-destination-read-only = La base de datos de destino es de solo lectura: las partidas van solo al PGN.
tournament-notice-play-busy = Termine antes la partida contra el motor.
tournament-notice-already-running = Ya hay un torneo en curso.
tournament-notice-busy = Hay una anotación o un modo de entrenamiento en curso.
tournament-notice-missing-engines = Motores no encontrados: { $names }
tournament-notice-book-unreadable = No se pudo leer el libro: las partidas siguen sin él.
tournament-notice-suite-unreadable = No se pudo leer la colección de aperturas.
tournament-notice-resume-failed = No se pudo leer el torneo guardado.
tournament-notice-tablebase-unavailable = La regla de la tablebase está activada, pero no se pudo abrir ninguna tabla Syzygy: las partidas siguen sin ella.
tournament-notice-exported = Tabla exportada.
tournament-notice-export-failed = No se pudo escribir la tabla.

tournament-error-too-few = Hacen falta al menos dos participantes.
tournament-error-too-many = Demasiados participantes (como mucho 32).
tournament-error-empty-name = El participante { $number } no tiene nombre.
tournament-error-duplicate-name = El nombre { $name } está usado dos veces.
tournament-error-cycles = El número de partidas por pareja no es válido.
tournament-error-tested = Elija el motor probado del uno contra todos.
tournament-error-time = El control de tiempo no es válido ({ $what }).
tournament-error-watchdog = El margen del watchdog no es válido ({ $what }).
tournament-error-opening-data = Las aperturas necesitan más datos ({ $what }).
tournament-error-start-fen = La posición que hay en el tablero no puede empezar una partida.
tournament-error-book-limit = El número de medias jugadas del libro no es válido.
tournament-error-seed = La semilla no es válida.
tournament-error-title-long = El nombre o el lugar es demasiado largo.
tournament-error-adjudication = Una regla de adjudicación no es válida ({ $what }).
tournament-error-failure-limit = El límite de fallos no es válido.
tournament-error-too-many-games = El calendario tiene demasiadas partidas.
tournament-error-book-missing = No se encontró el libro: { $path }
tournament-error-suite = No se puede leer la colección de aperturas: { $path }

# M8-2c: games at once, Elo and LOS, time report, extra destination, XBoard.
tournament-concurrency = Partidas a la vez
tournament-concurrency-hint = aconsejado { $recommended }, como mucho { $max } en esta máquina
tournament-estimate-parallel = { $games ->
    [one] { $games } partida, { $lanes } a la vez, como mucho { $time }
   *[other] { $games } partidas, { $lanes } a la vez, como mucho { $time }
}
tournament-destination = Copiar las partidas a
tournament-dest-none = Solo el PGN
tournament-dest-slot = La base de datos actual
tournament-dest-clipbase = La Clipbase

tournament-tab-ratings = Elo
tournament-tab-time = Tiempo

tournament-col-elo = Elo
tournament-col-margin = Margen
tournament-col-los = LOS %
tournament-col-performance = Rendimiento
tournament-col-sample = Muestra
tournament-col-moves = Jugadas
tournament-col-mean = Media
tournament-col-slowest = El más lento
tournament-col-overhead = Sobrecoste
tournament-col-overruns = Excesos
tournament-col-forfeits = Banderas
tournament-col-clock-used = Reloj %
tournament-col-verdict = Veredicto

tournament-sample-empty = sin partidas
tournament-sample-very-uncertain = muy incierta
tournament-sample-low = baja
tournament-sample-fair = razonable

tournament-time-verdict-none = sin datos
tournament-time-verdict-ok = respeta el reloj
tournament-time-verdict-overruns = se pasa del tiempo
tournament-time-verdict-forfeits = perdió por tiempo

tournament-ratings-note = El Elo es relativo a los rivales con los que se jugó (0 es un resultado del 50%), con un margen del 95%. LOS es la probabilidad de ser el más fuerte. Con pocas partidas los números dicen poco.
tournament-time-note = El tiempo de respuesta se mide desde el inicio de la búsqueda hasta la jugada. El sobrecoste es el exceso medio sobre un tiempo fijo por jugada. Un motor XBoard no tiene milisegundos: con menos de un segundo por jugada se le da un segundo entero, y por eso puede aparecer como que se pasa del tiempo. Una partida que se volvió a jugar no deshace los números de la primera.

tournament-file-ratings = elo
tournament-file-time = tiempo

tournament-notice-unsupported-time = { $name } habla XBoard, que no tiene límite de nodos. Elija otro límite.
tournament-notice-concurrency-reduced = Las partidas a la vez bajaron de { $from } a { $to }, lo que esta máquina aguanta.
tournament-notice-destination-failed = No se pudo copiar una partida a la base de datos elegida. El PGN del torneo la tiene.

tournament-error-concurrency = Las partidas a la vez deben estar entre 1 y 16.
tournament-notice-destination-not-reopened = La partida se copió al archivo de la base de datos elegida, pero la base de datos no se pudo volver a abrir. Ciérrela y ábrala para ver la partida.
tournament-notice-destination-unavailable = La base de datos elegida no está disponible (se cerró o cambió, o el torneo se reanudó): las partidas van solo al PGN.
