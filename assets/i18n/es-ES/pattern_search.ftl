# Search for tactics and patterns (spec M6-2, slice d). The sentences of the
# cards are built from a key plus arguments (see the rustdoc of
# `mychess_app::Sentence`): a region is written with its own preposition and
# the front-end drops "anywhere" from inside a sentence.

menu-search-pattern = Tácticas y patrones...

pattern-title = Tácticas y patrones
pattern-tab-presets = Predefinidos
pattern-tab-advanced = Personalizado
pattern-presets-hint = Elija una táctica y pulse Buscar.
pattern-customize = Personalizar
pattern-customize-tip = Copiar este patrón a la pestaña Personalizado para cambiarlo
pattern-run = Buscar
pattern-stop = Parar
pattern-stop-tip = Parar la búsqueda; el filtro queda como estaba
pattern-close = Cerrar
pattern-hide = Mostrar el tablero
pattern-hide-tip = Ocultar esta ventana para ver las apariciones en el tablero
pattern-show = Tácticas y patrones
pattern-show-tip = Abrir de nuevo la ventana de búsqueda
pattern-test-game = Probar en esta partida
pattern-test-game-tip = Ejecutar el patrón solo en la partida del tablero, sin tocar el filtro
pattern-test-result = { $count ->
    [one] Se cumple en una posición de esta partida
   *[other] Se cumple en { $count } posiciones de esta partida
}
pattern-test-none = No se cumple en ningún punto de esta partida

# Scope and execution.
pattern-scope-title = Dónde buscar
pattern-op = Ajuste del filtro
pattern-op-reset = Buscar en todas las partidas
pattern-op-and = Restringir el filtro
pattern-op-or = Añadir al filtro
pattern-reference = Buscar en la base de datos
pattern-reference-none = Elija una base de datos
pattern-move-range = Número de jugada
pattern-hold = Debe cumplirse durante al menos
pattern-hold-unit = { $count ->
    [one] media jugada
   *[other] medias jugadas
}
pattern-end-only = Solo la posición final
pattern-ignore-colors = Ignorar los colores
pattern-progress = { $done } de { $total } partidas
pattern-summary = { $matched } / { $start } partidas ({ $secs } s)
pattern-interrupted = Búsqueda interrumpida
pattern-unknown = { $count ->
    [one] Una posición demasiado compleja para comprobarla
   *[other] { $count } posiciones demasiado complejas para comprobarlas
}
pattern-unreadable = { $count ->
    [one] Una partida ilegible
   *[other] { $count } partidas ilegibles
}
pattern-cost-title = Búsqueda larga
pattern-cost-warning = Esta búsqueda puede tardar mucho (unas { $positions } posiciones en { $games } partidas). ¿Continuar?
pattern-cost-yes = Buscar de todos modos
pattern-cost-no = Cancelar

# Occurrences.
pattern-occurrence = Aparición { $n } de { $total }
pattern-occurrence-test = Prueba: aparición { $n } de { $total }
pattern-hit-prev = Aparición anterior
pattern-hit-next = Aparición siguiente
pattern-hit-clear = Olvidar las apariciones
pattern-hit-none = Ninguna aparición en esta partida

