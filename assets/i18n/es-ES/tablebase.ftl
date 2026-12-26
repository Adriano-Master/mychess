# Tablebases (spec M8-8). The Scid has them in `tcl/tools/tablebase.tcl`
# (Nalimov and online); MyChess uses Syzygy files and the Lichess tablebase.
action-toggle-tablebase-pane = Mostrar u ocultar el panel de tablebases
menu-tools-tablebase = Tablebases
pane-tablebase = Tablebases
pane-close-tablebase = Cerrar el panel de tablebases
file-dialog-tablebase-dir = Elegir una carpeta con archivos de tablebases Syzygy

tablebase-source-local = Local (Syzygy)
tablebase-source-online = En línea (Lichess)
tablebase-position-result = Posición: { $result }
tablebase-counts = Victorias { $wins }, tablas { $draws }, derrotas { $losses }, desconocidas { $unknown }
tablebase-no-moves = La partida ha terminado en esta posición.

tablebase-col-move = Jugada
tablebase-col-result = Resultado
tablebase-col-dtz = DTZ
tablebase-col-dtm = DTM
tablebase-dtz-tip = Distancia al cero: plies hasta la siguiente captura o jugada de peón, conservando el resultado. No es el número de jugadas hasta el mate.
tablebase-dtm-tip = Distancia al mate. Syzygy no tiene ese valor; solo la fuente en línea lo da, y para algunas posiciones.
tablebase-mate-in = #{ $moves }
tablebase-best-tip = Mejor jugada

tablebase-result-win = Victoria
tablebase-result-maybe-win = ¿Victoria?
tablebase-result-cursed-win = Victoria maldita
tablebase-result-draw = Tablas
tablebase-result-blessed-loss = Derrota bendita
tablebase-result-maybe-loss = ¿Derrota?
tablebase-result-loss = Derrota
tablebase-result-unknown = Desconocido
tablebase-result-cursed-win-tip = Una victoria, pero la regla de las 50 jugadas la convierte en tablas.
tablebase-result-blessed-loss-tip = Una derrota, pero la regla de las 50 jugadas la convierte en tablas.
tablebase-result-maybe-tip = La distancia está redondeada: lo decide el contador de las 50 jugadas.

tablebase-status-not-configured = No hay ninguna tablebase activada. Active abajo los archivos Syzygy locales o la tablebase en línea.
tablebase-status-locked = Las tablebases no están disponibles durante una partida en línea.
tablebase-status-loading = Leyendo las carpetas de tablebases...
tablebase-status-waiting = Consultando la posición...
tablebase-status-stale = Se muestra la posición anterior.

tablebase-issue-no-tables = No se ha encontrado ningún archivo Syzygy en las carpetas.
tablebase-issue-too-many-pieces = { $pieces } piezas: la tablebase llega hasta { $max }.
tablebase-issue-too-few-pieces = Solo los dos reyes: no hay nada que consultar.
tablebase-issue-castling = Queda un derecho de enroque: las tablebases no lo cubren.
tablebase-issue-missing-table = La tabla { $material } no está disponible.
tablebase-issue-corrupt = La tabla { $material } está dañada.
tablebase-issue-network = No hay conexión con el servidor de tablebases.
tablebase-issue-timed-out = La tablebase tardó demasiado en responder.
tablebase-issue-rate-limited = El servidor pide una pausa: inténtelo de nuevo dentro de { $seconds } s.
tablebase-issue-server = El servidor de tablebases ha fallado.
tablebase-issue-invalid = No se ha podido entender la respuesta del servidor.
tablebase-issue-internal = La tablebase ha fallado de forma inesperada.

