# Engine management (spec M4-3): the Engines dialog, the editor, the UCI
# options, the remarks of the status bar and the Tools menu.

menu-tools = Herramientas
menu-tools-engines = Motores...
menu-tools-start-engine = Arrancar el motor { $number }
menu-tools-toggle-analysis = Activar o desactivar el análisis

action-start-engine = Arrancar el motor
action-manage-engines = Motores
action-toggle-engine-analysis = Activar o desactivar el análisis del motor

# ---- the Engines dialog ----
engines-title = Motores
engines-col-name = Nombre
engines-col-key = Tecla
engines-col-type = Tipo
engines-col-elo = Elo
engines-col-last-used = Último uso
engines-empty = Todavía no hay motores. Añada uno o busque los motores instalados en este ordenador.
engines-btn-new = Nuevo
engines-btn-edit = Editar
engines-btn-copy = Copiar
engines-btn-delete = Borrar
engines-btn-up = Subir
engines-btn-down = Bajar
engines-btn-options = Opciones UCI...
engines-btn-start = Arrancar
engines-btn-stop = Parar
engines-btn-restart = Reiniciar
engines-btn-close = Cerrar
engines-btn-find = Buscar los motores instalados
engines-btn-import = Importar engines.dat de Scid...
engines-btn-dismiss = Descartar
engines-btn-add = Añadir
engines-btn-analysis-options = Opciones de análisis
engines-status-starting = arrancando...
engines-status-running = en marcha
engines-status-stopping = parando...
engines-status-failed = ha fallado
engines-finding = Buscando motores...
engines-found-title = Motores encontrados (pulse para añadirlos)
engines-found-note = Al añadir un motor se ejecuta su programa una vez para identificarlo.
engines-found-none = No se ha encontrado ningún motor conocido.
engines-probing = Comprobando { $count ->
    [one] un motor
   *[other] { $count } motores
}...
engines-many-running = Hay { $count } motores en marcha; esto consume mucha CPU.
engines-delete-title = Confirmar el borrado
engines-delete-message = ¿Borrar el motor { $name } ({ $command })?
engines-issues-title = Observaciones sobre la lista de motores
engines-issue-field-reset = Entrada { $entry }: el campo { $field } se ha restablecido.
engines-issue-entry-dropped = La entrada { $entry } se ha descartado.
engines-issue-not-a-table = El elemento { $entry } del archivo no es un motor y se ha omitido.
engines-issue-duplicate-hotkey = La entrada { $entry } ha perdido su tecla: otro motor ya la tenía.
engines-issue-too-many = Solo se han leído los primeros { $limit } motores.
engines-import-summary = Importados { $added }; omitidos { $duplicates } que ya estaban en la lista y { $invalid } inservibles.
engines-import-incomplete = El archivo está truncado o tiene una parte que no se ha podido leer.
engines-import-relative = { $engine }: la orden o la carpeta son relativas a la carpeta de Scid; compruébelas.
engines-import-args = { $engine }: no se han podido separar los argumentos con exactitud; compruébelos.

# ---- analysis preferences ----
analysis-pref-title = Opciones de análisis
analysis-pref-log-size = Tamaño del registro (líneas, 0 = desactivado)
analysis-pref-max-ply = Ply máximo (0 = sin límite)
analysis-pref-add-name = Añadir el nombre del motor a los comentarios
analysis-pref-low-priority = Prioridad baja de CPU
analysis-pref-wrap-pv = Ajustar las líneas largas
analysis-pref-show-info = Mostrar información adicional

# ---- the editor ----
engines-edit-title-new = Nuevo motor
engines-edit-title = Editar el motor
engines-field-name = Nombre
engines-field-command = Orden
engines-field-args = Parámetros
engines-field-dir = Carpeta
engines-field-url = Página web
engines-field-elo = Elo
engines-field-protocol = Protocolo
engines-field-key = Tecla
engines-required = Los campos en negrita son obligatorios; los demás son opcionales.
engines-browse = Examinar...
engines-protocol-uci = UCI
engines-protocol-xboard = XBoard
engines-key-none = Ninguna
engines-btn-test = Probar el motor
engines-btn-test-tip = Ejecuta el programa para leer su nombre y sus opciones.
engines-btn-detect-tip = Ejecuta el programa para averiguar qué protocolo habla.
engines-btn-detect = Detectar el protocolo
engines-btn-use-detected = Usarlo
engines-btn-save = Guardar
engines-test-running = Probando...
engines-test-ok = Correcto: { $name } ({ $protocol }, { $options } opciones)
engines-test-failed = La prueba ha fallado: { $reason }
engines-detect-running = Detectando...
engines-detect-found = El motor habla { $protocol }.
engines-detect-failed = La detección ha fallado: { $reason }
engines-warning-command-not-found = No se ha encontrado la orden en este ordenador.
engines-warning-not-executable = El archivo no se puede ejecutar.
engines-warning-working-dir-missing = La carpeta no existe.
engines-pick-command-title = Elija el programa del motor
engines-pick-dat-title = Elija el engines.dat de Scid
engines-filter-exe = Programas
engines-filter-dat = Listas de motores (engines.dat)

