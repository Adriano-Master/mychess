# Playing on Lichess (spec M8-3, phase c). No equivalent in the Scid.

menu-online = En línea
menu-online-connect = Conectar con Lichess...
menu-online-seek = Buscar una partida...
menu-online-challenge = Retar a un usuario...
menu-online-incoming = Retos recibidos ({ $number })...
menu-online-disconnect = Cerrar sesión
menu-online-fics = FICS...
menu-online-remove-lock = Quitar el bloqueo de ayudas...

action-online-connect = Conectar con Lichess
action-online-seek = Buscar una partida en Lichess

# Connect window
online-connect-title = Conectar con Lichess
online-connect-steps = 1. Copie el enlace de abajo y ábralo en su navegador para crear un token personal con los permisos "Jugar partidas con la API de tablero", "Leer los retos recibidos" y "Crear, aceptar y rechazar retos".
    2. Pegue aquí el token. Nunca se muestra, ni se registra, ni se guarda en las preferencias.
online-connect-copy-link = Copiar el enlace para crear el token
online-connect-token-placeholder = Token de acceso personal
online-connect-store = Dónde guardar el token:
online-store-keyring = En el llavero del sistema (recomendado)
online-store-file = En un archivo que solo usted puede leer (acepto guardarlo en el disco)
online-store-session = No guardarlo (solo esta sesión)
online-connect-fairplay = Mientras juega, los motores, el árbol de aperturas, las tablebases y las búsquedas por posición quedan desactivados, como exigen las reglas de juego limpio de Lichess.
online-connect-connecting = Conectando...
online-connect-saved = Usar el token guardado ({ $login })
online-connect-button = Conectar

# Windows
online-minutes = Minutos
online-increment = Incremento (s)
online-rated = Partida valorada
online-assist-warning = Cuando empiece una partida, los motores y las consultas quedarán desactivados hasta que termine.
online-close = Cerrar
online-no = No
online-yes = Sí

online-seek-title = Buscar una partida
online-seek-waiting = Buscando un oponente...
online-seek-cancel = Dejar de buscar
online-seek-invalid = Lichess no acepta este ritmo de juego para una búsqueda (rápidas o más lentas).
online-seek-button = Buscar

online-challenge-title = Retar a un usuario
online-challenge-user = Nombre de usuario de Lichess
online-challenge-waiting = Esperando la respuesta de { $user }...
online-challenge-cancel = Retirar el reto
online-challenge-invalid = Escriba un nombre de usuario válido y un ritmo de juego de blitz o más lento.
online-challenge-button = Retar
online-color-random = Aleatorio
online-color-white = Blancas
online-color-black = Negras
online-variant = Variante
online-variant-standard = Estándar
online-variant-chess960 = Chess960
online-challenge-start = Posición (0-959)
online-challenge-start-hint = aleatoria
online-challenge-start-invalid = Escriba una posición del 0 al 959 (vacío: Lichess sortea una). Una posición fija exige una partida amistosa.

online-incoming-title = Retos recibidos
online-incoming-empty = No hay retos.
online-incoming-rated = { $who }: { $time }, valorada
online-incoming-casual = { $who }: { $time }, amistosa
online-incoming-unplayable = MyChess no puede jugar este (variante o ritmo de juego).
online-incoming-chess960 = Variante Chess960.
online-incoming-accept = Aceptar
online-incoming-decline = Rechazar

online-confirm-resign-title = ¿Abandonar?
online-confirm-resign = ¿Quiere abandonar esta partida?
online-confirm-unlock-title = ¿Quitar el bloqueo de ayudas?
online-confirm-unlock = Entiendo que la partida puede seguir en el servidor y que no debo usar ayudas en ella.
online-confirm-quit-title = Hay una partida en curso
online-confirm-quit = Cerrar el programa no termina la partida: el reloj sigue corriendo en el servidor. ¿Cerrar de todos modos?

# Panel under the board
online-status-your-turn = Su turno
online-status-opponent-turn = Turno del oponente
online-status-reconnecting = Reconectando...
online-status-over = Partida terminada
online-versus = contra { $name }
online-info-rated = Valorada { $time }
online-info-casual = Amistosa { $time }
online-abort = Abortar
online-abort-tip = Abortar la partida antes de que empiece de verdad
online-resign = Abandonar
online-resign-tip = Entregar la partida
online-offer-draw = Ofrecer tablas
online-offer-draw-tip = Ofrecer tablas al oponente
online-draw-accept = Aceptar tablas
online-draw-accept-tip = Aceptar las tablas que ofreció el oponente
online-draw-decline = Rechazar
online-draw-decline-tip = Rechazar las tablas que ofreció el oponente
online-takeback-accept = Aceptar retroceder
online-takeback-accept-tip = Dejar que el oponente retroceda su última jugada
online-takeback-decline = Rechazar retroceder
online-takeback-decline-tip = Negarse a retroceder la jugada
online-claim = Reclamar la victoria
online-claim-tip = Ganar la partida: el oponente se fue
online-gone-waiting = El oponente se fue. Podrá reclamar la victoria dentro de { $secs } s.
online-gone-claimable = El oponente se fue. Ya puede reclamar la victoria.
online-restore = Restaurar la partida anterior
online-restore-tip = Devolver al editor la partida que había antes
online-close-tip = Salir de esta partida
online-premove-set = Jugada anticipada puesta (Esc la cancela)
online-link-up = Conectado
online-link-reconnecting = Reconectando
online-link-down = Sin conexión
online-ping = { $ms } ms
online-assist-off = Partida en línea: ayudas desactivadas (motores, árbol de aperturas, tablebases y búsquedas)
online-remove-lock = Quitar el bloqueo...

