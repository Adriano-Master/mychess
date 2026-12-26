dialog-ok = OK
dialog-cancel = Annuler
about-title = À propos de MyChess
about-version = Version { $version }
about-license = Distribué sous la licence publique générale GNU, version 3 ou ultérieure.
about-credits = Pièces d'échecs de Colin M.L. Burnett (GPL-2.0-or-later). Police de l'interface : Noto Sans (SIL Open Font License 1.1).
about-description = Un programme de base de données et d'analyse d'échecs, inspiré de Scid vs PC.
dialog-discard-title = Modifications non enregistrées
dialog-discard-message = La partie a été modifiée. Voulez-vous enregistrer les modifications ?
dialog-discard-save = Enregistrer
dialog-discard-dont-save = Ne pas enregistrer
dialog-overwrite-title = Remplacer le fichier
dialog-overwrite-message = { $name } contient { $games ->
    [one] une partie
   *[other] { $games } parties
}. Les remplacer toutes par cette partie ?
dialog-overwrite-yes = Remplacer
file-dialog-open-pgn = Ouvrir un fichier PGN
file-dialog-open-base = Ouvrir une base ou un fichier PGN
file-dialog-save-pgn = Enregistrer la partie au format PGN
file-dialog-append-pgn = Ajouter la partie à un fichier PGN
file-dialog-open-eco = Ouvrir un fichier ECO
file-filter-pgn = Fichiers PGN
file-filter-eco = Fichiers ECO
file-dialog-open-mask = Ouvrir un fichier de masque
file-dialog-save-mask = Enregistrer le fichier de masque
file-filter-mask = Fichiers de masque
file-filter-all = Tous les fichiers
dialog-overwrite-partial = { $name } n'a été lu qu'en partie ; le remplacer efface le reste. Le remplacer ?
dialog-overwrite-existing = { $name } existe déjà. Le remplacer ?
dialog-copy-title = Copier des parties
dialog-copy-message = Copier { $count ->
    [one] une partie
   *[other] { $count } parties
} de { $from } vers { $to } ?
dialog-copy-selected-message = Copier { $count ->
    [one] la partie sélectionnée
   *[other] les { $count } parties sélectionnées
} de { $from } vers { $to } ?
dialog-copy-yes = Copier
file-dialog-import-pgn = Importer des fichiers PGN
file-dialog-new-base = Nom de la nouvelle base
file-filter-base = Bases Scid

# Import of PGN files (spec M3-8). Scid: `importPgnFile`, "Importing PGN file".
file-import-title = Importation de fichiers PGN
file-import-target-existing = Base : { $name }
file-import-target-new = Nouvelle base : { $name }
file-import-files = Fichiers ({ $count })
file-import-files-more = ... et { $count } de plus
file-import-progress = Fichier { $file } sur { $total } - { $games } parties enregistrées - { $percent } %
file-import-stop = Arrêter
file-import-close = Fermer
file-import-summary = Parties trouvées : { $read }. Importées : { $added }. Non importées : { $skipped }. Avertissements : { $warnings }.
file-import-interrupted = Interrompu : les parties déjà lues ont été enregistrées.
file-import-nothing = Aucune partie n'a été enregistrée.
file-import-removed = La nouvelle base n'a pas été conservée car aucune partie n'a été enregistrée.
file-import-error = L'importation s'est terminée prématurément : { $reason }
file-import-file-error = Erreur à l'ouverture de { $file } : { $reason }
file-import-line = { $file }, partie { $game }, ligne { $line } : { $text }
file-import-line-game = { $file }, partie { $game } : { $text }
file-import-line-file = { $file } : { $text }
file-import-more = ... et { $count } autres remarques qui ne sont pas affichées.
file-import-opened = La nouvelle base a été ouverte.
file-import-kept = La nouvelle base { $name } a été conservée mais pas ouverte.
file-import-notice-imported = { $count ->
    [one] Une partie importée
   *[other] { $count } parties importées
}
file-import-notice-interrupted = { $count ->
    [one] Importation interrompue : une partie a été enregistrée
   *[other] Importation interrompue : { $count } parties ont été enregistrées
}
file-import-notice-failed = { $count ->
    [one] L'importation s'est terminée par une erreur après une partie : { $reason }
   *[other] L'importation s'est terminée par une erreur après { $count } parties : { $reason }
}
file-import-notice-nothing = Aucune partie n'a été trouvée dans le fichier
file-import-notice-tag-truncated = La valeur d'un tag de plus de 255 octets a été raccourcie
file-import-notice-extra-tags = Plus de 40 tags supplémentaires : les autres ont été abandonnés
file-import-notice-empty-tag = Un tag au nom vide a été abandonné
file-import-notice-tag-name = Un nom de tag de plus de 240 octets a été abandonné
file-import-notice-name-truncated = Un nom de plus de 255 octets a été raccourci
file-import-notice-flag = Une lettre de ScidFlags n'est pas un drapeau
file-import-notice-no-games = Le fichier ne contient aucune partie
file-import-notice-tag-dropped = Un tag a été abandonné car l'enregistrement ne peut pas le contenir
file-import-notice-other = La partie a été réparée
file-import-skip-too-large = La partie est trop grande pour la base et a été ignorée
file-import-skip-variant = La partie relève d'une variante non prise en charge et a été ignorée
file-import-skip-game-too-large = La partie dépasse la limite et a été ignorée
file-import-skip-unencodable = La partie ne peut pas être enregistrée et a été ignorée
file-import-skip-other = La partie a été ignorée
file-import-stop-read = Le fichier n'a pas pu être lu au-delà

