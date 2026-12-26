# Merge a game into the current one (spec M7-6, slice c).

menu-edit-merge-game = Fusionar con la partida actual...
action-merge-game = Fusionar la partida seleccionada con la partida actual
merge-button = Fusionar
merge-action = Fusionar con la partida actual...
merge-games = Fusionar partidas

merge-title = Vista previa de la fusión
merge-title-batch = Fusionar partidas
merge-source-label = Partida que se va a fusionar
merge-up-to = Hasta la jugada (de la partida fusionada)
merge-all = Todos
merge-note-extends = La posición coincide con el final de la partida: las jugadas se añadirán a la línea principal.
merge-legend = Las jugadas que añade la fusión aparecen resaltadas.
merge-preview-label = Partida después de la fusión
merge-ok = Fusionar
merge-cancel = Cancelar

# The description put in a comment before the first merged move.
merge-comment-line = { $white } -- { $black } { $result }
merge-comment-moves = { $count ->
    [one] ({ $count } jugada)
   *[other] ({ $count } jugadas)
}
merge-comment-event = { $event }, { $year }

merge-batch-confirm = ¿Fusionar { $count ->
    [one] una partida
   *[other] { $count } partidas
} con la partida actual?
merge-batch-summary = { $merged } para fusionar, { $skipped } omitidas
merge-batch-skip-no-match = { $count } sin posición coincidente
merge-batch-skip-nothing = { $count } que terminan en la posición coincidente
merge-batch-skip-same = { $count } es la partida actual
merge-batch-skip-unreadable = { $count } que no se pudieron leer
merge-batch-done = Fusión terminada: { $merged } fusionadas, { $skipped } omitidas

merge-err-unable = No se puede fusionar la partida seleccionada: { $reason }
merge-err-no-game = No hay ninguna partida seleccionada
merge-err-closed = La base de datos seleccionada no está abierta.
merge-err-number = El número de partida no es válido.
merge-err-self = Una partida no puede fusionarse consigo misma.
merge-err-empty = La partida actual no tiene jugadas.
merge-err-decode = Error al descodificar la partida.
merge-err-nomatch = No se encontró ninguna posición coincidente.
merge-err-nothing = La partida que se va a fusionar no tiene jugadas después de la posición coincidente.
merge-err-failed = No se pudo añadir una jugada de la partida.
merge-err-trial = No disponible en el modo de prueba.
merge-err-batch-limit = Demasiadas partidas para fusionar a la vez.
