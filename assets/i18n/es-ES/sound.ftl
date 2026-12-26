# Sounds and move announcement (spec M8-11)
menu-view-sounds = Sonidos...
sound-title = Sonidos
sound-enabled = Reproducir sonidos
sound-volume = Volumen
sound-on-new = Sonido en cada jugada nueva
sound-on-forward = Sonido al avanzar
sound-on-back = Sonido al retroceder
sound-tick-only = El mismo clic para todas las jugadas
sound-announce = Decir la jugada (necesita archivos de palabras en la carpeta)
sound-folder = Carpeta de sonidos
sound-folder-builtin = Solo los sonidos incorporados
sound-folder-choose = Elegir...
sound-folder-remove = Quitar
sound-folder-none = Sin carpeta: se usan los sonidos incorporados.
sound-folder-loading = Leyendo la carpeta...
sound-folder-found = { $found ->
    [one] 1 archivo de sonido encontrado
   *[other] { $found } archivos de sonido encontrados
}
sound-folder-skipped = { $skipped ->
    [one] 1 archivo ignorado (no es un WAV válido)
   *[other] { $skipped } archivos ignorados (no son WAV válidos)
}
sound-folder-failed = No se pudo leer la carpeta.
sound-folder-help = Archivos como en Scid: King.wav, Knight.wav, a.wav a h.wav, 1.wav a 8.wav, x.wav, Check.wav, Mate.wav, Promote.wav, CastleK.wav, CastleQ.wav, Back.wav, move.wav, start.wav, end.wav.
sound-last = Último anuncio: { $text }
sound-test = Probar
sound-close = Cerrar
sound-pack = Paquete de sonidos
sound-pack-default = Predeterminado (sintetizado)
sound-pack-user = { $name } (del usuario)
sound-pack-author = Autor: { $author }
sound-pack-license = Licencia: { $license }
sound-pack-covered = { $count ->
    [one] 1 de { $total } sonidos; el resto usa el sonido predeterminado
   *[other] { $count } de { $total } sonidos; el resto usa el sonido predeterminado
}
sound-pack-complete = Los { $total } sonidos están en el paquete
sound-pack-loading = Cargando...
sound-pack-error-missing = No se encontró el paquete de sonidos.
sound-pack-error-invalid = El nombre del paquete de sonidos no es válido.
sound-pack-error-io = No se pudo leer el paquete de sonidos.
sound-pack-error = No se pudo cargar el paquete de sonidos.
sound-pack-warnings = { $count ->
    [one] 1 observación sobre este paquete (los sonidos afectados usan el sonido predeterminado)
   *[other] { $count } observaciones sobre este paquete (los sonidos afectados usan el sonido predeterminado)
}
sound-packs-ignored = { $count ->
    [one] 1 elemento de la carpeta de sonidos se ignoró
   *[other] { $count } elementos de la carpeta de sonidos se ignoraron
}
sound-open-folder = Abrir la carpeta de sonidos
sound-user-folder-hint = Copie los paquetes de sonidos (una carpeta cada uno) en esta carpeta:
sound-advanced = Avanzado
