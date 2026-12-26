# Calculation of variants, the Stoyko exercise (spec M8-6). The Scid's texts
# are in `english.tcl` (Calvar, ConfigureCalvar, ToolsTrainCalvar,
# DoneWithPosition).

action-calvar-trainer = Cálculo de variantes
menu-play-calvar = Cálculo de variantes...

calvar-title = Cálculo de variantes
calvar-title-white = Cálculo de variantes: juegan las blancas
calvar-title-black = Cálculo de variantes: juegan las negras

calvar-status-entering = Calcule de cabeza y escriba las líneas que encuentre. Termine cada una con su evaluación.
calvar-status-ready = Ya puede pulsar "Listo", o dar más líneas.
calvar-status-evaluating = El motor está evaluando sus líneas...
calvar-status-waiting-root = Esperando a que el motor termine su propio análisis...
calvar-status-failed-engine = El motor no pudo evaluar el ejercicio.
calvar-status-failed-timed-out = El motor tardó demasiado y se descartó.
calvar-status-failed-time-up = Se acabó el tiempo y no se dio ninguna línea.

calvar-engine-thinking = Motor { $name }: pensando...
calvar-engine-ready = Motor { $name }: listo
calvar-lines-given = Líneas: { $count } de { $required }
calvar-time-limit = límite { $count } s
calvar-line-in-progress = Línea en curso: { $line }
calvar-no-line-in-progress = Escriba las jugadas de la siguiente línea
calvar-entry-placeholder = Jugadas, por ejemplo: Nf3 d5 d4
calvar-entry-tip = Escriba una o más jugadas en SAN o UCI y pulse Intro, con las letras de pieza en inglés (N, B, R, Q, K). El tablero no se mueve.
calvar-rejected = Aquí no es una jugada legal: { $text }
calvar-end-line = Termine la línea con su evaluación:
calvar-eval-tip = Terminar la línea: { $symbol } ({ $meaning })
calvar-eval-black-winning = Las negras ganan
calvar-eval-black-better = Las negras están claramente mejor
calvar-eval-black-slightly = Las negras están ligeramente mejor
calvar-eval-equal = igualdad
calvar-eval-white-slightly = Las blancas están ligeramente mejor
calvar-eval-white-better = Las blancas están claramente mejor
calvar-eval-white-winning = Las blancas ganan

calvar-undo = Deshacer
calvar-undo-tip = Deshacer la última jugada de la línea en curso
calvar-done = Listo
calvar-done-tip = Pedir al motor que evalúe sus líneas
calvar-close = Cerrar
calvar-close-tip = Terminar el ejercicio y recuperar su partida
calvar-remove-line = Quitar
calvar-remove-line-tip = Quitar esta línea del ejercicio
calvar-add-to-game = Añadir a la partida
calvar-add-to-game-tip = Añadir a la partida, como variantes, sus líneas y las jugadas que no vio
calvar-new = Nuevo ejercicio
calvar-new-tip = Cerrar este resultado y preparar otro ejercicio

calvar-result-score = Puntuación: { $score } sobre 100
calvar-result-found = Buenas jugadas encontradas: { $found } de { $total }
calvar-result-all-found = Tuvo en cuenta todas las buenas jugadas.
calvar-result-crucial = Jugada crucial no vista: { $move } ({ $eval })
calvar-result-missed = Otras buenas jugadas que no tuvo en cuenta: { $moves }
calvar-result-parts = Candidatos { $candidates }%, evaluaciones { $accuracy }%, líneas { $quality }%{ $penalty ->
    [0] {""}
   *[other] , menos { $penalty } por la jugada crucial
}
calvar-result-line = { $line }: usted dijo { $yours }, el motor dice { $engine } ({ $eval }); { $plies } medias jugadas siguen al motor; { $verdict }
calvar-result-line-unknown = { $line }: usted dijo { $yours }; el motor no pudo evaluar esta línea
calvar-verdict-sound = la línea se sostiene
calvar-verdict-unsound = la línea pierde terreno
calvar-verdict-weak = y su primera jugada no está entre las buenas jugadas