engines-error-empty-name = El nombre no puede estar vacío.
engines-error-empty-command = La orden no puede estar vacía.
engines-error-elo-range = El Elo debe estar entre 0 y 4000.
engines-error-elo-number = El Elo debe ser un número.
engines-error-path-not-utf8 = La ruta tiene caracteres que no se pueden almacenar.
engines-error-too-long = Un campo es demasiado largo.
engines-error-args-quote = Los parámetros tienen una comilla sin cerrar.

# ---- the UCI options ----
engines-options-title = Opciones UCI: { $name }
engines-options-probing = Arrancando el motor para leer sus opciones...
engines-options-failed = No se ha podido arrancar el motor: { $reason }
engines-options-not-uci = Solo los motores UCI tienen opciones.
engines-options-none = El motor no tiene opciones.
engines-options-default = por defecto: { $default }
engines-options-reset = Restaurar los valores por defecto
engines-options-save = Guardar
engines-options-button-hint = Los botones solo actúan mientras el motor está en marcha.
engines-option-multipv = Número de líneas (MultiPV)
engines-option-hash = Memoria de la tabla hash (MB)
engines-option-ownbook = Usar el libro propio del motor
engines-option-bookfile = Archivo del libro
engines-option-limitstrength = Limitar la fuerza
engines-option-error-range = El valor debe estar entre { $min } y { $max }.
engines-option-error-not-in-list = El valor no es ninguna de las opciones.
engines-option-error-wrong-type = El valor es de un tipo equivocado.
engines-option-error-control = El texto no puede tener saltos de línea.
engines-option-error-other = El valor no se acepta.

# ---- failures and remarks (the keys come from the application) ----
engines-failure-exit-code = código de salida { $code }
engines-failure-stderr = El motor ha dicho: { $text }
engines-failure-cannot-start = No se ha podido arrancar el programa{ $detail }.
engines-failure-exited-early = El motor ha terminado antes de estar listo{ $detail }.
engines-failure-crashed = El motor ha terminado por su cuenta{ $detail }.
engines-failure-timeout = El motor no ha respondido a tiempo{ $detail }.
engines-failure-stop-timeout = El motor ha ignorado la petición de parada y se ha terminado{ $detail }.
engines-failure-not-an-engine = El archivo no es un motor, o no habla ni UCI ni XBoard{ $detail }.
engines-failure-io = Ha fallado la comunicación con el motor{ $detail }.
engines-failure-closed = El motor ya estaba cerrado{ $detail }.
engines-failure-other = El motor ha fallado{ $detail }.
engines-notice-with-name = { $name }: { $text }
engines-notice-file-unreadable = No se ha podido leer la lista de motores; se ha conservado una copia del archivo.
engines-notice-newer-version = La lista de motores la escribió una versión más reciente de MyChess.
engines-notice-file-fixed = La lista de motores tenía { $count ->
    [one] un problema
   *[other] { $count } problemas
} que { $count ->
    [one] se ha corregido
   *[other] se han corregido
}.
engines-notice-save-failed = No se ha podido guardar la lista de motores.
engines-notice-no-engine-on-key = Ningún motor tiene la tecla { $key }.
engines-notice-no-engine-running = No hay ningún motor en marcha.
engines-notice-list-full = La lista de motores está llena.
engines-notice-not-found = El motor no está en la lista.
engines-notice-entry-invalid = El motor no se puede almacenar tal como está.
engines-notice-restart-to-apply = Reinicie el motor para aplicar el cambio.
engines-notice-many-running = Hay { $count } motores en marcha.
engines-notice-command-refused = El motor ha rechazado la orden.
engines-notice-imported = Importados: { $added ->
    [one] un motor
   *[other] { $added } motores
}; omitidos { $duplicates ->
    [one] un duplicado
   *[other] { $duplicates } duplicados
} y { $invalid ->
    [one] uno inservible
   *[other] { $invalid } inservibles
}.
engines-notice-nothing-to-import = El archivo no tiene ningún motor que importar.
