# The game against an engine (spec M8-1b). The Scid's texts are in
# `english.tcl` (ComputerGame, UCIGame) and `sergame.tcl`.

action-play-engine = Jugar contra el motor

play-title = Jugar contra el motor
play-submit = Jugar
play-engine = Motor
play-no-engine = No hay ningún motor UCI registrado. Añada uno en el diálogo Motores para jugar.
play-open-engines = Abrir Motores...
play-configure-engine = Configurar el motor...
play-configure-engine-tip = Abre el diálogo Motores para añadir o configurar motores
play-color = Usted juega con
play-color-white = Blancas
play-color-black = Negras
play-color-random = Al azar
play-section-time = Control de tiempo
play-section-start = Posición inicial
play-section-book = Libro de aperturas
play-section-strength = Fuerza del motor
play-section-record = Registro
play-store-clock = Guardar el reloj en los comentarios de las jugadas
play-mode = Modo
play-mode-timebonus = Reloj con incremento
play-mode-movetime = Tiempo por jugada
play-mode-depth = Profundidad fija
play-mode-nodes = Nodos fijos
play-white-minutes = Tiempo de las blancas
play-white-bonus = Incremento de las blancas
play-black-minutes = Tiempo de las negras
play-black-bonus = Incremento de las negras
play-depth = Profundidad
play-nodes = Nodos
play-movetime = Tiempo por jugada
play-unit-minutes = minutos
play-unit-bonus = segundos por jugada
play-unit-plies = plies
play-unit-nodes = nodos
play-unit-seconds = segundos
play-range = (de { $min } a { $max })
play-start = Empezar desde
play-start-new = Partida nueva
play-start-current = Posición actual
play-start-opening = Apertura concreta
play-openings-pick = Apertura
play-openings-empty = Todavía no hay ninguna línea válida. Escriba una por fila más abajo.
play-openings-help = Una línea por fila, con la forma "Nombre: jugadas", por ejemplo "Siciliana: 1.e4 c5 2.Nf3 d6". El motor juega las jugadas de la línea.
play-book-use = Jugar desde un libro
play-book-file = Archivo del libro
play-book-choose = Elegir archivo...
play-book-none = No se ha elegido ningún archivo
play-book-selection = Jugada del libro
play-book-weighted = Al azar con pesos
play-book-best = Mejor jugada
play-book-dialog-title = Elija un libro de aperturas
play-book-filter = Libros Polyglot
play-strength-elo = Limitar la fuerza (UCI_Elo)
play-strength-skill = Skill Level
play-strength-none = Este motor no declara opciones de fuerza.
play-strength-unknown = El motor declara estas opciones al arrancar; solo se usan si las admite.

play-status-your-turn = Le toca a usted
play-status-engine-thinking = El motor está pensando...
play-status-question = Esperando su respuesta
play-status-engine-lost = El motor ha dejado de responder
play-status-paused = Partida en pausa
play-status-over = Partida terminada
play-status-closed = Partida cerrada
play-versus = Contra { $name }
play-resign = Abandonar
play-resign-tip = Renuncia a la partida; se guarda como derrota
play-restart = Reiniciar
play-restart-tip = Empezar de nuevo con los mismos ajustes
play-quit = Salir
play-quit-tip = Dejar la partida sin resultado y sin guardarla
play-resume = Reanudar
play-resume-tip = Continuar la partida en pausa
play-take-back = Deshacer la jugada
play-take-back-tip = Deshace su última jugada y la respuesta del motor
play-offer-draw = Ofrecer tablas
play-offer-draw-tip = Propone tablas al motor
play-yes = Sí
play-no = No

play-ask-book-title = ¿Salir del libro?
play-ask-book = Su jugada no está en el libro, que todavía tiene jugadas para esta posición. ¿Continuar con ella?
play-ask-line-title = ¿Salir de la línea?
play-ask-line = Su jugada se sale de la línea de apertura. ¿Continuar con ella?

play-end-title = Partida terminada
play-end-won = Ha ganado.
play-end-lost = Ha perdido.
play-end-draw = Han hecho tablas.
play-end-no-result = La partida ha terminado sin resultado.
play-end-result = Resultado:
play-end-save = Guardar la partida
play-end-close = Cerrar
play-end-read-only = La base de datos actual es de solo lectura: la partida se guarda en un archivo PGN.

