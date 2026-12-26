# The ECO tools (spec M5-7b): the ECO browser, the classification of a
# database, "Identify opening" and "Find novelty". The equivalents of the
# texts of Scid are in `english.tcl` (WindowsECO, ToolsMaintClass, GameDeepest,
# GameNovelty, Classify*, ECO*, Novelty*).

menu-game-identify-opening = Identificar la apertura
menu-game-novelty = Encontrar novedad...
menu-tools-eco-browser = Navegador ECO...
menu-tools-eco-classify = Clasificar partidas por ECO...

# The translation of the names of the openings: one `from => to` per line. As
# in Scid, the pairs act from the last to the first: the single words are at
# the bottom and act first, and the word-order corrections, which match the
# text once it is already in Spanish, are at the top and act last. A word that
# is part of another one (`Open`, `Opening`) comes before it.
eco-glossary =
    de Rey Gambito => Gambito de Rey
    de Dama Gambito => Gambito de Dama
    de Rey India => India de Rey
    de Dama India => India de Dama
    de Rey Peón => Peón de Rey
    de Dama Peón => Peón de Dama
    Antigua India => India Antigua
    Cuatro Peones Ataque => Ataque de los Cuatro Peones
    Siciliana Defensa => Defensa Siciliana
    Francesa Defensa => Defensa Francesa
    Inglesa Defensa => Defensa Inglesa
    Holandesa Defensa => Defensa Holandesa
    Eslava Defensa => Defensa Eslava
    Moderna Defensa => Defensa Moderna
    Clásica Defensa => Defensa Clásica
    Caro-Kann Defensa => Defensa Caro-Kann
    Nimzowitsch Defensa => Defensa Nimzowitsch
    Alekhine Defensa => Defensa Alekhine
    Cambio Variante => Variante del Cambio
    Clásica Variante => Variante Clásica
    Moderna Variante => Variante Moderna
    Abierta Variante => Variante Abierta
    Cerrada Variante => Variante Cerrada
    Simétrica Variante => Variante Simétrica
    Ortodoxa Variante => Variante Ortodoxa
    Principal Línea => Línea Principal
    Gambit => Gambito
    Defence => Defensa
    Defense => Defensa
    Attack => Ataque
    Variation => Variante
    Line => Línea
    Open => Abierta
    Opening => Apertura
    Closed => Cerrada
    System => Sistema
    Declined => Declinado
    Accepted => Aceptado
    Exchange => Cambio
    Classical => Clásica
    Modern => Moderna
    Old => Antigua
    Main => Principal
    Symmetrical => Simétrica
    Orthodox => Ortodoxa
    Sicilian => Siciliana
    Spanish => Española
    French => Francesa
    English => Inglesa
    Dutch => Holandesa
    Catalan => Catalana
    Slav => Eslava
    Indian => India
    Knights => Caballos
    Pawn => Peón
    Pawns => Peones
    King's => de Rey
    Queen's => de Dama
    Two => Dos
    Three => Tres
    Four => Cuatro

eco-close = Cerrar
eco-stop = Parar

eco-browser-title = Navegador ECO
eco-browser-all = Todas las divisiones ECO
eco-browser-section = División ECO { $code }
eco-browser-code = Código ECO { $code }
eco-browser-summary = { $games } partidas: +{ $white } ={ $draw } -{ $black } ({ $whole },{ $tenth }%)
eco-browser-counting = Contando las partidas...
eco-browser-base = Base de datos { $name } ({ $classified } de { $total } partidas clasificadas)
eco-browser-no-bars = No hay nada por debajo de este código: se listan las aperturas del archivo ECO.
eco-browser-up = Subir
eco-browser-search = Buscar
eco-browser-search-placeholder = Buscar una apertura por su nombre o su código
eco-browser-scope-all = Todas las partidas
eco-browser-scope-filter = Solo el filtro
eco-browser-no-book = No hay ningún archivo ECO cargado.
eco-browser-load-file = Cargar archivo ECO...
eco-browser-no-entries = El archivo ECO no tiene ninguna apertura aquí.
eco-browser-truncated = Solo se muestran las primeras { $count } aperturas.
eco-browser-list-all = Aperturas del archivo ECO (haga clic en una para importar su línea)
eco-browser-list-node = Aperturas de este código (haga clic en una para importar su línea)
eco-browser-found = Aperturas que contienen "{ $text }" (haga clic en una para importar su línea)

