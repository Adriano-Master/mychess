# The analysis panel (spec M4-4): one section per running engine. The
# equivalents of the Scid's texts are in the comments (`english.tcl`).

pane-analysis = Análisis
menu-view-pane-analysis = Análisis
action-toggle-analysis-pane = Mostrar u ocultar la ventana de análisis

analysis-empty = No hay ningún motor en marcha. Inicie uno en Herramientas > Motores...

# ---- state of a section ----
analysis-state-starting = iniciando...
analysis-state-restarting = reiniciando...
analysis-state-stopping = deteniendo...
analysis-state-stopped = detenido
analysis-state-checkmate = (jaque mate)
analysis-state-stalemate = (rey ahogado)
analysis-state-failed = falló: { $reason }

# ---- buttons (label, then tooltip; the tooltips are the Scid's) ----
analysis-tip-start = Iniciar el motor
analysis-tip-stop = Detener el motor
analysis-btn-add-move = + Jugada
analysis-tip-add-move = Añadir jugada (clic derecho: añadir puntuación)
analysis-btn-add-line = + Línea
analysis-tip-add-line = Añadir variante (clic derecho: segunda línea)
analysis-btn-add-all = + Todas
analysis-tip-add-all = Añadir todas las variantes (clic derecho: solo la segunda línea; Ctrl+clic: solo las primeras jugadas)
analysis-tip-add-this-line = Añadir esta línea
analysis-lines = Líneas
analysis-tip-lines = Número de líneas
analysis-btn-lock = Bloquear
analysis-btn-locked = Bloqueado
analysis-tip-lock = Bloquear el motor en la posición actual
analysis-tip-unlock = Bloqueado en { $description }. Haga clic para desbloquear.
analysis-btn-exclude = Excluir
analysis-tip-exclude = Excluir jugada
analysis-tip-excluded = Jugadas excluidas: { $moves }
analysis-btn-priority = CPU baja
analysis-tip-priority = Prioridad baja de CPU (reinicia el motor)
analysis-btn-info = Info
analysis-tip-info = Mostrar la información del motor
analysis-btn-display-hidden = Oculto
analysis-btn-display-nowrap = Sin ajuste
analysis-btn-display-wrap = Con ajuste
analysis-tip-display = Cómo se muestran las líneas: ocultas, sin ajuste, con ajuste (clic central)
analysis-btn-stats = Actualizar
analysis-tip-stats = Pedir sus estadísticas al motor
analysis-btn-log = Registro
analysis-tip-log = Registro del motor
analysis-tip-close = Cerrar este motor
analysis-unsupported = No compatible con este motor.
analysis-unavailable-locked = No disponible mientras la posición está bloqueada.
analysis-unavailable-no-lines = Todavía no hay líneas.

# ---- lines ----
analysis-click-to-see = Haga clic aquí para ver las jugadas
analysis-history-line = { $depth } [{ $score }]  { $moves } ({ $time } s)
analysis-locked-hint = Bloqueado en { $description }
analysis-lock-start = posición inicial
analysis-lock-file-game = { $file }, partida { $game }, { $move }
analysis-lock-game = partida { $game }, { $move }
analysis-lock-vardepth =  (profundidad de variante { $depth })

# ---- information lines ----
analysis-info-main = { $score }  Prof.: { $depth }  Nodos: { $nodes }  Tiempo: { $time } s
analysis-info-extra = NPS: { $nps }  Hash: { $hash }  Carga: { $load }  TB: { $tb }  Actual: { $current }

# ---- exclusion box ----
analysis-exclude-title = Excluir jugadas
analysis-exclude-help = Jugadas en SAN, separadas por espacios o comas. Déjelo vacío para limpiar.
analysis-exclude-placeholder = p. ej. Nf3, d4

# ---- engine log ----
analysis-log-auto = Auto
analysis-log-update = Actualizar
analysis-log-find = Buscar
analysis-log-save = Guardar como...
analysis-log-close = Cerrar
analysis-log-empty = El registro está vacío.
analysis-log-save-title = Guardar el registro del motor
analysis-log-filter = Archivos de registro