# End of a game
online-end-line = { $outcome } { $reason }
online-end-no-result = La partida terminó sin resultado.
online-end-mate = Por jaque mate.
online-end-resign = Por abandono.
online-end-stalemate = Por rey ahogado.
online-end-timeout = Por tiempo.
online-end-draw = Por acuerdo o por las reglas.
online-end-insufficient = Por material insuficiente.
online-end-cheat = Infracción de las reglas.
online-end-variant = Por las reglas de la variante.
online-end-aborted = La partida se abortó.
online-end-unknown = El servidor no dijo por qué.

# Reasons for declining a challenge
online-decline-generic = El usuario no quiere jugar ahora.
online-decline-later = El usuario pide jugar más tarde.
online-decline-too-fast = El ritmo de juego es demasiado rápido para el usuario.
online-decline-too-slow = El ritmo de juego es demasiado lento para el usuario.
online-decline-time-control = El usuario no acepta este ritmo de juego.
online-decline-rated = El usuario solo juega partidas valoradas.
online-decline-casual = El usuario solo juega partidas amistosas.
online-decline-standard = El usuario solo juega al ajedrez estándar.
online-decline-variant = El usuario no juega esta variante.
online-decline-no-bot = El usuario no juega contra bots.
online-decline-only-bot = El usuario solo juega contra bots.

# Remarks of the status bar
online-notice-rejected-wrong-state = Eso no es posible en el estado actual de la conexión.
online-notice-rejected-not-connected = Conecte antes con Lichess.
online-notice-rejected-busy = Termine antes la partida contra el motor, el torneo o la anotación.
online-notice-rejected-game-in-progress = Hay una partida en curso.
online-notice-rejected-events-not-ready = La conexión aún no está lista; inténtelo de nuevo en un momento.
online-notice-rejected-time-control = Lichess no acepta este ritmo de juego.
online-notice-rejected-not-your-turn = No es su turno.
online-notice-rejected-no-game = No hay ninguna partida en curso.
online-notice-rejected-illegal-move = Esa jugada no se puede hacer.
online-notice-rejected-challenge = Ese reto no se puede jugar.
online-notice-rejected-not-available = Eso no está disponible ahora.
online-notice-rejected-bad-user = Ese no es un nombre de usuario de Lichess válido.
online-notice-rejected-move-pending = Espere a que el servidor confirme su última jugada.
online-notice-assistance-disabled = Desactivado durante una partida en línea.
online-notice-assistance-will-be-disabled = Cuando empiece una partida, los motores y las consultas quedarán desactivados.
online-notice-connected = Conectado a Lichess.
online-notice-signed-out = Sesión cerrada. Para revocar el token, vaya a lichess.org/account/oauth/token.
online-notice-disconnected = La conexión con Lichess no se restablece.
online-notice-another-game = Hay otra partida en curso en otro sitio; continúela en el navegador.
online-notice-resumed = Se reanudó una partida en curso.
online-notice-unsupported-variant = MyChess solo juega al ajedrez estándar en línea; continúe esta partida en el navegador.
online-notice-move-rejected = El servidor rechazó su jugada: { $reason }
online-notice-move-uncertain = Puede que el servidor no haya recibido su última jugada; el tablero sigue al servidor.
online-notice-resynchronised = La partida se sincronizó de nuevo con el servidor.
online-notice-desynced = La partida de la pantalla ya no puede seguir al servidor; continúe en el navegador.
online-notice-game-lost = No se pudo seguir la partida y se cerró aquí; puede que siga en Lichess. Continúe en el navegador.
online-notice-search-timed-out = No empezó ninguna partida; la búsqueda terminó.
online-notice-challenge-declined = Reto rechazado.
online-notice-challenge-declined-reason = Reto rechazado: { $reason }
online-notice-imported = La partida se guardó en la Clipbase.
online-notice-already-imported = Esa partida ya está guardada.
online-notice-not-imported = La partida terminó sin jugadas y no se guardó.
online-notice-import-failed = No se pudo guardar la partida.
online-notice-lock-released = Se quitó el bloqueo de ayudas.
online-notice-marker-cleared = La partida que estaba en curso terminó; el bloqueo ya no está.
online-notice-previous-restored = La partida anterior volvió al editor.
online-notice-game-over = La partida ha terminado.

