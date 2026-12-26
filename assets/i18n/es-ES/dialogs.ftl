dialog-ok = Aceptar
dialog-cancel = Cancelar
about-title = Acerca de MyChess
about-version = Versión { $version }
about-license = Distribuido bajo la Licencia Pública General de GNU, versión 3 o posterior.
about-credits = Piezas de ajedrez de Colin M.L. Burnett (GPL-2.0-or-later). Tipografía de la interfaz: Noto Sans (SIL Open Font License 1.1).
about-description = Un programa de base de datos y análisis de ajedrez, inspirado en Scid vs PC.
dialog-discard-title = Cambios sin guardar
dialog-discard-message = La partida se ha modificado. ¿Quiere guardar los cambios?
dialog-discard-save = Guardar
dialog-discard-dont-save = No guardar
dialog-overwrite-title = Reemplazar el archivo
dialog-overwrite-message = { $name } contiene { $games ->
    [one] una partida
   *[other] { $games } partidas
}. ¿Reemplazarlas todas por esta partida?
dialog-overwrite-yes = Reemplazar
file-dialog-open-pgn = Abrir un archivo PGN
file-dialog-open-base = Abrir una base de datos o un archivo PGN
file-dialog-save-pgn = Guardar la partida como PGN
file-dialog-append-pgn = Añadir la partida a un archivo PGN
file-dialog-open-eco = Abrir un archivo ECO
file-filter-pgn = Archivos PGN
file-filter-eco = Archivos ECO
file-dialog-open-mask = Abrir un archivo de máscara
file-dialog-save-mask = Guardar el archivo de máscara
file-filter-mask = Archivos de máscara
file-filter-all = Todos los archivos
dialog-overwrite-partial = { $name } solo se leyó en parte; al reemplazarlo se borra el resto. ¿Reemplazarlo?
dialog-overwrite-existing = { $name } ya existe. ¿Reemplazarlo?
dialog-copy-title = Copiar partidas
dialog-copy-message = ¿Copiar { $count ->
    [one] una partida
   *[other] { $count } partidas
} de { $from } a { $to }?
dialog-copy-selected-message = ¿Copiar { $count ->
    [one] la partida seleccionada
   *[other] las { $count } partidas seleccionadas
} de { $from } a { $to }?
dialog-copy-yes = Copiar
file-dialog-import-pgn = Importar archivos PGN
file-dialog-new-base = Nombre de la nueva base de datos
file-filter-base = Bases de datos Scid

# Import of PGN files (spec M3-8). Scid: `importPgnFile`, "Importing PGN file".
file-import-title = Importando archivos PGN
file-import-target-existing = Base de datos: { $name }
file-import-target-new = Nueva base de datos: { $name }
file-import-files = Archivos ({ $count })
file-import-files-more = ... y { $count } más
file-import-progress = Archivo { $file } de { $total } - { $games } partidas guardadas - { $percent }%
file-import-stop = Parar
file-import-close = Cerrar
file-import-summary = Partidas encontradas: { $read }. Importadas: { $added }. No importadas: { $skipped }. Avisos: { $warnings }.
file-import-interrupted = Interrumpido: las partidas ya leídas se han guardado.
file-import-nothing = No se ha guardado ninguna partida.
file-import-removed = La nueva base de datos no se ha conservado porque no se guardó ninguna partida.
file-import-error = La importación terminó antes de tiempo: { $reason }
file-import-file-error = Error al abrir { $file }: { $reason }
file-import-line = { $file }, partida { $game }, línea { $line }: { $text }
file-import-line-game = { $file }, partida { $game }: { $text }
file-import-line-file = { $file }: { $text }
file-import-more = ... y { $count } avisos más que no se muestran.
file-import-opened = Se ha abierto la nueva base de datos.
file-import-kept = La nueva base de datos { $name } se ha conservado, pero no se ha abierto.
file-import-notice-imported = { $count ->
    [one] Una partida importada
   *[other] { $count } partidas importadas
}
file-import-notice-interrupted = { $count ->
    [one] Importación interrumpida: se guardó una partida
   *[other] Importación interrumpida: se guardaron { $count } partidas
}
file-import-notice-failed = { $count ->
    [one] La importación terminó con un error tras una partida: { $reason }
   *[other] La importación terminó con un error tras { $count } partidas: { $reason }
}
file-import-notice-nothing = No se ha encontrado ninguna partida en el archivo
file-import-notice-tag-truncated = Se ha acortado el valor de una etiqueta de más de 255 bytes
file-import-notice-extra-tags = Más de 40 etiquetas adicionales: las demás se han descartado
file-import-notice-empty-tag = Se ha descartado una etiqueta con el nombre vacío
file-import-notice-tag-name = Se ha descartado un nombre de etiqueta de más de 240 bytes
file-import-notice-name-truncated = Se ha acortado un nombre de más de 255 bytes
file-import-notice-flag = Una letra de ScidFlags no es una marca
file-import-notice-no-games = El archivo no tiene partidas
file-import-notice-tag-dropped = Se ha descartado una etiqueta porque el registro no la admite
file-import-notice-other = La partida se ha reparado
file-import-skip-too-large = La partida es demasiado grande para la base de datos y se ha omitido
file-import-skip-variant = La partida es de una variante no admitida y se ha omitido
file-import-skip-game-too-large = La partida supera el límite de tamaño y se ha omitido
file-import-skip-unencodable = La partida no se puede guardar y se ha omitido
file-import-skip-other = La partida se ha omitido
file-import-stop-read = No se ha podido seguir leyendo el archivo