# Export of games (spec M3-9). Scid: `exportGames`, "Export games".
export-games-title = Exporter des parties
export-games-what = Que faut-il exporter
export-games-scope-all = Toutes les parties de la base ({ $count })
export-games-scope-filter = Les parties du filtre ({ $count })
export-games-scope-selection = Les parties sélectionnées ({ $count })
export-games-scope-current = La partie courante
export-games-comments = Inclure les commentaires
export-games-variations = Inclure les variantes
export-games-marks = Inclure les commandes telles que [%eval] et [%clk]
export-games-only-tactics = Uniquement les parties portant le drapeau Tactique (T)
export-games-append = Ajouter à la fin du fichier
export-games-choose = Choisir la destination...
export-games-cancel = Annuler
export-games-picking = En attente du nom de fichier...
export-games-stop = Arrêter
export-games-close = Fermer
export-games-progress = { $done } sur { $total } parties - { $percent } %
export-games-destination = Fichier : { $name }
export-games-summary = Parties exportées : { $written }. Écartées faute du drapeau T : { $excluded }. Non exportées : { $skipped }.
export-games-appended = Les parties ont été ajoutées à la fin du fichier existant.
export-games-stopped = Interrompu.
export-games-error = L'exportation a échoué : { $reason }
export-games-line = Partie { $game } : { $text }
export-games-more = ... et { $count } autres parties qui ne sont pas listées.
export-games-skip-unreadable = La partie n'a pas pu être lue dans la base
export-games-skip-unwritable = La partie n'a pas pu être écrite au format PGN
export-games-notice-exported = { $count ->
    [one] Une partie exportée vers { $name }
   *[other] { $count } parties exportées vers { $name }
}
export-games-notice-skips = { $count ->
    [one] Une partie exportée vers { $name } ; { $skipped ->
        [one] une non exportée
       *[other] { $skipped } non exportées
    }
   *[other] { $count } parties exportées vers { $name } ; { $skipped ->
        [one] une non exportée
       *[other] { $skipped } non exportées
    }
}
export-games-notice-all-skipped = { $skipped ->
    [one] La partie n'a pas pu être exportée : le fichier n'a pas été modifié
   *[other] Aucune des { $skipped } parties n'a pu être exportée : le fichier n'a pas été modifié
}
export-games-notice-stopped = Exportation interrompue : le fichier n'a pas été écrit
export-games-notice-stopped-appended = { $count ->
    [one] Exportation interrompue : une partie avait déjà été ajoutée au fichier
   *[other] Exportation interrompue : { $count } parties avaient déjà été ajoutées au fichier
}
export-games-notice-nothing = Aucune partie à exporter : rien n'a été écrit

dialog-layout-overwrite-title = Remplacer la disposition
dialog-layout-overwrite-message = { $name } contient déjà un agencement. Le remplacer ?
dialog-layout-overwrite-yes = Remplacer