play-lost-title = Motor perdido
play-lost-message = El motor ya no responde. Continúe con otro motor o termine la partida.
play-lost-switch = Continuar con { $name }
play-lost-end = Terminar la partida

play-notice-already-running = Ya hay una partida contra el motor en marcha.
play-notice-no-engine = El motor no está disponible.
play-notice-not-uci = Solo pueden jugar los motores UCI.
play-notice-chess960-unsupported = El motor no admite Chess960 (no tiene la opción UCI_Chess960).
play-notice-busy = Termine antes la anotación, el entrenamiento o los diálogos abiertos.
play-notice-locked = La partida no se puede editar mientras juega el motor.
play-notice-unsaved-game = Guarde o descarte antes la partida del editor.
play-notice-book-unreadable = No se ha podido leer el libro; se juega sin él.
play-notice-bad-opening = La apertura concreta tiene una jugada ilegal.
play-notice-illegal-move = Esa jugada es ilegal.
play-notice-not-your-turn = No le toca a usted.
play-notice-move-taken-back = Se ha deshecho la jugada.
play-notice-nothing-to-take-back = Ahora no hay ninguna jugada que deshacer.
play-notice-draw-not-allowed = Ahora no se pueden ofrecer tablas.
play-notice-draw-declined = El motor ha rechazado las tablas.
play-notice-engine-lost = El motor ha dejado de responder; la partida está en pausa.
play-notice-unsaved = La partida está en el editor con su resultado; guárdela para conservarla.
play-notice-end-checkmate = Jaque mate.
play-notice-end-stalemate = Rey ahogado: tablas.
play-notice-end-material = Tablas: ningún bando puede dar mate.
play-notice-end-fifty = Tablas por la regla de las cincuenta jugadas.
play-notice-end-repetition = Tablas por triple repetición.
play-notice-end-timeout = Pérdida por tiempo.
play-notice-end-timeout-draw = Tablas: se ha agotado el tiempo, pero el rival no puede dar mate.
play-notice-end-resignation = Abandono.
play-notice-end-draw-agreed = Tablas por acuerdo.
play-notice-end-engine-failure = El motor ha jugado una jugada ilegal o ninguna; la partida se ha detenido sin resultado.

play-confirm-resign-title = ¿Abandonar?
play-confirm-resign = Renuncia a la partida y se guarda como derrota.
play-confirm-restart-title = ¿Reiniciar?
play-confirm-restart = Se abandona la partida en curso y empieza una nueva con los mismos ajustes.
play-confirm-quit-title = ¿Salir de la partida?
play-confirm-quit = La partida se deja sin resultado y no se guarda.
play-status-starting = Arrancando el motor...
play-start-dropped = La partida no ha empezado. Pulse Jugar otra vez cuando esté listo.
play-restart-dropped = La partida no se ha reiniciado. Pulse Reiniciar otra vez cuando esté listo.

# Ponder and coach (spec M8-1d).
play-section-help = Ayuda y reflexión
play-ponder = Dejar que el motor piense en mi tiempo (ponder)
play-ponder-unsupported = El motor debe declarar la opción Ponder; si no, esto se ignora.
play-coach = El entrenador vigila mis jugadas (un segundo motor)
play-coach-engine = Motor entrenador
play-coach-no-engine = Añada un segundo motor UCI en el diálogo Motores (distinto del rival) para usar un entrenador.
play-coach-depth = Profundidad del entrenador
play-coach-seconds = Tiempo por jugada del entrenador
play-coach-hint = Mostrar la jugada mejor cuando la mía haya sido floja
play-coach-numbers = Mostrar la pérdida en peones
play-pondering = Pensando en su tiempo
play-coach-line = Entrenador: { $remark }
play-coach-busy = valorando su jugada...
play-coach-wait = vigilando
play-coach-lost = no disponible (el motor se ha detenido)
play-coach-best = mejor jugada
play-coach-good = buena jugada
play-coach-inaccuracy = imprecisión
play-coach-mistake = error
play-coach-blunder = error grave
play-coach-loss = { $word } (-{ $loss })
play-coach-better = { $text }, mejor era { $san }
play-notice-ponder-unsupported = El motor no tiene la opción Ponder; se juega sin pensar en su tiempo.
play-notice-coach-unavailable = El entrenador necesita un motor UCI distinto del rival; se juega sin él.
play-notice-coach-lost = El motor entrenador se ha detenido; la partida continúa sin él.
play-notice-coach-no-take-back = Deshacer jugadas está desactivado mientras vigila el entrenador.