eco-classify-title = Clasificar partidas por ECO
eco-classify-base = Base de datos { $name } ({ $games } partidas)
eco-classify-which = Partidas a clasificar
eco-classify-new = Solo las partidas que aún no tienen código ECO
eco-classify-all = Todas las partidas (sobrescribe los códigos ECO antiguos)
eco-classify-filter = Solo las partidas del filtro ({ $count })
eco-classify-year = Todas las partidas jugadas en el último año
eco-classify-month = Todas las partidas jugadas en el último mes
eco-classify-since = Partidas jugadas desde
eco-classify-since-placeholder = AAAA.MM.DD
eco-classify-invalid-date = Escriba una fecha que empiece por el año, como 2020.01.31.
eco-classify-codes = Códigos ECO a usar
eco-classify-basic = Solo códigos básicos ("B12")
eco-classify-extended = Extensiones ("B12j")
eco-classify-preview = Vista previa
eco-classify-run = Clasificar
eco-classify-no-book = No hay ningún archivo ECO cargado. Cargue uno antes en el navegador ECO.
eco-classify-read-only = No se puede escribir en esta base de datos: solo está disponible la vista previa.
eco-classify-progress = Clasificando: { $percent }%
eco-classify-preview-done = { $classified } partidas examinadas: { $changed } cambiarían.
eco-classify-done = { $classified } partidas clasificadas: { $changed } cambiaron, { $written } escritas.
eco-classify-stopped = Interrumpida: { $classified } partidas examinadas, { $written } escritas.
eco-classify-unreadable = No se pudieron leer { $count } partidas.
eco-classify-error = La clasificación se detuvo: { $reason }

eco-novelty-title = Encontrar novedad
eco-novelty-help = Encuentra la primera jugada de esta partida que ninguna otra partida de la base de datos elegida ha jugado.
eco-novelty-database = Base de datos
eco-novelty-older = Solo partidas más antiguas (antes de { $date })
eco-novelty-find = Encontrar novedad
eco-novelty-searching = Buscando: { $percent }%
eco-novelty-found = Novedad: { $move }
eco-novelty-none = No se encontró ninguna novedad en esta partida.
eco-novelty-stopped = Búsqueda de novedades interrumpida.
eco-novelty-non-standard = Esta partida empieza desde una posición propia: no hay búsqueda de novedades.
eco-novelty-failed = La búsqueda falló: no se puede leer una partida de la base de datos.
eco-novelty-empty = La partida no tiene jugadas.

eco-notice-no-book = No hay ningún archivo ECO cargado.
eco-notice-opening = Apertura { $eco }: { $name } (después de la media jugada { $ply })
eco-notice-no-opening = Ninguna posición de esta partida está en el archivo ECO.
eco-notice-preview = Vista previa ECO: { $classified } partidas examinadas, { $changed } cambiarían.
eco-notice-classified = Clasificación ECO: { $classified } partidas examinadas, { $changed } cambiaron, { $written } escritas.
eco-notice-classify-stopped = Clasificación ECO interrumpida: { $classified } partidas examinadas, { $written } escritas.
eco-notice-read-only = No se puede escribir en esta base de datos: solo es posible la vista previa.
eco-notice-novelty = Novedad: { $move }
eco-notice-no-novelty = No se encontró ninguna novedad en esta partida.
eco-notice-novelty-stopped = Búsqueda de novedades interrumpida.
eco-notice-novelty-non-standard = Esta partida empieza desde una posición propia: no hay búsqueda de novedades.
eco-notice-novelty-failed = La búsqueda de novedades falló: no se puede leer una partida de la base de datos.
eco-notice-line-failed = No se pudieron jugar las jugadas de esa apertura.
