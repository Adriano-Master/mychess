# Automatic annotation (spec M4-6): the "Configure annotation" dialog, the
# progress and the remarks. The Scid's texts (`english.tcl`) are in the
# comments.

# AnnotateTitle
annotate-title = Configurar anotación
annotate-start = Iniciar
annotate-stop = Parar
annotate-engine = Motor
annotate-engine-default = Automático
# MoveControl, Depth, Time
annotate-control = Control de jugada
annotate-control-depth = Profundidad
annotate-control-time = Tiempo
annotate-xboard-note = Este motor solo se puede limitar por tiempo.
# DepthPerMove, SecondsPerMove
annotate-depth = Profundidad por jugada
annotate-seconds = Segundos por jugada
# Blunder ("Threshold"), CutOff
annotate-threshold = Umbral
annotate-cutoff = Corte
# AddScores, AnnotateAllMoves, BlundersNotBest, Variations, No
annotate-add-score = Añadir puntuación
annotate-score-all = Todas las jugadas
annotate-score-blunders = Errores graves o jugadas no óptimas
annotate-score-variations = Variantes
annotate-score-no = No
# AddVars, AnnotateBlundersOnly, AnnotateNotBest, AnnotateAllMoves
annotate-add-vars = Añadir variantes
annotate-vars-blunders = Cuando la jugada es un error grave
annotate-vars-notbest = Cuando la jugada no es la mejor
annotate-vars-all = Todas las jugadas
annotate-vars-no = No
# AnnotateMissedMates, AnnotateEnd
annotate-missed-mates = Mates no vistos o más cortos
annotate-end = Al final de la partida
# AnnotateWhich, AnnotateAll, AnnotateWhite, AnnotateBlack
annotate-side = Qué bando
annotate-side-all = Ambos
annotate-side-white = Blancas
annotate-side-black = Negras
# ScoreFormat
annotate-score-format = Formato de la puntuación
annotate-format-plain = +1.5
annotate-format-bracket = [% +1.5]
annotate-format-eval = [%eval +1.5]
# UseBook (disabled until the books of M5)
annotate-use-book = Usar el libro
annotate-book-needs-book = Elija un libro de aperturas en Herramientas > Libros de aperturas
# FindOpeningErrors, addAnnotatorTag, AnnotateVariations, MarkTacticalExercises
annotate-opening-only = Solo los errores de la apertura
annotate-opening-moves = Jugadas de la apertura
annotate-batch = Anotar todas las partidas del filtro (se guardan en la base de datos)
annotate-add-tag = Añadir etiqueta de anotador
annotate-variations = Procesar las variantes
annotate-exercises = Marcar ejercicios tácticos
# ConfigureInformant and Informant!?, ?, ??, ?!, +=, +/-, +-, ++-
annotate-informant-show = Configurar los valores del informador...
annotate-informant-hide = Ocultar los valores del informador
annotate-informant-defaults = Por defecto
annotate-informant-interesting = Jugada interesante (!?)
annotate-informant-poor = Jugada mala (?)
annotate-informant-blunder = Error grave (??)
annotate-informant-dubious = Jugada dudosa (?!)
annotate-informant-slight = Ligera ventaja (+=)
annotate-informant-moderate = Ventaja moderada (+/-)
annotate-informant-decisive = Ventaja decisiva (+-)
annotate-informant-won = Partida ganada (++-)
# The run
annotate-estimate-moves =
    { $moves ->
        [one] { $moves } jugada por anotar
       *[other] { $moves } jugadas por anotar
    }
annotate-estimate-time = Tiempo estimado: { $minutes } min { $seconds } s
annotate-progress = Anotando... jugada { $done } de { $total }
annotate-progress-starting = Anotando... iniciando el motor
annotate-progress-batch = Anotando la partida { $game } de { $games }... jugada { $done } de { $total }
annotate-progress-batch-starting = Anotando la partida { $game } de { $games }... iniciando

# ---- remarks of the status bar ----
annotate-notice-already-running = Ya hay una anotación en marcha.
annotate-notice-no-engine = No hay ningún motor en marcha ni ninguno asignado a F2.
annotate-notice-trial-mode = Salga del modo de prueba antes de anotar.
annotate-notice-nothing-to-annotate = No hay ninguna jugada que anotar desde aquí.
annotate-notice-busy = La partida no se puede editar mientras se anota. Pulse Esc para parar.
annotate-notice-finished =
    Anotación terminada: { $plies ->
        [one] { $plies } jugada
       *[other] { $plies } jugadas
    }, { $variations ->
        [one] { $variations } variante
       *[other] { $variations } variantes
    }.
annotate-notice-cancelled = Anotación interrumpida tras { $plies ->
    [one] { $plies } jugada
   *[other] { $plies } jugadas
}; los cambios se han conservado.
annotate-notice-game-changed = La partida cambió durante la anotación; se interrumpió tras { $plies ->
    [one] { $plies } jugada
   *[other] { $plies } jugadas
}.
annotate-notice-engine-failed = El motor falló; la anotación se interrumpió tras { $plies ->
    [one] { $plies } jugada
   *[other] { $plies } jugadas
}.
annotate-notice-no-score = El motor no dio ninguna puntuación; la anotación se interrumpió tras { $plies ->
    [one] { $plies } jugada
   *[other] { $plies } jugadas
}.
annotate-notice-batch-unavailable = La anotación por lotes necesita una base de datos Scid (.si4) editable en la ranura actual.
annotate-notice-batch-dirty = Guarde o descarte la partida actual antes de anotar un lote.
annotate-notice-batch-finished = Lote terminado: { $games ->
    [one] { $games } partida anotada y guardada
   *[other] { $games } partidas anotadas y guardadas
}, { $skipped } sin jugadas.
annotate-notice-batch-stopped = Lote interrumpido: { $games } de { $total } partidas anotadas y guardadas.
