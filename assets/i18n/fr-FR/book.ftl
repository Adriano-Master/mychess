# The book window: one Polyglot book, with a second one to compare (spec M5-6,
# M5-6c). The equivalents of the Scid's texts are in `english.tcl` 148, 168,
# 333, 746-749.

pane-book = Bibliothèques d'ouvertures
menu-tools-book = Bibliothèques d'ouvertures
pane-close-book = Fermer le panneau des bibliothèques d'ouvertures

book-title-first = Bibliothèque 1
book-title-second = Bibliothèque 2
book-compare = Comparer
book-compare-tip = Comparer avec une autre bibliothèque
book-compare-close-tip = Fermer la comparaison
book-tools-title = Outils
book-opening-issue-badge = Problème de bibliothèque d'ouvertures
book-tools-show-tip = Afficher les outils (modifier les poids, ajouter des lignes, créer et fusionner des bibliothèques)
book-tools-hide-tip = Masquer les outils
book-tools-hint = Le tableau est désormais modifiable : saisissez un poids, doublez-le, divisez-le par deux ou supprimez un coup.
book-group-edit = Modifier cette position
book-untitled = (aucun fichier)
book-changed = Modifiée
book-empty-slot = Aucune bibliothèque pour l'instant. Ouvrez un fichier ou créez-en une.
book-entries = { $count ->
    [one] 1 entrée
   *[other] { $count } entrées
}
book-read-only = Lecture seule
book-is-opening = Bibliothèque d'ouvertures

book-open = Ouvrir une bibliothèque...
book-new = Nouvelle bibliothèque
book-save = Enregistrer la bibliothèque
book-save-as = Enregistrer la bibliothèque sous...
book-close-book = Fermer la bibliothèque (le fichier est conservé)
book-use-as-opening = Utiliser comme bibliothèque d'ouvertures
book-use-this = Utiliser cette bibliothèque
book-use-first = Utiliser la bibliothèque 1
book-use-second = Utiliser la bibliothèque 2

book-col-move = Coup
book-col-weight = Poids
book-col-percent = %
book-no-moves = La bibliothèque n'a aucun coup dans cette position.
book-not-standard = Une bibliothèque Polyglot ne contient que des positions des échecs standard.
book-game-move = La partie joue : { $san }
book-others = Autres coups
book-others-tip = Cliquez sur un coup pour l'ajouter à la bibliothèque avec le poids 1
book-weight-tip = Saisissez un poids de 1 à 65520 et appuyez sur Entrée
book-double = x2
book-half = /2
book-double-tip = Doubler le poids
book-half-tip = Diviser le poids par deux
book-remove-move-tip = Supprimer ce coup de la bibliothèque

book-add-game-move = Ajouter le coup
book-add-line = Ajouter la ligne
book-remove-line = Supprimer la ligne
book-import-branch = Importer la branche
book-copy-from-other = Copier depuis l'autre
book-add-game-move-tip = Ajouter le coup que la partie joue ensuite, avec le poids 1
book-add-line-tip = Ajouter la ligne principale de la partie à partir de cette position, avec le poids 1
book-remove-line-tip = Supprimer la ligne principale de la partie à partir de cette position
book-import-branch-tip = Ajouter toutes les lignes de la partie à partir de cette position, variantes comprises
book-copy-tip = Remplacer les coups de cette position par ceux de l'autre bibliothèque

book-confirm-close = La bibliothèque a des modifications non enregistrées. La fermer quand même ?
book-confirm-yes = Fermer sans enregistrer
book-confirm-no = Conserver

book-create-title = Créer à partir du filtre
book-create-games = { $count ->
    [one] 1 partie dans le filtre
   *[other] { $count } parties dans le filtre
}
book-create-max-ply = Demi-coups par partie
book-create-min-games = Minimum de parties
book-create-min-score = Score minimal (%)
book-create-only-white = Blancs uniquement
book-create-only-black = Noirs uniquement
book-create-uniform = Même poids
book-create-make = Créer la bibliothèque
book-create-into-first = Dans la bibliothèque 1
book-create-into-second = Dans la bibliothèque 2
book-create-stop = Arrêter
book-create-stop-tip = Arrêter la création de la bibliothèque ; rien n'est conservé

book-merge-title = Fusionner les bibliothèques
book-merge-keep-first = Conserver la bibliothèque 1
book-merge-sum = Additionner les poids
book-merge-button = Fusionner dans la bibliothèque 1

book-opening-title = Bibliothèque d'ouvertures pour l'annotation
book-opening-none = Aucune choisie
book-opening-clear = N'en utiliser aucune
book-opening-loaded = { $name } (chargée)

