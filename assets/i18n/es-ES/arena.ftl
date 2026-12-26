# Lichess Arena tournaments (spec m8-13). No equivalent in the Scid: the
# tournament of the Scid is between engines (see tournament.ftl).
# Phase b holds the texts of the state machine; the window of phase c adds
# its own.

menu-online-arena = Torneo Arena...
menu-online-arena-create = Crear un torneo Arena...
menu-online-arena-leave = Pausar el torneo o salir de él

# What the user is doing
arena-state-none = Sin torneo
arena-state-loading = Cargando...
arena-state-viewing = No inscrito
arena-state-joining = Inscribiéndose...
arena-state-registered = Inscrito
arena-state-waiting = Esperando un emparejamiento...
arena-state-playing = Jugando una partida del torneo
arena-state-paused = En pausa
arena-state-ended = Torneo terminado

# Refusals
arena-refused-bad-ref = Ese no es un enlace ni un identificador de torneo.
arena-refused-swiss = Los torneos suizos todavía no son compatibles.
arena-refused-game-link = Eso es una partida; use "Ver una partida".
arena-refused-no-arena = No hay ningún torneo abierto.
arena-refused-time-control = MyChess no juega este ritmo de juego; solo puede seguir este torneo.
arena-refused-variant = MyChess no juega esta variante; solo puede seguir este torneo.
arena-refused-team-battle = Las batallas por equipos no son compatibles.
arena-refused-finished = Este torneo ha terminado.
arena-refused-scope-missing = Este token no puede inscribirse en torneos. Use "Autorizar torneos..." para permitirlo.
arena-refused-game-in-progress = Termine antes la partida.
arena-refused-events-not-ready = Todavía no hay conexión con Lichess; la próxima partida no llegaría.
arena-refused-too-many-joins = Demasiados intentos seguidos; espere un momento.
arena-refused-form = Revise los campos marcados en el formulario.
arena-refused-wrong-state = Eso no se puede hacer ahora.

# Notices
arena-notice-joined = Está inscrito en el torneo.
arena-notice-paused = Está en pausa; sus puntos se conservan.
arena-notice-left = Ha salido del torneo.
arena-notice-pause-not-over = Su pausa todavía no ha terminado.
arena-notice-wrong-entry-code = Contraseña o código de acceso incorrecto.
arena-notice-restrictions = No cumple las condiciones de acceso de este torneo.
arena-notice-not-allowed = Lichess no permite que esta cuenta se inscriba en arenas.
arena-notice-too-many-joins = Se está inscribiendo en demasiados torneos a la vez.
arena-notice-withdrawn-no-move = Le sacaron del torneo por no jugar. Pulse Reanudar.
arena-notice-paused-unplayable = El organizador cambió el reloj a uno que MyChess no juega: ha quedado en pausa.
arena-notice-pairing-stuck = No se puede registrar para un emparejamiento; compruebe la conexión.
arena-notice-created = Torneo creado.
arena-notice-create-uncertain = No llegó la respuesta. Compruebe en lichess.org si el torneo existe antes de intentarlo de nuevo.
arena-notice-saved = Torneo guardado.
arena-notice-terminated = Torneo finalizado.
arena-notice-not-the-creator = Solo el jugador que creó el torneo puede hacer eso.
arena-notice-forbidden = Lichess no permite que esta cuenta se inscriba en torneos.
arena-notice-not-found = Torneo no encontrado.

# Window of the tournament (phase c)
pane-arena = Torneo de Lichess
arena-empty = No hay ningún torneo. Abra uno desde el menú En línea.
arena-tab-info = Torneo
arena-tab-standing = Clasificación
arena-tab-games = Partidas

arena-open-title = Abrir un torneo
arena-open-field = Enlace o identificador del torneo
arena-open-button = Ver el torneo

arena-state-created = Empieza en { $time }
arena-state-started = En curso, quedan { $time }
arena-state-finished = Terminado