# ---- remarks of the status bar ----
analysis-notice-at-game-end = Esta posición es el final de la partida: use Añadir jugada o Añadir puntuación.
analysis-notice-line-truncated = La línea tiene una jugada que no se puede jugar; { $count ->
    [one] se añadió { $count } jugada.
   *[other] se añadieron { $count } jugadas.
}
analysis-notice-exclude-invalid = "{ $token }" no es una jugada legal aquí.
analysis-notice-exclude-all = Debe quedar al menos una jugada para la búsqueda.
analysis-notice-exclude-unsupported = Este motor no puede excluir jugadas.
analysis-notice-multipv-unsupported = Este motor no tiene la opción MultiPV.
analysis-notice-locked = No disponible mientras el análisis está bloqueado.
analysis-notice-log-saved = Se guardó el registro del motor.

# ---- M4-5: arrows, evaluation bar and traffic lights ----
analysis-btn-arrows = Flechas
analysis-tip-arrows = Mostrar las flechas de este motor en el tablero (haga clic de nuevo para ocultarlas)
analysis-arrow-mode-arrows = Flechas
analysis-arrow-mode-sequence = Secuencia
analysis-arrow-seq-both = Secuencia: ambos lados
analysis-arrow-seq-white = Secuencia: jugadas de las blancas
analysis-arrow-seq-black = Secuencia: jugadas de las negras
analysis-arrow-seq-len = Jugadas en la secuencia
action-toggle-eval-bar = Mostrar u ocultar la barra de evaluación
action-toggle-traffic-lights = Mostrar u ocultar el semáforo MultiPV
action-toggle-arrow-numbers = Numerar o no las flechas del motor

# ---- M4-6 and M4-8: annotation and engine modes ----
analysis-btn-annotate = Anotar
analysis-tip-annotate = Anotar la partida con este motor
analysis-tip-annotate-stop = Detener la anotación (se conservan los cambios)
# FinishGame, Training
analysis-btn-threat = Amenaza
analysis-tip-threat = Análisis de amenaza: pasa el turno (jugada nula) y analiza la posición (haga clic de nuevo para salir)
analysis-tip-threat-check = No hay amenaza en jaque
analysis-btn-finish-game = Terminar la partida
analysis-tip-finish-game = El motor juega por ambos lados hasta el final de la partida
analysis-btn-training = Entrenamiento
analysis-tip-training = El motor responde a cada una de sus jugadas
analysis-threat-label = Amenaza del rival:
analysis-training-thinking = Pensando.....
analysis-training-your-move = Su turno.....
# AnnotateTime ("Seconds per Move"), "Engine thinking time"
analysis-training-title = Tiempo de reflexión del motor
analysis-training-help = El motor responde a cada una de sus jugadas después de este tiempo (0,1 a 300 s; otros valores se ajustan).
analysis-training-seconds = Segundos por jugada
analysis-training-start = Iniciar
analysis-tip-commandeered = No disponible mientras el motor juega
analysis-mode-conflict = Otro modo, la reproducción automática o una anotación estaba en curso: solo se ejecuta uno a la vez.
analysis-mode-trial = Salga antes del modo de prueba.
analysis-mode-shootout-busy = El motor está jugando la partida: deténgalo antes de editar.
analysis-mode-ended-checkmate = Detenido: jaque mate.
analysis-mode-ended-stalemate = Detenido: rey ahogado.
analysis-mode-ended-insufficient-material = Detenido: material insuficiente.
analysis-mode-ended-fifty-moves = Detenido: regla de las cincuenta jugadas.
analysis-mode-ended-repetition = Detenido: triple repetición.
analysis-mode-ended-no-move = Detenido: el motor no dio ninguna jugada.
analysis-mode-ended-engine-error = Detenido: el motor falló o dio jugadas que no se pueden jugar.
analysis-mode-ended-user-stopped = Detenido.
analysis-mode-ended-game-changed = Detenido: la partida cambió.