# Presets.
pattern-preset-mate-in = Mate en { $n }
pattern-preset-pin = Clavada
pattern-preset-fork = Horquilla
pattern-preset-skewer = Enfilada
pattern-preset-discovered = Ataque a la descubierta
pattern-preset-double-attack = Ataque doble
pattern-preset-sacrifice = Sacrificio
pattern-preset-hanging = Pieza colgada
pattern-preset-passed-pawn = Peón pasado
pattern-preset-exposed-king = Rey expuesto
pattern-preset-back-rank = Mate del pasillo
pattern-preset-promotion = Promoción
pattern-preset-iqp = Peón de dama aislado (blancas)
pattern-preset-iqp-black = Peón de dama aislado (negras)
pattern-preset-iqp-both = Peones de dama aislados (los dos bandos)
pattern-preset-hanging-pawns = Peones colgantes
pattern-preset-maroczy = Estructura Maróczy
pattern-preset-fianchetto-light = Fianchetto (alfil de casillas claras)
pattern-preset-fianchetto-dark = Fianchetto (alfil de casillas oscuras)
pattern-preset-fianchetto-four = Doble fianchetto
pattern-preset-opposite-castling = Enroques en flancos opuestos
pattern-preset-mate-in-desc = Un bando tiene mate en el número de jugadas elegido.
pattern-preset-pin-desc = Una pieza no puede moverse sin exponer a otra de más valor.
pattern-preset-fork-desc = Una pieza ataca a la vez a dos objetivos que merece la pena capturar.
pattern-preset-skewer-desc = Una pieza valiosa está atacada y debe moverse, exponiendo a la que tiene detrás.
pattern-preset-discovered-desc = Al mover una pieza se abre la línea de otra.
pattern-preset-double-attack-desc = Una jugada ataca dos objetivos al mismo tiempo.
pattern-preset-sacrifice-desc = Se entrega material y luego se recupera, o se acaba en mate.
pattern-preset-hanging-desc = Una pieza está atacada y nadie la defiende.
pattern-preset-passed-pawn-desc = Un peón sin ningún peón enemigo delante ni al lado de su camino.
pattern-preset-exposed-king-desc = El rey ha perdido la cobertura de sus peones.
pattern-preset-back-rank-desc = Jaque mate en la primera fila, con el rey encerrado por sus propios peones.
pattern-preset-promotion-desc = Un peón llega a la última fila y se convierte en otra pieza.
pattern-preset-iqp-desc = Peón blanco en d4 sin ningún peón blanco en las columnas c y e.
pattern-preset-iqp-black-desc = Peón negro en d5 sin ningún peón negro en las columnas c y e.
pattern-preset-iqp-both-desc = Peones de dama aislados en los dos bandos.
pattern-preset-hanging-pawns-desc = Peones uno al lado del otro en c y d, sin peones en b ni en e.
pattern-preset-maroczy-desc = Peones blancos en c4 y e4, sin ningún peón blanco en la columna d.
pattern-preset-fianchetto-light-desc = El alfil de casillas claras en la diagonal larga.
pattern-preset-fianchetto-dark-desc = El alfil de casillas oscuras en la diagonal larga.
pattern-preset-fianchetto-four-desc = Los dos alfiles en las diagonales largas.
pattern-preset-opposite-castling-desc = Un rey enrocado largo y el otro corto.

# Parameters of the presets.
pattern-param-by = Quién
pattern-param-n = Jugadas hasta el mate
pattern-param-mate-mode = Mate
pattern-param-max-nodes = Esfuerzo de búsqueda (posiciones)
pattern-param-piece = Pieza
pattern-param-target-piece = Pieza objetivo
pattern-param-against-king = Clavada contra el rey
pattern-param-discovery = Tipo
pattern-param-min-net = Material entregado (al menos)
pattern-param-outcome = Después
pattern-param-within = Jugadas para recuperarlo
pattern-param-require-win = Solo en las partidas que ganó el bando
pattern-param-min-own-rank = Avanzado hasta la fila
pattern-param-rank-any = Cualquiera
pattern-param-other = Opción
pattern-mate-mode-played = Mate que se jugó
pattern-mate-mode-available = Cualquier mate que hubiera
pattern-mate-forcing-only = Solo los mates que empiezan con jaque
pattern-discovery-attack = Ataque
pattern-discovery-check = Jaque
pattern-discovery-double-check = Jaque doble
pattern-any-piece-hint = No elegir ninguna pieza significa cualquier pieza.