# Failures
online-error-unauthorized = Lichess rechazó el token. Puede que haya caducado o que se haya revocado.
online-error-scope-missing = Al token le falta un permiso. Créelo de nuevo con los permisos del enlace.
online-error-rate-limited = Demasiadas peticiones. Espere { $secs } s.
online-error-network = No hay conexión con Lichess.
online-error-timeout = Lichess no respondió a tiempo.
online-error-not-found = No se encontró en Lichess.
online-error-rejected = Lichess lo rechazó: { $reason }
online-error-protocol = Lichess envió algo que no se puede entender.
online-error-bot-account = Esta es una cuenta de bot. MyChess solo juega con cuentas humanas.
online-error-insecure-url = La dirección del servidor no es segura para un token. Solo se acepta https.
online-error-no-token = No hay ningún token guardado. Pegue uno.
online-error-bad-token = Eso no parece un token de Lichess.
online-error-token-store = No se pudo guardar el token. Elija otro lugar y conecte de nuevo.
online-error-time-control = Lichess no acepta este ritmo de juego.
online-error-server = Lichess tiene un problema. Inténtelo más tarde.
online-error-other = Algo salió mal con Lichess.

menu-online-watch = Ver una partida...
menu-online-stop-watch = Dejar de ver

online-oauth-button = Iniciar sesión con el navegador
online-oauth-hint = Abre lichess.org para que autorice allí a MyChess; no hay que copiar ningún token.
online-oauth-waiting = Esperando a que autorice a MyChess en el navegador...
online-oauth-not-opened = El programa no pudo abrir el navegador. Copie el enlace y ábralo usted.
online-oauth-copy = Copiar el enlace de autorización
online-oauth-cancel = Cancelar el inicio de sesión
online-error-login-failed = No se completó el inicio de sesión en el navegador.

online-watch-title = Ver una partida
online-watch-help = Pegue un enlace a una partida de Lichess o su identificador de 8 caracteres.
online-watch-placeholder = https://lichess.org/abcd1234
online-watch-delay = Las partidas en curso llegan con un retraso de 3 jugadas.
online-watch-button = Ver
online-watch-names = { $white } contra { $black }
online-watch-live = Viendo la partida. Las partidas en curso llegan con un retraso de 3 jugadas.
online-watch-over = La partida ha terminado.
online-watch-incomplete = Viendo la partida. Las jugadas anteriores a esta posición no están disponibles.
online-watch-stop = Dejar de ver
online-watch-stop-tip = Cerrar la partida y recuperar la que tenía

online-promotion-title = Promocionar el peón a
online-promotion-queen = Dama
online-promotion-rook = Torre
online-promotion-bishop = Alfil
online-promotion-knight = Caballo

online-takeback-propose = Pedir retroceder
online-takeback-propose-tip = Pedir al oponente que retroceda su última jugada
online-claim-draw = Reclamar tablas
online-claim-draw-tip = Pedir tablas: el oponente se fue
online-rematch = Revancha
online-rematch-tip = Retar de nuevo al mismo oponente con los colores cambiados

online-notice-rejected-bad-game-ref = Ese no es un enlace ni un identificador de partida de Lichess.
online-notice-rejected-own-game = No puede ver la partida que está jugando.
online-notice-rejected-bad-variant = La posición Chess960 debe ser un número del 0 al 959, en un reto amistoso (una búsqueda no puede fijarla).
online-notice-watching = Abriendo la partida para verla...
online-notice-watch-ended = La partida que veía ha terminado.
online-notice-watch-incomplete = Las jugadas anteriores a esta posición no están disponibles.
online-notice-watch-steps-dropped = Las jugadas llegaron más rápido de lo que se podía cargar el historial y se saltaron algunas.
online-notice-browser-not-opened = No se pudo abrir el navegador: copie el enlace de la ventana de inicio de sesión.
online-notice-rematch-sent = Revancha propuesta. Esperando la respuesta.

# Arena tournaments (spec m8-13)
action-online-arena = Abrir un torneo Arena de Lichess
action-online-arena-create = Crear un torneo Arena de Lichess
action-online-berserk = Berserk en la partida del torneo
online-notice-rejected-arena-engaged = Pause el torneo o salga de él antes.
online-notice-rejected-bad-arena-ref = Ese no es un enlace ni un identificador de torneo.
online-notice-not-board-compatible = Esta partida no se puede jugar desde MyChess; siga en su navegador.
online-error-arena-forbidden = Lichess no permite que esta cuenta se una a torneos.
online-error-not-the-creator = Solo el jugador que creó el torneo puede cambiarlo.
online-error-form-rejected = Lichess rechazó el formulario.
