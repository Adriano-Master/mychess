prompt-replace-title = ¿Sustituir la jugada?
prompt-replace-body = Aquí ya existe una jugada. Elija qué hacer con la suya. “Sustituir la jugada” descarta todas las jugadas siguientes.
prompt-replace-replace = Sustituir la jugada
prompt-replace-new-main = Nueva línea principal
prompt-replace-add-variation = Añadir variante
prompt-replace-try = Probar la variante
prompt-promotion-title = Promocionar a
prompt-strip-title = Confirmar la eliminación
prompt-strip-comments = { $count ->
    [one] ¿Quitar 1 comentario de esta partida?
   *[other] ¿Quitar { $count } comentarios de esta partida?
}
prompt-strip-variations = { $count ->
    [one] ¿Quitar 1 variante de esta partida?
   *[other] ¿Quitar { $count } variantes de esta partida?
}
prompt-truncate-after = { $count ->
    [one] ¿Quitar 1 jugada después de esta posición?
   *[other] ¿Quitar { $count } jugadas después de esta posición?
}
prompt-truncate-from = { $count ->
    [one] ¿Quitar esta jugada?
   *[other] ¿Quitar esta jugada y las que vienen después ({ $count } jugadas en total)?
}
prompt-truncate-before = { $count ->
    [one] ¿Quitar 1 jugada antes de esta posición? La partida empezará aquí.
   *[other] ¿Quitar { $count } jugadas antes de esta posición? La partida empezará aquí.
}
prompt-strip-other = ¿Quitar { $count } elementos de esta partida?
prompt-confirm-remove = Quitar
goto-move-title = Ir a la jugada número
goto-move-prompt = Número de jugada (añada ... o b para las negras)
goto-move-placeholder = p. ej. 12
goto-move-invalid = Escriba un número de jugada mayor que cero.
paste-pgn-title = Pegar PGN
paste-pgn-import = Importar
paste-pgn-current = Insertar la partida actual
paste-pgn-placeholder = Pegue aquí el texto PGN
paste-pgn-errors = { $count ->
    [one] 1 problema encontrado
   *[other] { $count } problemas encontrados
}
import-issue-nothing-to-import = No hay ninguna jugada ni resultado en el texto.
import-issue-text-outside-games = Se omitió texto que no pertenece a ninguna partida ({ $bytes } bytes).
import-issue-truncated = La lectura se detuvo después de { $games } partidas: se alcanzó un límite.
import-position-line = Línea { $line }: { $message }
import-position-column = Línea { $line }, columna { $column }: { $message }
pgn-diag-bad-tag = No se pudo leer una línea de cabecera
pgn-diag-tag-too-long = El valor de una cabecera es demasiado largo y se cortó
pgn-diag-rating-too-large = Un Elo es demasiado grande y se ignoró
pgn-diag-invalid-fen = El FEN de la partida no es válido
pgn-diag-illegal-castling = Los derechos de enroque del FEN no son posibles
pgn-diag-castling-reinterpreted = Los derechos de enroque del FEN se reinterpretaron
pgn-diag-illegal-move = Jugada ilegal
pgn-diag-ambiguous-move = Jugada ambigua
pgn-diag-invalid-move = Jugada ilegible
pgn-diag-too-many-nodes = La partida tiene demasiadas jugadas
pgn-diag-too-many-tags = La partida tiene demasiadas etiquetas de cabecera
pgn-diag-duplicate-variation = Una variante repite una jugada que ya existe
pgn-diag-invalid-nag-symbol = Símbolo de anotación desconocido
pgn-diag-nag-out-of-range = Número de anotación fuera de rango
pgn-diag-nag-without-move = Una anotación viene antes de cualquier jugada
pgn-diag-variation-before-first-move = Una variante viene antes de la primera jugada
pgn-diag-unbalanced-close-paren = Un paréntesis de cierre no tiene uno de apertura
pgn-diag-unclosed-variation = Una variante nunca se cerró
pgn-diag-stray-close-brace = Una llave de cierre no tiene una de apertura
pgn-diag-unterminated-comment = Un comentario nunca se cerró
pgn-diag-comment-truncated = Un comentario es demasiado largo y se cortó
pgn-diag-missing-result = La partida no tiene resultado
pgn-diag-unexpected-token = Texto inesperado en las jugadas
pgn-diag-result-mismatch = El resultado de la cabecera y el de las jugadas no coinciden
pgn-diag-invalid-text-in-header = Texto no válido en una cabecera
pgn-diag-header-only-at-eof = El texto termina después de una cabecera, sin jugadas
pgn-diag-junk-between-games = Se omitió texto que había entre partidas
pgn-diag-encoding-fallback = La codificación del texto se adivinó
pgn-diag-chess960-detected = La partida es de Chess960
pgn-diag-unsupported-variant = Esta modalidad de ajedrez no es compatible
pgn-diag-game-too-large = La partida es demasiado grande
pgn-diag-too-many-diagnostics = Hay demasiadas observaciones; el resto no se muestra
pgn-diag-unknown = Observación desconocida sobre el texto
chooser-title = Elegir una partida
chooser-filter-placeholder = Filtrar por jugador, evento o resultado
chooser-count = { $shown } de { $total } partidas
chooser-open = Abrir
variations-title = Variantes
action-clear = Limpiar
prompt-dont-ask-again = No volver a preguntar

chess960-title = Nueva partida Chess960
chess960-prompt = Número de la posición inicial (de 0 a 959; la 518 es la disposición estándar):
chess960-placeholder = de 0 a 959
chess960-random = Al azar
chess960-start-play = Empezar y jugar contra el motor...
chess960-start = Empezar la partida
chess960-invalid = Escriba un número de 0 a 959.
chess960-hint = Para jugar contra un motor use el segundo botón, o después Jugar > Jugar contra el motor... (desde la posición actual).