# Values.
pattern-who-white = Blancas
pattern-who-black = Negras
pattern-who-any = Cualquier bando
pattern-who-mover = El que juega
pattern-who-opponent = El otro bando
pattern-role-king = rey
pattern-role-queen = dama
pattern-role-rook = torre
pattern-role-bishop = alfil
pattern-role-knight = caballo
pattern-role-pawn = peón
pattern-role-any = cualquier pieza
pattern-role-minor = pieza menor
pattern-phase-opening = apertura
pattern-phase-middlegame = medio juego
pattern-phase-endgame = final
pattern-status-check = en jaque
pattern-status-checkmate = en jaque mate
pattern-status-stalemate = ahogado
pattern-result-white-wins = Ganan las blancas
pattern-result-draw = tablas
pattern-result-black-wins = Ganan las negras
pattern-result-unknown = resultado desconocido
pattern-flag-yes = sí
pattern-flag-no = no
pattern-flag-both = indiferente
pattern-castle-none = ninguno
pattern-castle-short = corto
pattern-castle-long = largo
pattern-castle-any = cualquiera
pattern-gain-any = cualquier ataque
pattern-gain-undefended = solo si está indefensa
pattern-gain-wins-material = solo si gana material
pattern-when-any = en cualquier momento
pattern-when-actor-just-moved = justo después de mover la pieza
pattern-when-actor-to-move = cuando le toca jugar a su bando
pattern-outcome-recovered = se recupera el material
pattern-outcome-mate = acaba en mate
pattern-outcome-either = se recupera el material o acaba en mate
pattern-outcome-any = no se exige nada más
pattern-bishops-either = Cualquier alfil
pattern-bishops-same = alfiles del mismo color
pattern-bishops-opposite = alfiles de distinto color
pattern-list-and = { $head } y { $last }
pattern-list-or = { $head } o { $last }

# Regions.
pattern-region-anywhere = en cualquier lugar
pattern-region-kind-anywhere = Cualquier lugar
pattern-region-kind-squares = Casillas
pattern-region-kind-file = Columna
pattern-region-kind-rank = Fila
pattern-region-kind-own-rank = Fila propia
pattern-region-kind-rect = Rectángulo
pattern-region-kind-named = Zona
pattern-region-pick = Pulse en las casillas para elegirlas
pattern-region-use-marks = Usar las casillas marcadas
pattern-region-clear = Limpiar
pattern-region-from = Desde
pattern-region-to = Hasta

# The pieces of the sentences of the cards.
pattern-ref-actor = { $piece } ({ $side }){ $where }
pattern-ref-target = { $piece }{ $where }
pattern-material-count =
    { $piece } ({ $side }): { $same ->
        [1] { $min }
       *[other] de { $min } a { $max }
    }
pattern-material-diff =
    diferencia (blancas - negras): { $same ->
        [1] { $min }
       *[other] de { $min } a { $max }
    }

# The sentences of the cards.
pattern-sentence-piece = { $side }: { $piece }{ $where }
pattern-sentence-piece-none = { $side }: { $piece }{ $where } (cantidad: 0)
pattern-sentence-piece-exactly = { $side }: { $piece }{ $where } (cantidad: { $count })
pattern-sentence-piece-between = { $side }: { $piece }{ $where } (cantidad: de { $min } a { $max })
pattern-sentence-piece-at-least = { $side }: { $piece }{ $where } (cantidad: al menos { $min })
pattern-sentence-material = Material: { $parts }
pattern-sentence-material-any = Material: cualquiera
pattern-sentence-side-to-move = Lado que juega: { $side }
pattern-sentence-phase = Fase: { $phase }
pattern-sentence-status = El que juega está { $status }
pattern-sentence-move-previous = Jugada anterior: { $by }, { $piece }{ $from }{ $to }; captura: { $capture }; jaque: { $check }; promoción: { $promotion }; enroque: { $castling }
pattern-sentence-move-next = Jugada siguiente: { $by }, { $piece }{ $from }{ $to }; captura: { $capture }; jaque: { $check }; promoción: { $promotion }; enroque: { $castling }
pattern-sentence-result = Resultado de la partida: { $results }
pattern-sentence-passed-pawn = { $side }: peón pasado{ $where } (al menos { $min })
pattern-sentence-isolated-pawn = { $side }: peón aislado{ $where } (al menos { $min })
pattern-sentence-doubled-pawns = { $side }: peones doblados{ $where } (al menos { $min })
pattern-sentence-exposed-king = { $side }: rey expuesto{ $where }
pattern-sentence-bishop-pair = { $side }: tiene la pareja de alfiles
pattern-sentence-attacks =
    { $actor } ataca a { $target } ({ $gain }; { $when }{ $new ->
        [1] ; creado por la última jugada
       *[other] { "" }
    })
