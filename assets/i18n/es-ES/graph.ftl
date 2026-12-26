# The score and time graph (spec M4-7). The equivalents of the Scid's texts
# are in the comments (`english.tcl`).

pane-graph = Gráfico de la partida
menu-view-pane-graph = Gráfico de la partida
menu-tools-graph = Gráfico de puntuación
action-toggle-graph-pane = Mostrar u ocultar el gráfico de puntuación

# Auto, Score, Time, Score Combo, Time Combo
graph-kind-auto = Automático
graph-kind-score = Puntuación
graph-kind-time = Tiempo
graph-kind-score-combo = Puntuación combinada
graph-kind-time-combo = Tiempo combinado

# GraphOptionsBar "Highlight Current Move"
graph-highlight = Resaltar la jugada actual
graph-highlight-tip = Marca la barra de la jugada que está en el tablero.
# GraphOptionsWhite / GraphOptionsBlack ("Invert White" / "Invert Black"):
# the flag names the side to move in the evaluated position.
graph-invert-white = Invertir blancas
graph-invert-white-tip = Invierte las puntuaciones anotadas tras las jugadas de las negras (posiciones con las blancas en juego), para los motores que informan desde el punto de vista del bando que mueve.
graph-invert-black = Invertir negras
graph-invert-black-tip = Invierte las puntuaciones anotadas tras las jugadas de las blancas (posiciones con las negras en juego), para los motores que informan desde el punto de vista del bando que mueve.

graph-empty = No hay puntuaciones ni tiempos en esta partida
graph-hover-score = { $move } { $value }
graph-hover-time = { $move } { $value } s
graph-style-line = Línea continua
graph-style-line-tip = Dibuja las puntuaciones como una sola curva con la ventaja rellenada; sin marcar, una barra por jugada, como en Scid.

# ---- classes of the game report (M4-10a) ----
report-class-brilliant = Brillante
report-class-great = Excelente
report-class-best = Mejor
report-class-excellent = Muy buena
report-class-good = Buena
report-class-book = Libro
report-class-inaccuracy = Imprecisión
report-class-mistake = Error
report-class-miss = Ocasión perdida
report-class-blunder = Error grave

# Game report panel (spec M4-10b)
menu-tools-report = Informe de la partida
pane-report = Informe
report-side-white = Blancas
report-side-black = Negras
report-accuracy = Precisión
report-preset-fast = Rápido
report-preset-standard = Estándar
report-preset-deep = Profundo
report-generate = Generar el informe
report-regenerate = Analizar de nuevo
report-clear = Limpiar
report-empty = Analice la partida entera con el motor para ver cómo se compara cada jugada con la mejor. La partida no se modifica.
report-running = Analizando la partida con el motor... entretanto la partida no se puede editar.
report-partial = Informe parcial: { $done } de { $total } jugadas analizadas.
report-moments = Jugadas para repasar
report-moments-filtered = Jugadas de la clase elegida
report-no-moments = No hay ninguna jugada que mostrar.
report-moment-loss = -{ $loss } pts
report-estimate-note = La precisión y las clases son estimaciones basadas en modelos públicos de probabilidad de victoria; no coinciden con ningún sitio web.
report-progress = Analizando... jugada { $done } de { $total }
report-progress-starting = Analizando... arrancando el motor
annotate-notice-report-stopped = El informe se detuvo tras { $plies } de { $total } jugadas; se ha conservado el informe parcial.
report-write = Escribir en la partida
report-write-tip = Escribe en la partida las evaluaciones, las marcas de las jugadas y la mejor línea de cada fallo (un solo paso de deshacer).
report-from-game = Usar las evaluaciones de la partida
report-from-game-tip = Construye el informe a partir de los comentarios [%eval] que ya están en la partida, sin motor. Así no se conoce la mejor jugada.
annotate-notice-report-written = Informe escrito en la partida: { $moves } jugadas valoradas y { $variations ->
    [one] { $variations } variante
   *[other] { $variations } variantes
} añadidas.
annotate-notice-report-no-evals = La partida no tiene evaluaciones ([%eval]) con las que construir un informe.
annotate-notice-report-continued-other-engine = El motor que empezó el informe ha desaparecido: el análisis ha continuado con otro, así que las evaluaciones pueden diferir.
annotate-notice-review-move-ignored = Busque la mejor jugada en el tablero: añadir jugadas y variantes está en pausa durante el repaso.
annotate-notice-report-write-failed = No se ha podido escribir el informe en la partida.
annotate-notice-report-kept = Ejecución cancelada tras { $plies } jugadas; se ha conservado el informe anterior, de { $kept } jugadas.
report-review-start = Repasar las jugadas de:
report-review-both = Ambos
report-review-title = Momento { $index } de { $total }
report-review-looking-best = Se jugó { $played }, { $class }: pierde unos { $loss } puntos. La mejor jugada era { $best }.
report-review-looking = Se jugó { $played }, { $class }: pierde unos { $loss } puntos.
report-review-trying = Encuentre en el tablero una jugada mejor que { $played }.
report-review-hint = Esa no. Pista: mueva la pieza de { $square }.
report-review-solved = ¡Correcto! { $best } es la mejor jugada.
report-review-revealed = La mejor jugada era { $best }.
report-review-try = Intentar de nuevo
report-review-show-best = Ver la mejor jugada
report-review-previous = Anterior
report-review-next = Siguiente
report-review-exit = Salir
report-review-arrow = Mostrar la flecha de la mejor jugada

# Report: settings, continue, user side, time left, board marks (M4-10 close)
report-configure = Configurar...
report-continue = Continuar el análisis
report-continue-tip = Analiza solo las jugadas a las que no llegó la ejecución interrumpida; las ya analizadas se conservan.
report-progress-eta = Analizando... jugada { $done } de { $total }, quedan unos { $time }
report-user-side = Yo jugaba con:
report-user-none = Sin definir
report-user-ask = Elija su bando para ver primero su precisión y sus errores.
report-side-you = { $side } (usted)
report-review-keys = Las teclas Izquierda y Derecha van al momento anterior y al siguiente.
report-config-title = Configurar el informe
report-config-limit-label = Límite de cada búsqueda
report-config-limits = Clases de jugada: pérdida de probabilidad de victoria, en puntos
report-config-limit = { $class }: hasta
report-config-last = Por encima del último límite, una jugada es { $class }.
report-config-marks = Mostrar la clase de la jugada en su casilla del tablero
report-config-defaults = Restaurar los valores por defecto
report-config-note = Brillante, Excelente, Libro y Ocasión perdida tienen sus propias reglas y no se cambian aquí.
