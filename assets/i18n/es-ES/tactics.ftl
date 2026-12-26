# The tactics training: "mate in N" and "find the best move" (spec M8-4).
# The Scid's texts are in `english.tcl` (MateFound, BestSolutionNotFound,
# MateNotFound, ShorterMateExists, WinWonGame, ShowSolution, ...).

action-tactics-trainer = Entrenamiento de táctica
menu-group-training = Entrenamiento
menu-play-tactics = Entrenamiento de táctica...

tactics-title = Entrenamiento de táctica
tactics-title-mate = Mate en { $n }
tactics-title-best = Encontrar la mejor jugada

tactics-status-closed = No hay ningún problema en el tablero
tactics-status-opening = Leyendo los problemas...
tactics-status-searching = Buscando el siguiente problema... ({ $count } partidas examinadas)
tactics-status-judging = Comprobando su jugada...
tactics-status-solving-mate = Le toca: encuentre el mate en { $n }
tactics-status-solving-best = Le toca: encuentre la mejor jugada
tactics-status-exhausted = Aquí no hay más problemas: todos se resolvieron o se omitieron
tactics-feedback-correct = ¡Correcto! Siga así: mate en { $n }
tactics-feedback-no-mate = Ese no: el mate forzado ya no está
tactics-feedback-longer-mate = Existe un mate más corto
tactics-feedback-not-best = No es la mejor jugada
tactics-result-perfect = ¡Resuelto al primer intento!
tactics-result-mistakes = Resuelto, después de algunos errores
tactics-result-help = Resuelto, con una pista
tactics-result-gave-up = La solución está en el tablero
tactics-result-no-attempts = Se acabaron los intentos: la solución está en el tablero
tactics-result-time-up = Se acabó el tiempo: la solución está en el tablero

tactics-notice-busy = Termine antes la partida, el torneo o el modo de análisis que está en curso
tactics-notice-unsaved-game = Guarde o descarte antes la partida del editor
tactics-notice-no-source = Elija un archivo PGN (o use la base de datos actual)
tactics-notice-source-unreadable = No se pudo leer el archivo
tactics-notice-source-upgrade = La base de datos está en el formato antiguo SI3: actualícela primero
tactics-notice-source-corrupt = Los archivos de la base de datos están dañados o son de otra versión
tactics-notice-source-unfinished = La base de datos tiene una transacción sin terminar: ábrala como base y repárela primero
tactics-notice-no-engine = Ningún motor de la lista puede dar una segunda opinión
tactics-notice-opinion-unavailable = El motor no respondió: la jugada se juzgó solo por la partida
tactics-notice-no-engine-to-play = Ningún motor UCI de la lista puede jugar la partida
tactics-notice-parked-unsaved = Cierre antes el entrenamiento: la partida que se apartó tiene cambios sin guardar
tactics-notice-no-games = El origen no tiene partidas
tactics-notice-locked = El tablero está bloqueado mientras hay un problema abierto
tactics-notice-timed-out = La petición tardó demasiado y se descartó
tactics-notice-inconclusive = No se pudo comprobar esta jugada: pruebe otra o vea la solución
tactics-notice-no-hint = No hay ninguna pista para esta posición
tactics-notice-store-not-saved = No se pudo guardar la puntuación
tactics-notice-store-unreadable = La puntuación guardada era ilegible y se apartó
tactics-notice-store-newer = La puntuación guardada es de una versión más nueva del programa y no se modificará
tactics-notice-source-changed = La base de datos cambió o se cerró, así que el entrenamiento terminó

tactics-stats = Resueltos { $solved } de { $shown } ({ $percent }%), racha { $streak } (mejor { $best }), media { $time }
tactics-hint-piece = Pista: mueva la pieza de { $square }
tactics-time-limit = límite { $count } s
tactics-attempts = intentos { $count }/{ $max }

tactics-hint = Pista
tactics-hint-tip = Mostrar qué pieza hay que mover, y después la jugada
tactics-show-solution = Mostrar la solución
tactics-show-solution-tip = Rendirse y ver la solución en el tablero
tactics-retry = Reintentar
tactics-retry-tip = Volver a plantear el mismo problema
tactics-continue = Continuar
tactics-continue-tip = Seguir jugando contra el motor desde esta posición
tactics-next = Siguiente problema
tactics-next-tip = Ir al siguiente problema (omite este si no está resuelto)
tactics-close = Cerrar
tactics-close-tip = Terminar el entrenamiento y recuperar su partida

tactics-mode = Entrenamiento
tactics-mode-mate = Mate en N
tactics-mode-best = Mejor jugada
tactics-source = Problemas de
tactics-source-file = Archivo (SI4 o PGN)
tactics-source-base = Base de datos actual (filtro)
tactics-choose-file = Elegir...
tactics-file-dialog-title = Elegir el archivo con los problemas
tactics-file-filter = Bases de datos Scid y archivos PGN
tactics-second-opinion = Preguntar al motor cuando mi jugada no sea la de la partida
tactics-flagged-only = Solo las partidas con la marca de táctica (bases de datos)
tactics-beyond-limit =
    { $count ->
        [0] Ningún problema de mate queda fuera del límite
        [one] { $count } problema de mate de más de { $limit ->
            [one] { $limit } jugada
           *[other] { $limit } jugadas
        } se omitió: suba "Mate más largo"
       *[other] { $count } problemas de mate de más de { $limit ->
            [one] { $limit } jugada
           *[other] { $limit } jugadas
        } se omitieron: suba "Mate más largo"
    }
tactics-scan-mates = Buscar mates en las partidas sin marcadores
tactics-no-file = No se ha elegido ningún archivo
tactics-order = Orden
tactics-order-sequential = En secuencia
tactics-order-random = Al azar
tactics-mate-min = Mate más corto
tactics-mate-max = Mate más largo
tactics-difficulty-min = Dificultad más baja
tactics-difficulty-max = Dificultad más alta
tactics-elo-min = Elo más bajo
tactics-elo-max = Elo más alto
tactics-attempts-label = Intentos por problema
tactics-time-limit-label = Límite de tiempo (segundos)
tactics-include-solved = Mostrar los problemas ya resueltos
tactics-hints = Permitir pistas
tactics-accept-longer = Aceptar un mate hasta dos jugadas más largo
tactics-reset = Reiniciar la puntuación
tactics-reset-confirm = Haga clic otra vez para confirmar
tactics-reset-tip = Borra la puntuación de este modo y los problemas resueltos de este origen
tactics-off = sin límite
tactics-cancel = Cancelar
tactics-start = Empezar