pattern-sentence-defends =
    { $actor } defiende a { $target } ({ $when }{ $new ->
        [1] ; creado por la última jugada
       *[other] { "" }
    })
pattern-sentence-pin =
    { $actor } clava a { $target } contra { $behind } ({ $when }{ $new ->
        [1] ; creado por la última jugada
       *[other] { "" }
    })
pattern-sentence-skewer =
    { $actor } enfila a { $target } delante de { $behind } ({ $when }{ $new ->
        [1] ; creado por la última jugada
       *[other] { "" }
    })
pattern-sentence-fork =
    { $actor } hace horquilla a { $count } o más de: { $target } ({ $when }{ $new ->
        [1] ; creado por la última jugada
       *[other] { "" }
    })
pattern-sentence-discovered-attack = { $by }: ataque a la descubierta (pieza que movió: { $piece })
pattern-sentence-discovered-check = { $by }: jaque a la descubierta (pieza que movió: { $piece })
pattern-sentence-double-check = { $by }: jaque doble (pieza que movió: { $piece })
pattern-sentence-double-attack = { $by }: ataque doble
pattern-sentence-sacrifice = { $by }: sacrifica { $piece } (pérdida neta de al menos { $net }); { $outcome } en { $within } { $within ->
    [one] jugada
   *[other] jugadas
}
pattern-sentence-mate =
    { $by }: mate en { $same ->
        [1] { $min }
       *[other] de { $min } a { $max }
    } { $max ->
        [one] jugada
       *[other] jugadas
    } ({ $mode }{ $forcing ->
        [1] ; { pattern-mate-forcing-only }
       *[other] { "" }
    })

