# Sounds and move announcement (spec M8-11)
menu-view-sounds = Sons...
sound-title = Sons
sound-enabled = Jouer les sons
sound-volume = Volume
sound-on-new = Son à chaque nouveau coup
sound-on-forward = Son en avançant
sound-on-back = Son en reculant
sound-tick-only = Même tic pour tous les coups
sound-announce = Annoncer le coup (nécessite les fichiers de mots dans le dossier)
sound-folder = Dossier des sons
sound-folder-builtin = Sons intégrés uniquement
sound-folder-choose = Choisir...
sound-folder-remove = Enlever
sound-folder-none = Aucun dossier : les sons intégrés sont utilisés.
sound-folder-loading = Lecture du dossier...
sound-folder-found = { $found ->
    [one] 1 fichier son trouvé
   *[other] { $found } fichiers son trouvés
}
sound-folder-skipped = { $skipped ->
    [one] 1 fichier ignoré (ce n'est pas un WAV valide)
   *[other] { $skipped } fichiers ignorés (ce ne sont pas des WAV valides)
}
sound-folder-failed = Le dossier n'a pas pu être lu.
sound-folder-help = Fichiers comme dans Scid : King.wav, Knight.wav, a.wav à h.wav, 1.wav à 8.wav, x.wav, Check.wav, Mate.wav, Promote.wav, CastleK.wav, CastleQ.wav, Back.wav, move.wav, start.wav, end.wav.
sound-last = Dernière annonce : { $text }
sound-test = Tester
sound-close = Fermer
sound-pack = Jeu de sons
sound-pack-default = Par défaut (synthétisé)
sound-pack-user = { $name } (utilisateur)
sound-pack-author = Auteur : { $author }
sound-pack-license = Licence : { $license }
sound-pack-covered = { $count ->
    [one] 1 son sur { $total } ; les autres utilisent le son par défaut
   *[other] { $count } sons sur { $total } ; les autres utilisent le son par défaut
}
sound-pack-complete = Les { $total } sons sont présents dans le jeu
sound-pack-loading = Chargement...
sound-pack-error-missing = Le jeu de sons est introuvable.
sound-pack-error-invalid = Le nom du jeu de sons n'est pas valide.
sound-pack-error-io = Le jeu de sons n'a pas pu être lu.
sound-pack-error = Le jeu de sons n'a pas pu être chargé.
sound-pack-warnings = { $count ->
    [one] 1 remarque sur ce jeu (les sons concernés utilisent le son par défaut)
   *[other] { $count } remarques sur ce jeu (les sons concernés utilisent le son par défaut)
}
sound-packs-ignored = { $count ->
    [one] 1 élément du dossier des sons a été ignoré
   *[other] { $count } éléments du dossier des sons ont été ignorés
}
sound-open-folder = Ouvrir le dossier des sons
sound-user-folder-hint = Copiez les jeux de sons (un dossier chacun) dans ce dossier :
sound-advanced = Avancé