tablebase-config = Ajustes
tablebase-config-tip = Mostrar u ocultar los ajustes de las tablebases
tablebase-config-local = Tablebases locales (archivos Syzygy)
tablebase-config-online = Tablebase en línea (Lichess)
tablebase-config-online-privacy = Al activarla se envía la posición (FEN) a tablebase.lichess.ovh. Mientras esté desactivada no se envía nada.
tablebase-config-folders = Carpetas con archivos .rtbw y .rtbz
tablebase-config-folder-placeholder = Escriba o pegue una carpeta
tablebase-config-add = Añadir
tablebase-config-browse = Examinar...
tablebase-config-remove = Quitar
tablebase-config-reload = Volver a leer
tablebase-config-dir-counts = { $wdl } WDL, { $dtz } DTZ
tablebase-config-dir-unreadable = no encontrada
tablebase-config-dir-uppercase =
    { $count ->
        [one] { $count } archivo tiene la extensión en mayúsculas (.RTBW o .RTBZ) y se pasa por alto: cámbiela a minúsculas
       *[other] { $count } archivos tienen la extensión en mayúsculas (.RTBW o .RTBZ) y se pasan por alto: cámbiela a minúsculas
    }
tablebase-config-dir-bad =
    { $count ->
        [one] { $count } archivo inservible
       *[other] { $count } archivos inservibles
    }
tablebase-config-summary = Archivos: WDL { $wdl }, DTZ { $dtz }; tabla mayor: { $pieces } piezas
tablebase-config-help = Las tablas no vienen incluidas. Descárguelas de tablebase.lichess.ovh/tables (3-4-5 piezas: alrededor de 1 GB; 6 piezas: alrededor de 150 GB) y elija aquí su carpeta.

tablebase-train = Entrenar
tablebase-train-tip = Juegue esta posición contra la tablebase; los resultados quedan ocultos
tablebase-train-stop = Parar el entrenamiento
tablebase-train-new = Posición nueva
tablebase-train-new-tip = Reemplaza la partida por una posición aleatoria de este material y entrena
tablebase-train-material-placeholder = Material, por ejemplo KRvKP
tablebase-train-go = Ir
tablebase-train-status =
    Entrenando con { $side }: { $moves ->
        [one] { $moves } jugada
       *[other] { $moves } jugadas
    }, { $slips ->
        [one] { $slips } desliz
       *[other] { $slips } deslices
    }. Posición inicial: { $grade }.
tablebase-train-thinking = La tablebase está respondiendo...
tablebase-train-your-move = Le toca jugar.
tablebase-side-white = Blancas
tablebase-side-black = Negras
tablebase-grade-win = victoria
tablebase-grade-draw = tablas
tablebase-grade-loss = derrota
tablebase-verdict-converted = Ha convertido la victoria.
tablebase-verdict-held = Ha mantenido las tablas.
tablebase-verdict-escaped = Ha conseguido más de lo que valía la posición.
tablebase-verdict-lost-as-expected = La posición estaba perdida y la tablebase ganó.
tablebase-verdict-failed = Ha dejado escapar el resultado.
tablebase-verdict-inconclusive = El entrenamiento terminó sin resultado.
tablebase-end-checkmate = Jaque mate.
tablebase-end-stalemate = Rey ahogado.
tablebase-end-insufficient-material = Tablas: no hay material para dar mate.
tablebase-end-fifty-moves = Tablas por la regla de las 50 jugadas.
tablebase-end-repetition = Tablas por repetición.
tablebase-end-out-of-range = La posición ha salido de la tablebase.
tablebase-outcome-summary =
    { $moves ->
        [one] { $moves } jugada
       *[other] { $moves } jugadas
    }, { $slips ->
        [one] { $slips } desliz
       *[other] { $slips } deslices
    }.
tablebase-dismiss = Cerrar

tablebase-notice-busy = Termine antes la partida, el torneo, el entrenador o el diálogo que esté abierto
tablebase-notice-not-at-end = Vaya al final de la línea para entrenar
tablebase-notice-nothing-to-train = Active una tablebase y use una posición que no esté terminada
tablebase-notice-bad-material = Eso no es un material como KRvKP
tablebase-notice-folder-not-saved = Ese nombre de carpeta no se puede guardar en los ajustes
tablebase-notice-too-many-folders = La lista de carpetas está llena
