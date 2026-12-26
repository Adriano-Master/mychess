# Merge a game into the current one (spec M7-6, slice c).

menu-edit-merge-game = Fusionner dans la partie courante...
action-merge-game = Fusionner la partie sélectionnée dans la partie courante
merge-button = Fusionner
merge-action = Fusionner dans la partie courante...
merge-games = Fusionner des parties

merge-title = Aperçu de la fusion
merge-title-batch = Fusionner des parties
merge-source-label = Partie à fusionner
merge-up-to = Jusqu'au coup (de la partie fusionnée)
merge-all = Tous
merge-note-extends = La position correspond à la fin de la partie : les coups seront ajoutés à la ligne principale.
merge-legend = Les coups ajoutés par la fusion sont mis en évidence.
merge-preview-label = Partie après la fusion
merge-ok = Fusionner
merge-cancel = Annuler

# The description put in a comment before the first merged move.
merge-comment-line = { $white } -- { $black } { $result }
merge-comment-moves = { $count ->
    [one] ({ $count } coup)
   *[other] ({ $count } coups)
}
merge-comment-event = { $event }, { $year }

merge-batch-confirm = Fusionner { $count ->
    [one] une partie
   *[other] { $count } parties
} dans la partie courante ?
merge-batch-summary = { $merged } à fusionner, { $skipped } ignorées
merge-batch-skip-no-match = { $count } sans position correspondante
merge-batch-skip-nothing = { $count } se terminant à la position correspondante
merge-batch-skip-same = { $count } est la partie courante
merge-batch-skip-unreadable = { $count } qui n'ont pas pu être lues
merge-batch-done = Fusion terminée : { $merged } fusionnées, { $skipped } ignorées

merge-err-unable = Impossible de fusionner la partie sélectionnée : { $reason }
merge-err-no-game = Aucune partie n'est sélectionnée
merge-err-closed = La base sélectionnée n'est pas ouverte.
merge-err-number = Numéro de partie non valide.
merge-err-self = Une partie ne peut pas être fusionnée avec elle-même.
merge-err-empty = La partie courante n'a aucun coup.
merge-err-decode = Erreur de décodage de la partie.
merge-err-nomatch = Aucune position correspondante trouvée.
merge-err-nothing = La partie à fusionner n'a aucun coup après la position correspondante.
merge-err-failed = Un coup de la partie n'a pas pu être ajouté.
merge-err-trial = Indisponible en mode d'essai.
merge-err-batch-limit = Trop de parties à fusionner en une fois.