arena-pace-not-playable = MyChess no puede jugar este ritmo (menos de 8 minutos de duración estimada). Puede seguirlo, pero no inscribirse. Ritmos jugables: 8+0, 10+0, 6+3, 5+5, 15+10...
arena-variant-unsupported = Esta variante no es compatible: solo seguimiento.
arena-team-battle-unsupported = Las batallas por equipos no son compatibles: solo seguimiento.

arena-join = Inscribirse
arena-pause = Pausar
arena-resume = Reanudar
arena-leave = Salir del torneo
arena-forget = Dejar de seguirlo
arena-refresh = Actualizar
arena-updated-ago = Actualizado hace { $secs } s
arena-stale = Sin actualizar desde hace { $secs } s.
arena-copy-link = Copiar el enlace
arena-terminate = Finalizar el torneo
arena-terminate-confirm = Esto termina el torneo para todos los jugadores.
arena-quit-confirm = Hay una partida del torneo en curso. Cerrar MyChess no la termina: su reloj sigue corriendo en Lichess.
arena-quit-warning = En un torneo, perder por tiempo cuenta como una derrota.
arena-confirm-title = Confirmar
arena-confirm-yes = Sí
arena-confirm-no = No

arena-password-title = Contraseña o código de acceso
arena-password-hint = Si el organizador le dio una contraseña o un código, escríbalo. Si no, déjelo en blanco.
arena-password-field = Contraseña o código

arena-waiting = Esperando un emparejamiento... { $time }
arena-waiting-others = Esperando a otros jugadores.
arena-pairings-closed = Los emparejamientos están cerrados; el torneo termina en { $time }.
arena-first-move = Haga su primera jugada en { $secs } s o saldrá del torneo.
arena-paused = Está en pausa; sus puntos se conservan.
arena-registered = Está dentro. Los emparejamientos empiezan con el torneo.
arena-playing = Está jugando una partida del torneo.
arena-berserk = Berserk
arena-berserk-tip = Reduzca su tiempo a la mitad para ganar un punto extra si vence
arena-your-rank = Su puesto: n.º { $rank } de { $total }, { $score } puntos

arena-info-by = De { $name }
arena-info-clock = { $clock }, { $minutes } min, { $players } jugadores
arena-info-variant = Variante: { $variant }
arena-info-rated = Valorado
arena-info-casual = Amistoso
arena-info-berserk = Berserk permitido
arena-info-private = Necesita una contraseña o un código
arena-conditions = Condiciones de acceso
arena-condition-line = "{ $condition }": { $verdict }
arena-reauth = Este token no puede inscribirse en torneos ni crearlos.
arena-reauth-button = Autorizar torneos...
arena-scope-checkbox = Permitir también inscribirse en torneos Arena y crearlos
arena-scope-help = Permite que MyChess se inscriba en torneos y los cree en su nombre. No puede jugar jugadas.

arena-col-rank = #
arena-col-player = Jugador
arena-col-rating = Elo
arena-col-score = Puntos
arena-streak = racha
arena-row-paused = en pausa
arena-page-label = Página { $page } de { $total }
arena-page-prev = Anterior
arena-page-next = Siguiente
arena-page-mine = Mi página
arena-standing-limit = Aquí solo se pueden consultar los 50 primeros jugadores.
arena-games-note = Lichess solo lista las partidas de los primeros jugadores.
arena-featured = Partida destacada
arena-duel-line = { $white } ({ $white_rating }) vs { $black } ({ $black_rating })
arena-watch = Ver
arena-final-title = Resultado final
arena-final-you = Terminó en el puesto n.º { $rank } con { $score } puntos (rendimiento { $perf }).
arena-final-incomplete = Faltan algunas filas del resultado.

arena-bar-tournament = { $name }, n.º { $rank }
arena-bar-tournament-nopos = { $name }
arena-reauth-help = Copia el enlace que crea un token con el permiso de torneos. Cierre la sesión, cree el token y vuelva a conectar.

