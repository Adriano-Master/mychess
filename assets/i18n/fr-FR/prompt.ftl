prompt-replace-title = Remplacer le coup ?
prompt-replace-body = Un coup existe déjà ici. Choisissez ce qu'il faut faire du vôtre. « Remplacer le coup » supprime tous les coups suivants.
prompt-replace-replace = Remplacer le coup
prompt-replace-new-main = Nouvelle ligne principale
prompt-replace-add-variation = Ajouter une variante
prompt-replace-try = Essayer la variante
prompt-promotion-title = Promouvoir en
prompt-strip-title = Confirmer la suppression
prompt-strip-comments = { $count ->
    [one] Supprimer 1 commentaire de cette partie ?
   *[other] Supprimer { $count } commentaires de cette partie ?
}
prompt-strip-variations = { $count ->
    [one] Supprimer 1 variante de cette partie ?
   *[other] Supprimer { $count } variantes de cette partie ?
}
prompt-truncate-after = { $count ->
    [one] Supprimer 1 coup après cette position ?
   *[other] Supprimer { $count } coups après cette position ?
}
prompt-truncate-from = { $count ->
    [one] Supprimer ce coup ?
   *[other] Supprimer ce coup et ceux qui le suivent ({ $count } coups au total) ?
}
prompt-truncate-before = { $count ->
    [one] Supprimer 1 coup avant cette position ? La partie commencera ici.
   *[other] Supprimer { $count } coups avant cette position ? La partie commencera ici.
}
prompt-strip-other = Supprimer { $count } éléments de cette partie ?
prompt-confirm-remove = Supprimer
goto-move-title = Aller au numéro de coup
goto-move-prompt = Numéro du coup (ajoutez ... ou b pour les Noirs)
goto-move-placeholder = par exemple 12
goto-move-invalid = Saisissez un numéro de coup supérieur à zéro.
paste-pgn-title = Coller du PGN
paste-pgn-import = Importer
paste-pgn-current = Insérer la partie courante
paste-pgn-placeholder = Collez le texte PGN ici
paste-pgn-errors = { $count ->
    [one] 1 problème trouvé
   *[other] { $count } problèmes trouvés
}
import-issue-nothing-to-import = Le texte ne contient aucun coup ni aucun résultat.
import-issue-text-outside-games = Du texte n'appartenant à aucune partie a été ignoré ({ $bytes } octets).
import-issue-truncated = La lecture s'est arrêtée après { $games } parties : une limite a été atteinte.
import-position-line = Ligne { $line } : { $message }
import-position-column = Ligne { $line }, colonne { $column } : { $message }
pgn-diag-bad-tag = Une ligne d'en-tête n'a pas pu être lue
pgn-diag-tag-too-long = Une valeur d'en-tête est trop longue et a été coupée
pgn-diag-rating-too-large = Un classement est trop élevé et a été ignoré
pgn-diag-invalid-fen = La FEN de la partie n'est pas valide
pgn-diag-illegal-castling = Les droits de roque de la FEN sont impossibles
pgn-diag-castling-reinterpreted = Les droits de roque de la FEN ont été réinterprétés
pgn-diag-illegal-move = Coup illégal
pgn-diag-ambiguous-move = Coup ambigu
pgn-diag-invalid-move = Coup illisible
pgn-diag-too-many-nodes = La partie a trop de coups
pgn-diag-too-many-tags = La partie a trop de balises d'en-tête
pgn-diag-duplicate-variation = Une variante répète un coup existant
pgn-diag-invalid-nag-symbol = Symbole d'annotation inconnu
pgn-diag-nag-out-of-range = Numéro d'annotation hors limites
pgn-diag-nag-without-move = Une annotation précède tout coup
pgn-diag-variation-before-first-move = Une variante précède le premier coup
pgn-diag-unbalanced-close-paren = Une parenthèse fermante n'a pas d'ouvrante
pgn-diag-unclosed-variation = Une variante n'a jamais été fermée
pgn-diag-stray-close-brace = Une accolade fermante n'a pas d'ouvrante
pgn-diag-unterminated-comment = Un commentaire n'a jamais été fermé
pgn-diag-comment-truncated = Un commentaire est trop long et a été coupé
pgn-diag-missing-result = La partie n'a pas de résultat
pgn-diag-unexpected-token = Texte inattendu dans les coups
pgn-diag-result-mismatch = Le résultat de l'en-tête et celui des coups diffèrent
pgn-diag-invalid-text-in-header = Texte non valide dans un en-tête
pgn-diag-header-only-at-eof = Le texte se termine après un en-tête, sans coups
pgn-diag-junk-between-games = Du texte entre les parties a été ignoré
pgn-diag-encoding-fallback = L'encodage du texte a été deviné
pgn-diag-chess960-detected = La partie est une partie de Chess960
pgn-diag-unsupported-variant = Cette variante d'échecs n'est pas prise en charge
pgn-diag-game-too-large = La partie est trop volumineuse
pgn-diag-too-many-diagnostics = Il y a trop de remarques ; le reste n'est pas affiché
pgn-diag-unknown = Remarque inconnue à propos du texte
chooser-title = Choisir une partie
chooser-filter-placeholder = Filtrer par joueur, événement ou résultat
chooser-count = { $shown } parties sur { $total }
chooser-open = Ouvrir
variations-title = Variantes
action-clear = Effacer
prompt-dont-ask-again = Ne plus demander

chess960-title = Nouvelle partie de Chess960
chess960-prompt = Numéro de la position de départ (0 à 959 ; 518 est la disposition standard) :
chess960-placeholder = 0 à 959
chess960-random = Aléatoire
chess960-start-play = Démarrer et jouer contre le moteur...
chess960-start = Démarrer la partie
chess960-invalid = Saisissez un nombre de 0 à 959.
chess960-hint = Pour jouer contre un moteur, utilisez le deuxième bouton, ou plus tard Jouer > Jouer contre le moteur... (à partir de la position actuelle).