calvar-stats = Ejercicios: { $done }, puntuación media { $mean }, mejor { $best }; buenas jugadas encontradas { $found } de { $good }
calvar-recent = Últimas puntuaciones: { $scores }
calvar-no-history = Todavía no se ha hecho ningún ejercicio

calvar-position = Posición
calvar-position-current = Posición actual de la partida
calvar-position-fen = FEN
calvar-fen-placeholder = Pegue aquí un FEN
calvar-engine = Motor
calvar-engine-auto = Automático
calvar-engine-none = No hay ningún motor UCI en la lista: añada uno en Herramientas > Motores
calvar-lines-label = Líneas pedidas
calvar-multipv-label = Líneas del motor al principio (MultiPV)
calvar-root-time-label = Tiempo de reflexión del motor al principio (segundos)
calvar-line-time-label = Tiempo para cada búsqueda de una línea (segundos)
calvar-time-limit-label = Límite de tiempo
calvar-off = sin límite
calvar-minutes = { $count } min
calvar-follow-board = Mostrar en el tablero las piezas de la línea
calvar-follow-board-tip = Desactivado: el tablero se queda quieto y usted calcula de cabeza
calvar-reset = Borrar el historial
calvar-reset-confirm = Haga clic otra vez para confirmar
calvar-reset-tip = Borra los contadores y la lista de ejercicios
calvar-cancel = Cancelar
calvar-start = Empezar

calvar-notice-busy = Termine antes la partida, el torneo, el modo de análisis o el entrenamiento que está en curso
calvar-notice-no-engine = No se puede usar ningún motor UCI de la lista
calvar-notice-bad-fen = El FEN no es válido
calvar-notice-no-moves = La posición no tiene ninguna jugada legal
calvar-notice-illegal-move = Se rechazó una jugada: no es legal en la línea que está calculando
calvar-notice-use-keyboard = Esa jugada no es legal en la línea que está calculando: escríbala
calvar-notice-line-open = Termine antes con su evaluación la línea en curso
calvar-notice-need-more-lines = Dé antes las líneas que se le pidieron
calvar-notice-empty-line = No hay ninguna jugada en la línea en curso
calvar-notice-too-many-lines = El ejercicio ya tiene todas las líneas que puede tener
calvar-notice-line-too-long = La línea ya tiene todas las jugadas que puede tener
calvar-notice-locked = El tablero está bloqueado mientras el ejercicio está en curso
calvar-notice-timed-out = La petición tardó demasiado y se descartó
calvar-notice-engine-failed = El motor no respondió
calvar-notice-time-up = Se acabó el tiempo y no había ninguna línea que evaluar
calvar-notice-store-not-saved = No se pudo guardar el historial
calvar-notice-store-unreadable = El historial guardado era ilegible y se apartó
calvar-notice-store-newer = El historial guardado es de una versión más nueva del programa y no se modificará
calvar-notice-cannot-add = No se puede añadir nada: las líneas ya están en la partida, o la posición está en su última jugada
calvar-notice-game-unreadable = No se pudo leer la partida
calvar-notice-no-problem = El entrenamiento de táctica no tiene ningún problema en el tablero
calvar-notice-no-review = Ese ejercicio no tiene líneas guardadas que repasar

calvar-origin-game = Posición de la partida { $number }
calvar-origin-tactic = Posición del problema de táctica
calvar-origin-review = Repaso del ejercicio del { $date } (solo lectura)
calvar-reading-game = Leyendo la partida...
calvar-history-title = Ejercicios anteriores
calvar-history-row = { $date }: { $score } puntos, { $found } de { $good } buenas jugadas, { $lines } líneas
calvar-history-review = Repasar
calvar-history-review-tip = Mostrar las líneas, las evaluaciones y el análisis guardados de este ejercicio, sin iniciar ningún motor
calvar-history-old = (sin líneas guardadas)
calvar-from-tactics = Calcular variantes
calvar-from-tactics-tip = Terminar el entrenamiento y calcular variantes desde la posición de este problema
