# Players, tournaments and the spelling file (spec M6-3, slice c).
menu-group-lichess = Lichess
menu-group-fics = FICS
menu-group-players = Jugadores
menu-stats-find-players = Buscador de jugadores...
menu-stats-find-tournaments = Buscador de torneos...
menu-stats-player-info = Información del jugador...
menu-stats-spell = Revisar los nombres
menu-stats-spell-player = Nombres de jugador...
menu-stats-spell-event = Nombres de evento...
menu-stats-spell-site = Nombres de lugar...
menu-stats-spell-round = Nombres de ronda...
menu-stats-add-elo = Añadir clasificación Elo...
menu-file-load-spelling = Cargar archivo de ortografía...
menu-file-reload-spelling = Recargar el archivo de ortografía
menu-file-unload-spelling = Descargar el archivo de ortografía
menu-file-cancel-spelling-load = Cancelar la carga del archivo de ortografía
action-player-finder = Mostrar u ocultar el buscador de jugadores
action-tournament-finder = Mostrar u ocultar el buscador de torneos
action-player-info = Información del jugador
file-dialog-open-spelling = Abrir archivo de ortografía
file-filter-spelling = Archivos de ortografía (.ssp, .ssp.gz)

# Common bits of the windows.
ptools-close = Cerrar
ptools-stop = Parar
ptools-defaults = Por defecto
ptools-update = Actualizar
ptools-progress = { $done } de { $total }
ptools-from-to = a

# Player finder (Scid: "Player Finder").
pfinder-title = Buscador de jugadores
pfinder-title-file = Buscador de jugadores: { $file }
pfinder-title-count = { $count ->
    [one] { $file }, 1 jugador
   *[other] { $file }, { $count } jugadores
}
pfinder-col-rank = #
pfinder-col-games = Partidas
pfinder-col-oldest = Más antigua
pfinder-col-newest = Más reciente
pfinder-col-country = País
pfinder-col-elo = Elo
pfinder-col-name = Nombre
pfinder-games = Partidas
pfinder-player = Jugador
pfinder-elo = Elo
pfinder-list-size = Tamaño de la lista
pfinder-country = País
pfinder-country-tip = no: sin columna. yes: el país de todos. O el principio de un código, como ESP.
pfinder-elo-tip = El Elo más alto de la base de datos. Algunos vienen del archivo de ortografía (estimados).
pfinder-building = Leyendo la base de datos
pfinder-no-base = Abra una base de datos para listar sus jugadores.
pfinder-empty = Ningún jugador coincide.
pfinder-shown = { $count ->
    [one] 1 jugador listado
   *[other] { $count } jugadores listados
}
finder-no-base = No hay ninguna base de datos que listar.
finder-stale = La base de datos cambió mientras se hacía la lista; vuelva a pedirla.
finder-failed = No se pudo hacer la lista.
tmt-filtered = { $games ->
    [one] El filtro contiene la única partida del torneo.
   *[other] El filtro contiene las { $games } partidas del torneo.
}

# Tournament finder (Scid: "Tournaments").
tmt-title = Torneos
tmt-title-file = Torneos: { $file }
tmt-title-player = Torneos: { $player } - { $file }
tmt-col-rank = #
tmt-col-date = Fecha
tmt-col-players = Jugadores
tmt-col-games = Partidas
tmt-col-elo = Elo
tmt-col-event = Evento
tmt-col-site = Lugar
tmt-col-winner = Ganador
tmt-col-second = Segundo
tmt-games = Partidas
tmt-players = Jugadores
tmt-mean-elo = Elo medio
tmt-date = Fecha
tmt-event = Evento
tmt-site = Lugar
tmt-player = Jugador
tmt-country = País
tmt-list-size = Tamaño de la lista
tmt-none = No se encontró ningún torneo que coincida.
tmt-no-base = Abra una base de datos para buscar sus torneos.
tmt-running = Buscando los torneos
tmt-crosstable = Tabla cruzada
tmt-show-in-filter = Mostrar en el filtro
tmt-load-first = Cargar la primera partida
tmt-select-tip = Haga clic en un torneo y elija después qué hacer con él. Un doble clic abre su tabla cruzada.
tmt-shown = { $count ->
    [one] 1 torneo
   *[other] { $count } torneos
}

# Player information (Scid: "Player Information").
pinfo-title = Información del jugador
pinfo-title-name = Información del jugador: { $name }
pinfo-empty = Elija un jugador en el buscador de jugadores o en la información de la partida.
pinfo-no-base = Abra una base de datos para ver las estadísticas de un jugador.
pinfo-working = Contando las partidas
pinfo-stale = Actualizando...
pinfo-no-games = 0 partidas
pinfo-not-in-base = Este nombre no está en la base de datos.
pinfo-no-spelling = No hay ningún archivo de ortografía cargado, así que no hay título, país ni biografía.
pinfo-approximate = Datos aproximados: el nombre solo empieza como el del jugador.
pinfo-candidates = Posibles coincidencias: { $names }
pinfo-title-label = Título
pinfo-country-label = País
pinfo-born = Nacido
pinfo-peak = Elo máximo
pinfo-peak-estimate = { $peak } (estimado)
pinfo-bio = Biografía
pinfo-fide = Perfil FIDE
pinfo-games = { $count ->
    [one] 1 partida
   *[other] { $count } partidas
}
pinfo-dates = { $first }  a  { $last }
pinfo-filter-games = { $count ->
    [one] Filtro: 1 partida
   *[other] Filtro: { $count } partidas
}
pinfo-legend = Ganadas / Perdidas / Tablas
pinfo-won = Ganadas
pinfo-lost = Perdidas
pinfo-drawn = Tablas
pinfo-all = Todas las partidas
pinfo-filter = Partidas del filtro
pinfo-against = Contra { $name }
pinfo-total = Total
pinfo-white = Blancas
pinfo-black = Negras
pinfo-openings-white = Aperturas más habituales con blancas
pinfo-openings-black = Aperturas más habituales con negras
pinfo-rating-history = Historial de Elo
pinfo-lookup = Buscar un nombre
pinfo-tournaments = Torneos
pinfo-edit-ratings = Editar los Elos
pinfo-edit-name = Editar el nombre
pinfo-later-tip = Disponible con el editor de nombres, en una versión posterior.
pinfo-recent = Jugadores recientes
pinfo-no-player = No hay ningún jugador que buscar.
pinfo-bad-link = Ese enlace no es de esta ventana.
pinfo-no-fide = Las notas de este jugador no tienen perfil FIDE.
pinfo-fide-failed = No se pudo iniciar el navegador web.
pinfo-filter-set = { $games ->
    [one] El filtro contiene 1 partida.
   *[other] El filtro contiene { $games } partidas.
}

