# Export of documents and board images (spec M7-4, slice b).
# The application layer names these keys; the labels of the dialog belong to
# slice c.

export-options = Opciones de exportación
export-format-label = Formato
export-format-pgn = PGN
export-format-html = HTML
export-format-viewer = HTML con visor
export-format-latex = LaTeX
export-format-epd = Posiciones (EPD)
export-format-list = Lista de partidas (texto)
export-format-csv = Lista de partidas (CSV)

export-html-comments = Comentarios
export-html-variations = Variantes
export-html-symbols = Símbolos para las anotaciones (! ?) en lugar de números (NAG)
export-html-diagram-size = Tamaño del diagrama (píxeles, 0 para ninguno)
export-viewer-per-file = Partidas por archivo
export-viewer-include-pgn = Escribir también el archivo PGN
export-viewer-open-after = Abrir en el navegador al terminar
export-latex-comments = Comentarios
export-latex-variations = Variantes
export-latex-flip = Tablero visto desde las negras
export-latex-null-moves = Escribir las jugadas nulas como comentarios
export-epd-dedupe = Escribir cada posición una sola vez
export-epd-final-position = Usar la posición final de cada partida
export-epd-counters = Incluir los contadores de jugadas (hmvc, fmvn)
export-epd-id = Incluir un id con los jugadores y el evento
export-epd-game-number = Incluir el número de la partida (c0)
export-list-format = Formato
export-list-legend = w Blancas, b Negras, W Elo de las blancas, B Elo de las negras, m Jugadas, r Resultado, g Número, d Fecha, c País, e Evento, s Lugar, f Número en el filtro, C Comentarios, y Año, n Ronda, F Material final, S Empieza desde una posición, D Borrada, o ECO, O Apertura, V Variantes
export-list-default = Predeterminado
export-list-preview = Vista previa
export-csv-header = Fila de encabezado
export-csv-separator = Separador
export-csv-separator-comma = Coma
export-csv-separator-semicolon = Punto y coma
export-csv-bom = Marca de orden de bytes (para hojas de cálculo)
export-template-title = Plantilla del documento
export-template-start = Texto al principio del archivo
export-template-end = Texto al final del archivo
export-template-reset = Restaurar los valores predeterminados
export-template-close = Cerrar
export-template-title-html = Texto del documento HTML
export-template-title-latex = Texto del documento LaTeX
export-template-too-long = El texto puede tener como máximo { $kib } KiB; el último cambio se rechazó.

export-confirm-replace = { $count ->
    [one] El archivo { $files } ya existe. ¿Reemplazarlo?
   *[other] Estos archivos ya existen: { $files }. ¿Reemplazarlos?
}
export-confirm-and-more = y { $count } más
export-confirm-append = Las partidas se añadirán a { $files }. Las líneas finales del archivo se sustituyen por las partidas nuevas y el texto final. ¿Continuar?

export-image-title = Exportar la posición como imagen
export-image-format = Formato
export-image-size = Tamaño (píxeles)
export-image-coordinates = Coordenadas
export-image-flip = Girado
export-image-last-move = Resaltar la última jugada
export-image-marks = Flechas y marcas
export-image-transparent = Fondo transparente
export-image-margin = Margen (píxeles)
export-image-preview = Vista previa
export-image-save = Guardar...

export-notice-viewer = { $volumes ->
    [one] { $count } partidas exportadas a { $name }
   *[other] { $count } partidas exportadas a { $volumes } archivos, empezando por { $name }
}
export-notice-epd = { $repeated ->
    [0] { $count } posiciones exportadas a { $name }
   *[other] { $count } posiciones exportadas a { $name } ({ $repeated } repetidas omitidas)
}
export-notice-image-saved = Imagen guardada en { $name }
export-notice-open-failed = El sistema no pudo abrir el archivo exportado

export-err-no-marker = El archivo no tiene una línea final antes de la cual añadir las partidas (</body> o \end{"{"}document{"}"}): no se modificó
export-err-not-utf8 = El archivo no es texto UTF-8, así que no se le pueden añadir partidas: no se modificó
export-err-empty-format = El formato de la lista de partidas no tiene ningún campo conocido
export-err-options = Una opción está fuera de su intervalo
export-err-assets = Los dibujos de las piezas no están disponibles
export-err-image-size = El tamaño o el margen de la imagen está fuera del intervalo permitido
export-err-image-piece = Falta el dibujo de una pieza o no es un SVG utilizable
export-err-image-font = Falta la fuente de las coordenadas o no es válida
export-err-image-render = No se pudo dibujar la imagen
export-err-image-protected = Ese archivo es una de las bases de datos abiertas y no se puede sobrescribir
export-err-internal = La exportación falló de forma inesperada

export-csv-col-number = Número
export-csv-col-filter-number = Número en el filtro
export-csv-col-white = Blancas
export-csv-col-black = Negras
export-csv-col-white-elo = Elo de las blancas
export-csv-col-black-elo = Elo de las negras
export-csv-col-result = Resultado
export-csv-col-date = Fecha
export-csv-col-year = Año
export-csv-col-event = Evento
export-csv-col-site = Lugar
export-csv-col-round = Ronda
export-csv-col-eco = ECO
export-csv-col-moves = Jugadas
export-csv-col-flags = Marcas

# The dialogs (slice c, M7-4c).
menu-file-export-image = Exportar la posición como imagen...
menu-file-export-template-html = Texto del documento HTML...
menu-file-export-template-latex = Texto del documento LaTeX...
file-dialog-export-doc = Exportar partidas
file-dialog-export-append = Añadir las partidas a un archivo
file-dialog-export-image = Guardar la imagen del tablero
export-image-format-png = Imagen PNG
export-image-format-svg = Imagen SVG
export-ui-format-title = Formato del archivo
export-ui-diagram-none = ninguno
export-ui-per-file-hint = Partidas en cada archivo del visor
export-ui-list-hint = Letras que representan los campos de cada línea
export-ui-confirm-title = El archivo ya existe
export-ui-replace = Reemplazar
export-ui-add = Añadir las partidas
export-ui-needs-assets = Los dibujos de las piezas todavía no están listos; los diagramas y el visor pueden fallar
export-ui-sep-hint = Separador de campos
export-report-repeated = Posiciones repetidas omitidas: { $count }
export-report-not-selected = Partidas sin ninguna posición que dar: { $count }
export-report-volumes = Archivos escritos: { $count }
export-image-close = Cerrar
export-image-picking = Esperando el nombre del archivo...
export-image-saving = Escribiendo la imagen...
export-image-no-preview = No se pudo hacer la vista previa
export-image-margin-none = ninguno
export-image-confirm = ¿Reemplazar el archivo { $name }?
