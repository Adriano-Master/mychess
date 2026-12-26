# Start-up (spec M9-4): the welcome, the tip of the day and the start-up notices.

menu-help-tip = Sugerencia del día

start-welcome-title = Bienvenido a MyChess
start-welcome-intro = MyChess guarda sus archivos en una sola carpeta que usted puede ver y usar. Elija abajo el idioma de la interfaz; puede cambiarlo después en el menú Ver.
start-welcome-language = Idioma
start-welcome-folder = Su carpeta de MyChess: { $path }
start-welcome-subfolders = Engine contiene los motores de ajedrez, Databases sus colecciones de partidas y Books los libros de aperturas. El programa nunca borra ni sobrescribe nada de lo que hay ahí.
start-welcome-preparing = Preparando la carpeta...
start-welcome-no-folder = El programa no pudo encontrar su carpeta personal, así que la carpeta de MyChess no se creó. Todo lo demás funciona.
start-welcome-problem-file = Hay un archivo que lo impide, así que esta carpeta no se creó: { $path }
start-welcome-problem-create = No se pudo crear esta carpeta: { $path }
start-welcome-engine-found = Motor encontrado en la carpeta Engine: { $name }. Se añadirá a su lista de motores.
start-welcome-engine-none = Todavía no hay ningún motor en la carpeta Engine. Ponga ahí un programa de motor, o añada uno en Herramientas > Motores.
start-welcome-portable = Modo portátil: las preferencias y los datos se quedan junto al programa.
start-welcome-go = Empezar

start-show-tip = Mostrar una sugerencia al iniciar MyChess
start-tip-title = Sugerencia del día
start-tip-number = Sugerencia { $number } de { $total }
start-tip-previous = Anterior
start-tip-next = Siguiente
start-tip-close = Cerrar

start-notice-portable-not-writable = El modo portátil está desactivado: no se puede escribir en la carpeta que está junto al programa ({ $path }).
start-notice-portable-unavailable = El modo portátil está desactivado: se desconoce la carpeta del programa.
start-notice-no-home = Se desconoce la carpeta personal: la carpeta de MyChess no se creó.
start-notice-folder-problem = No se pudo preparar la carpeta de MyChess: { $path }
start-notice-seed-problem = No se pudieron copiar los archivos de ejemplo ({ $path }). El programa funciona sin ellos.

tip-1 = Pulse F1 en cualquier momento para abrir el manual por el capítulo que corresponde a lo que está haciendo.
tip-2 = Arrastre una partida de la lista de partidas hasta la pestaña de otra base de datos para copiarla allí.
tip-3 = Ctrl+Tab (Cmd+Tab en macOS) va a la siguiente base de datos abierta. Puede haber hasta ocho bases de datos y la Clipbase abiertas a la vez.
tip-4 = La Clipbase es una base de datos de borrador que siempre está abierta. Use Editar > Copiar la partida a la Clipbase para reunir en un solo sitio partidas de varias bases de datos.
tip-5 = La barra espaciadora activa y desactiva el análisis del motor principal, y F2, F3 y F4 inician los motores asignados a esas teclas.
tip-6 = Herramientas > Motores añade motores UCI y XBoard, busca los que están instalados en su ordenador e importa el archivo engines.dat de Scid.
tip-7 = Abra el panel Árbol de aperturas desde Ver > Paneles para ver cómo siguen desde la posición actual las partidas de su base de datos, y el panel Libros de aperturas para los libros Polyglot.
tip-8 = Jugar > Nueva partida Chess960 empieza desde cualquiera de las 960 posiciones iniciales, numeradas del 0 al 959. La número 518 es la habitual.
tip-9 = Ver > Tema abre una ventana donde elige el tema, el tablero, las piezas y el color de acento, con una vista previa en vivo.
tip-10 = Ctrl+F (Cmd+F en macOS) da la vuelta al tablero.

start-download-offer = { $name } { $version } no está instalado. Puede descargarlo ahora: { $archive } MB de descarga ({ $disk } MB en disco) desde { $host }. { $name } es software libre ({ $license }) de { $authors }. No se descarga nada si no pulsa el botón, y el archivo se comprueba con un SHA-256 fijo antes de usarse. MyChess funciona sin él y puede usar cualquier otro motor.
start-download-button = Descargar { $name }
start-download-progress = Descargando { $name }: { $done } de { $total } MB
start-download-progress-unknown = Descargando { $name }: { $done } MB
start-download-verifying = Comprobando e instalando { $name }...
start-download-cancel = Cancelar
start-download-done = { $name } se instaló y se está añadiendo a sus motores.
start-download-failed = La descarga no funcionó: { $reason } Puede intentarlo de nuevo o añadir un motor en Herramientas > Motores.

engine-download-error-unsupported = No se ofrece ningún motor para este sistema.
engine-download-error-network = La conexión falló o se interrumpió.
engine-download-error-status = El servidor rechazó la solicitud.
engine-download-error-cancelled = Se canceló la descarga.
engine-download-error-mismatch = El archivo no coincidía con la suma de comprobación esperada; se borró y no se usó.
engine-download-error-corrupt = El archivo descargado está dañado.
engine-download-error-io = No se pudo guardar el archivo en su carpeta MyChess.

start-notice-engine-installed = Motor instalado: { $path }
start-notice-engine-download-failed = No se pudo descargar el motor. El programa funciona sin él.