# Spelling file and the name checker (Scid: "Spellcheck").
spell-title = Revisión ortográfica
spell-title-kind = Revisión ortográfica: { $kind }
spell-kind-player = nombres de jugador
spell-kind-event = nombres de evento
spell-kind-site = nombres de lugar
spell-kind-round = nombres de ronda
spell-col-apply = Aplicar
spell-col-old = Nombre en la base de datos
spell-col-new = Nombre correcto
spell-col-games = Partidas
spell-col-life = Vida
spell-ambiguous = Ambiguos
spell-ambiguous-tip = Muestra también los nombres con los que coincide más de un nombre correcto. Nunca vienen marcados.
spell-surnames = Apellidos
spell-surnames-tip = Mira también los nombres que son solo un apellido.
spell-select-all = Marcar todos
spell-select-none = Desmarcar todos
spell-find-placeholder = Buscar en la lista
spell-copy-text = Copiar como texto
spell-rescan = Volver a examinar
spell-apply = Hacer las correcciones
spell-ambiguous-mark = ambiguo
spell-found = { $count ->
    [one] 1 corrección encontrada ({ $kind }).
   *[other] { $count } correcciones encontradas ({ $kind }).
}
spell-ticked = { $ticked } de { $total } marcados
spell-scanning = Buscando correcciones
spell-reading = Leyendo el archivo de ortografía
spell-writing = Escribiendo las correcciones
spell-empty = No se encontró ninguna corrección.
spell-partial = El examen se detuvo: la lista es parcial.
spell-read-only = Esta base de datos no se puede modificar.
spell-confirm = Confirme que quiere hacer las correcciones. Esto no se puede deshacer.
spell-confirm-yes = Hacer las correcciones
spell-loaded = Archivo de ortografía cargado: { $players } jugadores, { $events } eventos, { $sites } lugares, { $rounds } rondas.
spell-read-error = No se pudo leer el archivo de ortografía: { $reason }
spell-error-not-a-file = no es un archivo
spell-error-too-large = es demasiado grande
spell-error-gzip = los datos comprimidos están dañados
spell-error-unclosed-quote = una cabecera de sección de la línea { $line } tiene una comilla sin cerrar
spell-error-cancelled = se canceló la lectura
spell-not-loaded = No hay ningún archivo de ortografía cargado. Puede cargar uno desde el menú Archivo.
spell-no-elo = El archivo de ortografía no tiene clasificación Elo (líneas %Elo). Cargue un archivo que la tenga.
spell-no-base = No hay ninguna base de datos sobre la que trabajar.
spell-none-valid = No se encontró ninguna corrección válida.
spell-interrupted = Se detuvo antes del final.
spell-done = { $names ->
    [one] Se corrigió 1 nombre ({ $kind }) que aparecía { $times } veces en total.
   *[other] Se corrigieron { $names } nombres ({ $kind }) que aparecían { $times } veces en total.
}
spell-done-skipped = { $count ->
    [one] Se ignoró 1 cambio de nombre de jugador por la edad del jugador o por la fecha de la partida.
   *[other] Se ignoraron { $count } cambios de nombre de jugador por la edad del jugador o por la fecha de la partida.
}
spell-not-found = { $count ->
    [one] 1 nombre ya no estaba en la base de datos.
   *[other] { $count } nombres ya no estaban en la base de datos.
}
spell-game-not-refreshed = Las etiquetas de la partida que está en pantalla siguen mostrando los nombres antiguos; vuelva a cargar la partida.

# Add Elo (Scid: "Add Elo ratings").
spell-add-elo = Añadir clasificación Elo
spell-elo-description = Añade el Elo de los jugadores a las partidas, con la información del archivo de ortografía (clasificaciones).
spell-elo-overwrite = Sobrescribir las clasificaciones que ya existen
spell-elo-scope = Añadir las clasificaciones a
spell-elo-all = Todas las partidas
spell-elo-filter = Las partidas del filtro
spell-elo-plan = Comprobar
spell-elo-planning = Calculando lo que cambiaría
spell-elo-planned = { $games ->
    [one] Se añadirían { $ratings } clasificaciones a 1 partida.
   *[other] Se añadirían { $ratings } clasificaciones a { $games } partidas.
}
spell-elo-add = Añadir las clasificaciones
spell-elo-writing = Escribiendo las clasificaciones
spell-elo-done = { $games ->
    [one] Se añadieron { $ratings } clasificaciones Elo a 1 partida.
   *[other] Se añadieron { $ratings } clasificaciones Elo a { $games } partidas.
}
spell-elo-nothing = No hay nada que añadir.
menu-group-statistics = Estadísticas y gráficos