# The editor.
pattern-add-condition = Añadir una condición
pattern-cat-logic = Grupos
pattern-cat-pieces = Piezas y casillas
pattern-cat-relations = Relaciones
pattern-cat-tactics = Tácticas
pattern-cat-structure = Estructura y seguridad del rey
pattern-cat-move = Jugada y estado
pattern-group-all = Todas estas (Y)
pattern-group-any = Alguna de estas (O)
pattern-group-not = Esta no (NO)
pattern-group-short-all = Y
pattern-group-short-any = O
pattern-group-short-not = NO
pattern-cond-piece = Pieza en casillas
pattern-cond-material = Material
pattern-cond-side = Lado que juega
pattern-cond-phase = Fase
pattern-cond-status = Estado
pattern-cond-previous-move = Jugada anterior
pattern-cond-next-move = Jugada siguiente
pattern-cond-result = Resultado de la partida
pattern-cond-passed-pawn = Peón pasado
pattern-cond-isolated-pawn = Peón aislado
pattern-cond-doubled-pawns = Peones doblados
pattern-cond-exposed-king = Rey expuesto
pattern-cond-bishop-pair = Pareja de alfiles
pattern-cond-attacks = Ataca
pattern-cond-defends = Defiende
pattern-cond-pins = Clava
pattern-cond-skewers = Enfila
pattern-cond-forks = Hace horquilla
pattern-cond-discovered = Ataque a la descubierta
pattern-cond-double-attack = Ataque doble
pattern-cond-sacrifice = Sacrificio
pattern-cond-mate = Mate en N
pattern-empty-tree = Añada una condición para empezar.
pattern-pick-card = Elija una tarjeta para editarla.
pattern-remove = Quitar
pattern-move-up = Subir
pattern-move-down = Bajar
pattern-wrap = Envolver en
pattern-unwrap = Desenvolver
pattern-change-group = Convertir en
pattern-new = Patrón nuevo
pattern-name-label = Nombre
pattern-name-placeholder = Nombre del patrón
pattern-description-placeholder = Descripción (opcional)
pattern-issue-here = Corrija antes esta tarjeta.
pattern-field-side = Bando
pattern-field-piece = Pieza
pattern-field-where = Casillas
pattern-field-actor = Pieza que actúa
pattern-field-target = Objetivo
pattern-field-behind = Pieza de detrás
pattern-field-count = Cantidad
pattern-field-min = Al menos
pattern-field-max = Como máximo
pattern-field-limit = Límite
pattern-field-diff = Diferencia
pattern-field-bishops = Alfiles
pattern-field-gain = Ganancia
pattern-field-when = Cuándo
pattern-field-new = Solo si lo creó la última jugada
pattern-field-targets = Número de objetivos
pattern-field-capture = Captura
pattern-field-check = Jaque
pattern-field-promotion = Promoción
pattern-field-castling = Enroque
pattern-field-net = Pérdida neta (al menos)
pattern-field-within = En un plazo de (jugadas)
pattern-field-outcome = Después
pattern-field-mate-min = Menos jugadas
pattern-field-mate-max = Más jugadas
pattern-field-nodes = Esfuerzo de búsqueda
pattern-field-phase = Fase
pattern-field-status = Estado
pattern-field-results = Resultados
pattern-field-discovery = Tipo
pattern-field-moved = Pieza que movió

# My patterns.
pattern-saved-title = Mis patrones
pattern-save = Guardar el patrón...
pattern-save-tip = Guardar el patrón con este nombre
pattern-import = Importar...
pattern-export = Exportar...
pattern-import-title = Importar un patrón
pattern-export-title = Exportar el patrón
pattern-file-filter = Patrones de MyChess
pattern-saved-empty = Todavía no hay patrones guardados.
pattern-saved-load-tip = Abrir este patrón en la pestaña Personalizado
pattern-saved-delete-tip = Borrar este patrón
pattern-saved-damaged = (archivo ilegible)
pattern-saved-no-folder = No hay ninguna carpeta para los patrones guardados.