book-notice-saved = La bibliothèque a été enregistrée.
book-notice-created = Bibliothèque créée : { $used } parties utilisées, { $skipped } laissées de côté, { $entries } entrées.
book-notice-merged = Bibliothèques fusionnées : { $written } entrées écrites, { $skipped } laissées de côté.
book-notice-added = { $count ->
    [one] 1 coup ajouté.
   *[other] { $count } coups ajoutés.
}
book-notice-removed = { $count ->
    [one] 1 coup supprimé.
   *[other] { $count } coups supprimés.
}
book-notice-copied = Les coups ont été copiés.
book-notice-opening-loaded = La bibliothèque d'ouvertures a été lue.
book-notice-create-cancelled = Arrêté. Aucune bibliothèque n'a été créée.
book-dismiss = Ignorer

book-issue-not-found = Le fichier n'existe pas.
book-issue-unreadable = Le fichier ne peut pas être lu comme une bibliothèque Polyglot.
book-issue-too-short = Le fichier est trop court pour être une bibliothèque.
book-issue-too-large = Le fichier est trop volumineux pour une bibliothèque.
book-issue-read-only = La bibliothèque est en lecture seule.
book-issue-no-path = La bibliothèque n'a pas encore de fichier. Utilisez Enregistrer sous.
book-issue-write-failed = La bibliothèque n'a pas pu être écrite.
book-issue-unsupported = Le Chess960 et les positions construites ne peuvent pas figurer dans une bibliothèque Polyglot.
book-issue-illegal-move = Le coup n'est pas légal ici.
book-issue-zero-weight = Le poids ne peut pas être nul. Supprimez plutôt le coup.
book-issue-weight-too-large = Le poids ne peut pas dépasser 65520.
book-issue-too-many-moves = Une position peut avoir au plus 100 coups dans une bibliothèque.
book-issue-not-a-number = Le poids doit être un nombre entier.
book-issue-already-there = Le coup est déjà dans la bibliothèque.
book-issue-nothing-to-add = Il n'y a rien après cette position à utiliser.
book-issue-branch-too-big = La branche a trop de lignes pour être importée.
book-issue-unsaved-changes = La bibliothèque a des modifications non enregistrées.
book-issue-no-book = Ouvrez ou créez d'abord une bibliothèque.
book-issue-no-games = La base actuelle n'a aucune partie dans son filtre.
book-issue-busy = La bibliothèque est occupée par une autre opération.
book-issue-cancelled = L'opération a été arrêtée.
book-issue-internal = L'opération a échoué.

book-dialog-open-title = Ouvrir une bibliothèque d'ouvertures
book-dialog-save-title = Enregistrer la bibliothèque d'ouvertures
book-dialog-filter = Bibliothèques d'ouvertures (*.bin)

action-toggle-book-pane = Afficher ou masquer le panneau des bibliothèques d'ouvertures

book-quit-title = Bibliothèques d'ouvertures avec des modifications non enregistrées
book-quit-message = Certaines bibliothèques d'ouvertures ont des modifications non enregistrées. Les enregistrer avant de quitter ?
book-quit-save = Enregistrer
book-quit-discard = Abandonner
book-quit-cancel = Annuler

book-export-title = Exporter la branche en PGN
book-export-hint = Écrit les lignes de la bibliothèque qui partent de la position actuelle, une partie par ligne, les coups les plus lourds d'abord.
book-export-max-plies = Demi-coups par ligne
book-export-max-lines = Maximum de lignes
book-export-min-weight = Poids minimal (0 : toutes)
book-export-make = Exporter la branche en PGN…
book-export-first = Exporter la bibliothèque 1…
book-export-second = Exporter la bibliothèque 2…
book-export-tip = Exporter vers un fichier PGN les lignes de cette bibliothèque qui partent de la position actuelle
book-export-stop = Arrêter
book-export-stop-tip = Arrêter l'exportation ; le fichier n'est pas écrit
book-export-dialog-title = Exporter la branche en PGN
book-export-dialog-filter = Fichiers PGN (*.pgn)
book-notice-exported = { $count ->
    [0] Aucune ligne n'a été exportée.
    [one] 1 ligne exportée.
   *[other] { $count } lignes exportées.
}
book-notice-exported-truncated = { $count ->
    [0] Aucune ligne n'a été exportée.
    [one] 1 ligne exportée ; la limite de lignes a tronqué la branche.
   *[other] { $count } lignes exportées ; la limite de lignes a tronqué la branche.
}
book-notice-export-cancelled = Arrêté. Aucun fichier n'a été écrit.
book-issue-empty-branch = La bibliothèque n'a aucun coup dans cette position.
book-issue-protected-file = Ce fichier appartient à une base ou à une bibliothèque ouverte. Choisissez un autre nom.
book-issue-file-exists = Un fichier portant ce nom existe déjà. Choisissez un autre nom.
book-notice-export-stopping = Arrêt de l'exportation…
book-notice-export-finished = { $count ->
    [0] L'exportation était déjà terminée ; aucune ligne n'a été écrite.
    [one] Trop tard pour arrêter : le fichier a été écrit avec 1 ligne.
   *[other] Trop tard pour arrêter : le fichier a été écrit avec { $count } lignes.
}
book-issue-bad-name = Le nom du fichier n'est pas un texte valide. Choisissez un autre nom.
