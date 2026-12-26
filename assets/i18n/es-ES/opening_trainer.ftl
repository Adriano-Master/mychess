# The opening trainer (spec M8-5). The Scid's texts are in `english.tcl`
# (Openingtrainer, PlayerBestMove, OpponentBestMove, RemoveGames,
# OnlyFlaggedLines, resetStats, MaxPly, Movenotinrepertoire, EndOfVar, ...).

action-opening-trainer = Entrenador de aperturas
menu-play-opening-trainer = Entrenador de aperturas...

opening-title = Entrenador de aperturas
opening-title-white = Entrenador de aperturas - Blancas
opening-title-black = Entrenador de aperturas - Negras

opening-side = Bando que se entrena
opening-side-white = Blancas
opening-side-black = Negras
opening-side-both = Ambos
opening-source = Repertorio
opening-source-typed = Por tipo de base de datos
opening-source-base = Base de datos actual
opening-source-file = Archivo...
opening-choose-file = Elegir...
opening-file-dialog-title = Elegir el repertorio (libro, máscara o partidas)
opening-file-filter = Libros, máscaras, bases de datos Scid y archivos PGN
opening-no-file = No se ha elegido ningún archivo
opening-uses = Usa: { $names }
opening-uses-none = No hay abierta ninguna base de datos del tipo «Aperturas para ...»
opening-depth = Profundidad máxima (plies)
opening-strict = Permitir solo las mejores jugadas
opening-opponent-best = El rival juega las mejores jugadas
opening-no-repeat = No repetir una línea
opening-only-flagged = Solo las líneas marcadas
opening-show-candidates = Mostrar las jugadas candidatas
opening-only-marked = Desde una máscara: solo las jugadas marcadas como «para entrenar» o en verde
opening-reset = Reiniciar las estadísticas
opening-reset-confirm = Pulse otra vez para confirmar
opening-reset-tip = Borra la puntuación de este repertorio
opening-start = Empezar
opening-cancel = Cancelar

opening-status-closed = No hay ninguna línea en el tablero
opening-status-building = Leyendo el repertorio...
opening-status-user-turn = Le toca jugar
opening-status-line-complete = Fin de la línea: el repertorio no tiene más jugadas aquí
opening-status-line-depth = Fin de la línea: se ha alcanzado la profundidad máxima
opening-status-exhausted = En esta sesión ya se han jugado todas las líneas que se podían sacar

opening-notice-busy = Termine antes la partida, el torneo o el entrenamiento en curso
opening-notice-no-repertoire = No hay abierta ninguna base de datos del tipo «Aperturas para ...»
opening-notice-no-source = Elija un archivo de repertorio (o use la base de datos actual)
opening-notice-source-unreadable = No se ha podido leer el archivo
opening-notice-source-upgrade = La base de datos está en el formato antiguo SI3: conviértala primero
opening-notice-source-corrupt = Los archivos de la base de datos están dañados o son de otra versión
opening-notice-source-unfinished = La base de datos tiene una operación sin terminar: ábrala como base de datos y repárela primero
opening-notice-book-unreadable = No se ha podido leer el libro
opening-notice-mask-unreadable = No se ha podido leer la máscara
opening-notice-empty-repertoire = El repertorio no tiene ninguna jugada para el bando que se entrena
opening-notice-one-side-empty = El repertorio solo tiene jugadas para un bando: se entrena ese
opening-notice-truncated = El repertorio se ha recortado por un límite (partidas o posiciones)
opening-notice-locked = El tablero está bloqueado mientras le toca jugar
opening-notice-timed-out = La petición tardó demasiado y se ha descartado
opening-notice-no-hint = No hay ninguna pista para esta posición
opening-notice-dubious = Esta jugada está en el repertorio, pero está marcada como dudosa
opening-notice-out-of-repertoire = Jugada fuera del repertorio
opening-notice-store-not-saved = No se ha podido guardar la puntuación
opening-notice-store-unreadable = La puntuación guardada era ilegible y se ha apartado
opening-notice-store-newer = La puntuación guardada es de una versión más reciente del programa y no se modificará
opening-notice-source-changed = La base de datos cambió o se cerró mientras se leía el repertorio

opening-session = Líneas { $lines } (perfectas { $perfect }), correctas { $good }, dudosas { $dubious }, fuera { $out }
opening-candidates = Repertorio: { $moves }
opening-report = Posiciones { $positions }, nunca jugadas { $never }, jugadas { $played }, pendientes { $due }, aprendidas { $learned } - correctas { $good }, dudosas { $dubious }, fuera { $out }
opening-hint-piece = Pista: mueva la pieza de { $square }

opening-hint = Pista
opening-hint-tip = Muestra qué pieza mover y después la jugada
opening-retry = Repetir la línea
opening-retry-tip = Vuelve a empezar la misma línea
opening-next = Línea siguiente
opening-next-tip = Saca otra línea (Intro al final de una línea)
opening-report-button = Informe
opening-report-tip = Muestra cuánto conoce del repertorio
opening-close = Cerrar
opening-close-tip = Termina el entrenamiento y recupera su partida

opening-notice-game-not-restored = No se ha podido recuperar su partida anterior: el editor contiene otra partida con cambios sin guardar y no hay ninguna ranura libre para conservarla