# Creating and editing a tournament (phase d)
arena-create-title = Crear un torneo Arena
arena-edit-title = Editar el torneo
arena-create-name = Nombre
arena-create-name-hint = En blanco: Lichess elige un nombre
arena-create-clock = Tiempo por jugador
arena-create-increment = Incremento
arena-create-preset = Preajustes
arena-create-minutes = Duración
arena-create-minutes-value = { $minutes } min
arena-clock-none = Sin reloj
arena-clock-secs = { $secs } s
arena-clock-mins = { $mins } min
arena-increment-value = { $secs } s
arena-create-start = Comienzo
arena-create-start-in = Dentro de unos minutos
arena-create-start-at = En una fecha y una hora (UTC)
arena-create-start-field = AAAA-MM-DD HH:MM
arena-create-preview = Empieza a las { $start } UTC; termina a las { $end } UTC. Cada jugador podrá jugar unas { $games } partidas.
arena-create-preview-approx = Las horas salen del reloj de este ordenador y son aproximadas: el servidor usa el suyo.
arena-create-playable = Podrá jugar este torneo en MyChess.
arena-create-not-playable = MyChess no juega este ritmo (menos de 8 minutos de duración estimada). Los demás podrán jugarlo; usted solo lo seguirá.
arena-create-rated = Valorado
arena-create-variant = Variante
arena-create-variant-standard = Estándar
arena-create-variant-chess960 = Chess960
arena-create-berserkable = Berserk permitido
arena-create-berserk-off = El incremento es más del doble del reloj: Lichess deja el berserk desactivado.
arena-create-streakable = Las rachas valen 4 puntos
arena-create-chat = Chat
arena-create-description = Descripción
arena-create-password = Contraseña (hace privado el torneo)
arena-create-password-note = Comparta la contraseña aparte del enlace.
arena-create-advanced = Condiciones de acceso
arena-create-min-rating = Elo mínimo
arena-create-max-rating = Elo máximo
arena-create-min-rated-games = Partidas valoradas mínimas
arena-create-account-age = Antigüedad mínima de la cuenta
arena-create-age-value = { $days } días
arena-create-games-value = { $games } partidas
arena-create-any = Cualquiera
arena-create-allow-list = Jugadores admitidos
arena-create-allow-hint = Un nombre por línea; en blanco deja entrar a todo el mundo.
arena-create-join = Inscribirse en el torneo cuando se cree
arena-create-button = Crear el torneo
arena-create-working = Creando...
arena-create-save = Guardar
arena-create-saving = Guardando...
arena-create-locked = Lichess no permite este cambio ahora.
arena-create-needs-connection = Conecte con Lichess para crear un torneo.
arena-create-needs-scope = Este token no puede crear torneos. Use antes "Autorizar torneos...".
arena-create-rate-limited = Ha llegado al límite de torneos creados hoy; inténtelo de nuevo dentro de { $hours } h.
arena-edit-button = Editar el torneo

# Problems of the form
arena-issue-name-length = El nombre debe tener de 2 a 30 caracteres.
arena-issue-name-lichess = El nombre no puede contener "lichess".
arena-issue-clock-zero = Ponga un tiempo o un incremento.
arena-issue-duration-short = Demasiado corta para este reloj: suba la duración o baje el reloj.
arena-issue-duration-long = Demasiado larga para este reloj: baje la duración o suba el reloj.
arena-issue-rated-clock = Este reloj no puede ser valorado: elija uno más lento.
arena-issue-start-past = El comienzo debe estar en el futuro.
arena-issue-start-far = El comienzo está demasiado lejos.
arena-issue-rating-range = El Elo mínimo debe ser menor que el máximo.
arena-issue-allow-name = El jugador admitido { $line } no es un nombre de usuario.
arena-issue-description-long = La descripción es demasiado larga (1000 caracteres).
arena-issue-password-long = La contraseña es demasiado larga (100 caracteres).
arena-issue-value = Ese valor no está permitido.

# "Tournament created"
arena-created-title = Torneo creado
arena-created-starts = Empieza a las { $time } UTC.
arena-created-open = Abrir en el panel
arena-created-close = Cerrar