# Remarks.
pattern-notice-unknown-preset = No hay ningún patrón predefinido llamado { $name }.
pattern-notice-unknown-preset-blank = No hay ningún patrón predefinido.
pattern-notice-no-database = No hay ninguna base de datos en la que buscar.
pattern-notice-stale = La base de datos cambió durante la búsqueda; el resultado se descartó.
pattern-notice-failed = La búsqueda no se pudo completar.
pattern-notice-hits-failed = No se pudieron calcular las apariciones en esta partida.
pattern-notice-no-saved-folder = No hay ninguna carpeta para los patrones guardados.
pattern-notice-saved = Patrón "{ $name }" guardado.
pattern-notice-deleted = Patrón "{ $name }" borrado.
pattern-notice-saved-not-found = No hay ningún patrón guardado llamado "{ $name }".
pattern-notice-invalid-saved-name = Este nombre no se puede usar para un patrón.
pattern-notice-saved-failed = El patrón guardado no se pudo leer ni escribir.
pattern-notice-imported = Patrón "{ $name }" importado.
pattern-notice-import-failed = El patrón no se pudo importar.
pattern-notice-exported = Patrón exportado.
pattern-notice-export-failed = El patrón no se pudo exportar.
pattern-error-empty-group = Este grupo está vacío.
pattern-error-too-deep = El patrón está anidado demasiado profundamente.
pattern-error-too-many-nodes = El patrón tiene demasiadas condiciones.
pattern-error-mover-not-allowed = "El que juega" no se puede usar aquí: después de la jugada, use "El otro bando".
pattern-error-invalid = Valor no válido en { $path }.
pattern-error-invalid-param = Valor no válido para "{ $field }".
pattern-error-file = No se puede leer este archivo de patrón.
pattern-error-newer-version = Este patrón se guardó con una versión más reciente de MyChess.
pattern-edit-refused-bad-path = Esa tarjeta ya no existe.
pattern-edit-refused-not-a-group = Solo un grupo Y / O admite elementos nuevos.
pattern-edit-refused-root = El primer grupo no se puede quitar ni mover.
pattern-edit-refused-too-deep = Los grupos quedarían anidados demasiado profundamente.
pattern-edit-refused-too-many-nodes = El patrón tendría demasiadas condiciones.
pattern-edit-refused-group-full = Un grupo admite como máximo { $limit } elementos.
pattern-edit-refused-move-into-itself = Una tarjeta no se puede mover dentro de sí misma.
pattern-edit-refused-needs-one-item = El grupo debe tener exactamente un elemento.
pattern-edit-refused-no-region = Esta tarjeta no tiene casillas que fijar.
pattern-edit-refused-no-marks = El comentario del tablero no marca ninguna casilla.

pattern-region-squares =
    { $mode ->
        [from] desde { $squares }
        [to] a { $squares }
       *[at] en { $squares }
    }

pattern-region-file =
    { $mode ->
        [from] desde la columna { $file }
        [to] a la columna { $file }
       *[at] en la columna { $file }
    }

pattern-region-rank =
    { $mode ->
        [from] desde la fila { $rank }
        [to] a la fila { $rank }
       *[at] en la fila { $rank }
    }

pattern-region-own-rank =
    { $mode ->
        [from] desde su propia fila { $rank }
        [to] a su propia fila { $rank }
       *[at] en su propia fila { $rank }
    }

pattern-region-rect =
    { $mode ->
        [from] desde dentro del rectángulo { $from }-{ $to }
        [to] a dentro del rectángulo { $from }-{ $to }
       *[at] dentro del rectángulo { $from }-{ $to }
    }

pattern-region-named-center =
    { $mode ->
        [from] desde las casillas centrales
        [to] a las casillas centrales
       *[at] en las casillas centrales
    }

pattern-region-named-extended-center =
    { $mode ->
        [from] desde el centro ampliado
        [to] al centro ampliado
       *[at] en el centro ampliado
    }

pattern-region-named-queen-side =
    { $mode ->
        [from] desde el flanco de dama
        [to] al flanco de dama
       *[at] en el flanco de dama
    }

pattern-region-named-king-side =
    { $mode ->
        [from] desde el flanco de rey
        [to] al flanco de rey
       *[at] en el flanco de rey
    }

pattern-region-named-white-half =
    { $mode ->
        [from] desde el campo de las blancas
        [to] al campo de las blancas
       *[at] en el campo de las blancas
    }

pattern-region-named-black-half =
    { $mode ->
        [from] desde el campo de las negras
        [to] al campo de las negras
       *[at] en el campo de las negras
    }

pattern-region-named-light-squares =
    { $mode ->
        [from] desde las casillas claras
        [to] a las casillas claras
       *[at] en las casillas claras
    }

pattern-region-named-dark-squares =
    { $mode ->
        [from] desde las casillas oscuras
        [to] a las casillas oscuras
       *[at] en las casillas oscuras
    }

pattern-region-named-edge =
    { $mode ->
        [from] desde el borde del tablero
        [to] al borde del tablero
       *[at] en el borde del tablero
    }

pattern-region-named-long-diagonals =
    { $mode ->
        [from] desde las diagonales largas
        [to] a las diagonales largas
       *[at] en las diagonales largas
    }