# Export of games (spec M3-9). Scid: `exportGames`, "Export games".
export-games-title = Exportar partidas
export-games-what = Qué exportar
export-games-scope-all = Todas las partidas de la base de datos ({ $count })
export-games-scope-filter = Las partidas del filtro ({ $count })
export-games-scope-selection = Las partidas seleccionadas ({ $count })
export-games-scope-current = La partida actual
export-games-comments = Incluir los comentarios
export-games-variations = Incluir las variantes
export-games-marks = Incluir comandos como [%eval] y [%clk]
export-games-only-tactics = Solo las partidas con la marca de Tácticas (T)
export-games-append = Añadir al final del archivo
export-games-choose = Elegir el destino...
export-games-cancel = Cancelar
export-games-picking = Esperando el nombre del archivo...
export-games-stop = Parar
export-games-close = Cerrar
export-games-progress = { $done } de { $total } partidas - { $percent }%
export-games-destination = Archivo: { $name }
export-games-summary = Partidas exportadas: { $written }. Excluidas por no tener la marca T: { $excluded }. No exportadas: { $skipped }.
export-games-appended = Las partidas se han añadido al final del archivo existente.
export-games-stopped = Interrumpido.
export-games-error = La exportación ha fallado: { $reason }
export-games-line = Partida { $game }: { $text }
export-games-more = ... y { $count } partidas más que no se enumeran.
export-games-skip-unreadable = La partida no se ha podido leer de la base de datos
export-games-skip-unwritable = La partida no se ha podido escribir como PGN
export-games-notice-exported = { $count ->
    [one] Una partida exportada a { $name }
   *[other] { $count } partidas exportadas a { $name }
}
export-games-notice-skips = { $count ->
    [one] Una partida exportada a { $name }; { $skipped ->
        [one] una sin exportar
       *[other] { $skipped } sin exportar
    }
   *[other] { $count } partidas exportadas a { $name }; { $skipped ->
        [one] una sin exportar
       *[other] { $skipped } sin exportar
    }
}
export-games-notice-all-skipped = { $skipped ->
    [one] La partida no se ha podido exportar: el archivo no se ha modificado
   *[other] Ninguna de las { $skipped } partidas se ha podido exportar: el archivo no se ha modificado
}
export-games-notice-stopped = Exportación interrumpida: el archivo no se ha escrito
export-games-notice-stopped-appended = { $count ->
    [one] Exportación interrumpida: ya se había añadido una partida al archivo
   *[other] Exportación interrumpida: ya se habían añadido { $count } partidas al archivo
}
export-games-notice-nothing = No hay ninguna partida que exportar: no se ha escrito nada

dialog-layout-overwrite-title = Reemplazar la disposición
dialog-layout-overwrite-message = { $name } ya contiene una disposición. ¿Reemplazarla?
dialog-layout-overwrite-yes = Reemplazar