# The tactical game (spec M8-7).
menu-play-tactical = Partida táctica...
action-tactical-game = Partida táctica
play-tactical-title = Partida táctica
play-tactical-section-strength = Fuerza (Elo)
play-tactical-section-start = Posición inicial
play-tactical-elo = Elo del motor
play-tactical-adjust = Cambiar el Elo después de cada partida
play-tactical-adjust-step = Paso
play-tactical-plan-unknown = La fuerza se fija al empezar la partida, según las opciones que declare el motor.
play-tactical-plan-elo = El motor se limita con UCI_Elo { $elo }.
play-tactical-plan-elo-clamped = El motor solo acepta UCI_Elo de { $min } a { $max }: se usará { $elo }.
play-tactical-plan-skill = Sin UCI_Elo: se usará Skill Level { $level } (aproximado).
play-tactical-plan-depth = Sin opción de fuerza: toda búsqueda se corta en la profundidad { $depth } (aproximado).
play-tactical-stats-none = Todavía no hay partidas.
play-tactical-stats =
    { $count ->
        [one] { $count } partida
       *[other] { $count } partidas
    }. Ganadas: { $wins }, tablas: { $draws }, perdidas: { $losses } ({ $percent }%). Mejor racha: { $streak }. Elo más alto batido: { $elo }.
play-tactical-reset = Poner el marcador a cero
play-tactical-reset-confirm = ¿Confirma?
play-tactical-start-new = Partida nueva
play-tactical-start-current = Posición actual
play-tactical-start-opening = Apertura concreta
play-tactical-start-problem = Problema del entrenamiento táctico
play-tactical-start-problem-none = Abra antes un problema táctico para usar su posición.
play-tactical-start-fen = FEN
play-tactical-start-fen-hint = Pegue un FEN
play-tactical-fen-bad = Este FEN no es válido.
play-tactical-fen-ended = En esta posición no hay nada que jugar.
play-tactical-start-file = Posición al azar de un archivo
play-tactical-start-base = Posición al azar de la base de datos actual
play-tactical-file-choose = Elegir...
play-tactical-file-none = No se ha elegido ningún archivo.
play-tactical-line =
    Táctica: { $plan } · marcador { $wins }-{ $draws }-{ $losses }
play-tactical-line-elo = motor con Elo { $elo }
play-tactical-line-skill = Skill Level { $level } (unos { $elo } de Elo)
play-tactical-line-depth = profundidad hasta { $depth } (unos { $elo } de Elo)
play-tactical-next-elo = Elo de la próxima partida: de { $from } a { $to }.
play-notice-tactical-elo-clamped = El Elo está fuera de lo que acepta el motor; se usará el valor más próximo.
play-notice-tactical-depth-limited = El motor no tiene opción de fuerza: su búsqueda se corta en una profundidad, así que la fuerza es solo aproximada.
play-notice-tactical-pick-failed = No se ha podido sacar una posición de esa fuente.
play-notice-tactical-pick-empty = Esa fuente no tiene partidas.
play-notice-tactical-bad-position = En esa posición no hay nada que jugar.
play-status-picking = Sacando una posición...

# Resign and Rematch for every mode of play (spec M8-12)
action-resign-game = Abandonar la partida
action-rematch = Revancha
menu-game-resign = Abandonar
menu-game-rematch = Revancha
game-cmd-resign = Abandonar
game-cmd-resign-tip = Renunciar a la partida en curso
game-cmd-rematch = Revancha
game-cmd-rematch-tip = Jugar otra vez con los colores cambiados
play-rematch-dropped = La revancha no ha empezado. Pulse Revancha otra vez cuando esté listo.

# Premove against the engine (D4452)
play-premove = Premovimiento
play-premove-tip = Mientras el motor piensa, arrastre una de sus piezas: la jugada se hace cuando el motor responde, si sigue siendo legal. Esc o el clic derecho la cancelan.
play-premove-set = Premovimiento fijado (Esc lo cancela)
