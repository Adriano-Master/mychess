# The opening tree panel (spec M5-2). The equivalents of the Scid's texts
# are in `english.tcl` 531-589.

pane-tree = Arbre d'ouvertures
action-toggle-tree-pane = Afficher ou masquer l'arbre d'ouvertures

tree-col-move = Coup
tree-col-games = Parties
tree-col-score = Score
tree-col-draws = Nulles
tree-col-elo = Elo
tree-col-perf = Perf
tree-col-year = Année
tree-col-eco = ECO
tree-total = TOTAL

# Percentages: whole part and tenths, with the decimal separator of the language.
tree-percent = { $whole },{ $tenth } %
tree-percent-whole = { $value } %

tree-refresh = Actualiser
tree-refresh-tip = Met à jour le tableau quand la position change
tree-adjust = Ajuster le filtre
tree-adjust-tip = Fait en sorte que la liste des parties ne montre que celles qui atteignent cette position
tree-sort = Tri
tree-sort-alphabetical = Alphabétique
tree-sort-eco = Code ECO
tree-sort-frequency = Fréquence
tree-sort-score = Score
tree-mode = Recherche
tree-mode-slow = Lente
tree-mode-fast = Rapide
tree-mode-fast-then-slow = Rapide, puis lente
tree-short = Affichage court
tree-close = Fermer l'arbre

tree-searching = Recherche...
tree-loading = Recherche des parties...
tree-unavailable = Base non disponible
tree-empty = Aucune partie n'atteint cette position
tree-issue-too-many-moves = Plus de 60 coups ont été joués depuis cette position
tree-issue-unsupported = Cette position n'est pas prise en charge par la base
tree-issue-filter-size = La base a changé pendant la recherche
tree-issue-internal = La recherche a échoué
tree-issue-read = La base n'a pas pu être lue : { $reason }
tree-unreadable = { $count ->
        [one] { $count } partie n'a pas pu être lue
       *[other] { $count } parties n'ont pas pu être lues
    }

# Spec M5-2b and M5-2c: best games, training, lock, open base as tree.
tree-training = Entraînement
tree-training-tip = L'arbre répond à vos coups par un coup tiré des parties
tree-lock = Verrouiller
tree-lock-tip = Garde l'arbre sur cette base quand vous passez à une autre
tree-target = Base : { $name }
tree-target-clipbase = Base : Clipbase
tree-open-base = Ouvrir une base comme arbre
tree-best = Meilleures parties
tree-best-result = Résultat
tree-best-sort = Tri
tree-best-max = Parties
tree-best-results-all = Tous
tree-best-results-white = 1-0
tree-best-results-black = 0-1
tree-best-results-decisive = 1-0 et 0-1
tree-best-results-draw = Nulles
tree-best-results-unfinished = Sans résultat
tree-best-order-rating = Meilleures (classement Elo)
tree-best-order-database = Ordre de la base
tree-best-columns = Colonnes
tree-best-load = Charger
tree-best-browse = Parcourir
tree-best-copy = Copier
tree-best-empty = Aucune partie à afficher
tree-best-col-moves = Coups
file-dialog-open-tree-base = Ouvrir une base comme arbre
file-filter-databases = Bases et fichiers PGN

# Spec M5-3b: the cache of the trees (the `.stc` file). Scid: TreeFile* in `english.tcl`.
tree-cache = Cache
tree-cache-save = Enregistrer le cache
tree-cache-fill-base = Remplir avec la base
tree-cache-fill-game = Remplir avec la partie courante
tree-cache-fill-lines = Remplir avec les lignes standard
tree-cache-info = Informations sur le cache
tree-cache-size = Taille du cache
tree-cache-autosave = Enregistrer le cache automatiquement
tree-cache-autosave-tip = Enregistre le cache à la fermeture de l'arbre et à la fin du programme
tree-cache-busy-save = Enregistrement du cache...
tree-cache-busy-info = Lecture du cache...
tree-cache-busy-fill = Remplissage du cache : { $done } sur { $total }
tree-cache-busy-fill-unknown = Remplissage du cache...
tree-cache-cancel = Annuler
tree-cache-dismiss = Ignorer
tree-cache-saved = Cache enregistré ({ $bytes } octets)
tree-cache-saved-skipped = Cache enregistré ({ $bytes } octets) ; { $skipped } arbres ont été écartés
tree-cache-filled = Cache rempli : { $searches } recherches, { $hits } déjà dans le cache
tree-cache-info-text = Cache : { $used } arbres sur { $capacity }. Sauvegarde : { $backup } sur { $backup_capacity }.
tree-cache-info-lowest = Plus petit arbre : { $games } parties.
tree-cache-info-file = Fichier : { $bytes } octets.
tree-cache-info-no-file = Aucun fichier.
tree-cache-failed-not-scid = Seules les bases Scid (.si4) ont un fichier de cache
tree-cache-failed-busy = Une autre opération sur le cache est en cours
tree-cache-failed-discarding = L'ancien fichier de cache est encore en cours de suppression ; réessayez dans un instant
tree-cache-failed-no-base = Il n'y a aucune base sur laquelle travailler
tree-cache-failed-stale = La base a changé ; le cache a été abandonné
tree-cache-failed-cancelled = Annulé
tree-cache-failed-illegal-line = Une ligne standard n'est pas légale
tree-cache-failed-file = Le fichier de cache n'a pas pu être utilisé : { $reason }
tree-cache-failed-search = Une recherche a échoué : { $reason }
tree-cache-failed-internal = L'opération sur le cache a échoué

# Tree masks (spec M5-4b)
tree-mask-open-failed = Impossible d'ouvrir le masque { $path } : { $reason }
tree-mask-save-failed = Impossible d'enregistrer le masque { $path } : { $reason }
tree-mask-saved = Masque enregistré
tree-mask-warnings = { $count ->
        [one] Le masque a été lu avec { $count } avertissement
       *[other] Le masque a été lu avec { $count } avertissements
    }
tree-mask-no-mask = Ouvrez d'abord un fichier de masque
tree-mask-busy = Une autre tâche du masque est en cours ; arrêtez-la d'abord
tree-mask-not-standard = Les masques ne contiennent que des échecs standard
tree-mask-filled = Masque rempli : { $moves ->
        [one] { $moves } coup
       *[other] { $moves } coups
    } depuis { $games ->
        [one] { $games } partie
       *[other] { $games } parties
    } ({ $skipped } ignorées)
tree-mask-fill-cancelled = Remplissage arrêté : { $moves ->
        [one] { $moves } coup
       *[other] { $moves } coups
    } depuis { $games ->
        [one] { $games } partie
       *[other] { $games } parties
    } ont été ajoutés ({ $skipped } ignorées)
tree-mask-fill-unavailable = Il n'y a aucune partie pour remplir le masque
tree-mask-full = Le masque est plein : certaines données ont été écartées
tree-mask-cannot-show = Cette position ne peut pas être affichée
tree-mask-issue-not-a-mask = le fichier n'est pas un masque d'arbre
tree-mask-issue-foreign = le fichier contient plus qu'un masque ; rien n'a été exécuté
tree-mask-issue-syntax = le fichier est mal formé
tree-mask-issue-too-large = le fichier est trop grand
tree-mask-issue-read-only = le fichier est en lecture seule
tree-mask-issue-not-found = le fichier est introuvable
tree-mask-issue-denied = permission refusée
tree-mask-issue-io = le fichier n'a pas pu être utilisé
tree-mask-issue-internal = quelque chose a échoué à l'intérieur du programme
tree-mask-unsaved-title = Enregistrer le masque ?
tree-mask-unsaved-body = Le masque { $name } a été modifié. L'enregistrer d'abord ?
tree-mask-unsaved-body-unnamed = Le nouveau masque a été modifié. L'enregistrer d'abord ?
tree-mask-game-too-large = La partie est trop grande pour en remplir le masque

# Tree masks, interface (spec M5-4c). The names of the markers follow the
# Scid (`english.tcl` 600-609).
tree-mask-menu = Masque
tree-mask-menu-tip = Ouvrir, modifier et remplir un masque d'arbre
tree-mask-new = Nouveau
tree-mask-open = Ouvrir...
tree-mask-open-recent = Ouvrir un fichier récent
tree-mask-remove-recent = Retirer de la liste
tree-mask-save = Enregistrer
tree-mask-save-as = Enregistrer sous...
tree-mask-close = Fermer
tree-mask-display = Afficher le masque
tree-mask-search = Rechercher dans le masque
tree-mask-fill-line = Remplir avec la ligne
tree-mask-fill-game = Remplir avec la partie
tree-mask-fill-filter = Remplir avec le filtre
tree-mask-show-markers = Afficher les marqueurs
tree-mask-show-tooltips = Afficher les infobulles
tree-mask-auto-load = Charger le dernier masque à l'ouverture de l'arbre
tree-mask-title = Masque : { $name }
tree-mask-title-dirty = Masque : { $name } • modifié
tree-mask-unnamed = (nouveau masque)
tree-mask-col-comment = Commentaire
tree-mask-only-row-tip = Ce coup n'est que dans le masque
tree-mask-illegal-move = (illégal)
tree-mask-illegal-move-tip = Ce coup est illégal dans cette position

tree-mask-marker-include = Inclure
tree-mask-marker-exclude = Exclure
tree-mask-marker-main-line = Ligne principale
tree-mask-marker-bookmark = Signet
tree-mask-marker-white = Blancs
tree-mask-marker-black = Noirs
tree-mask-marker-new-line = Nouvelle ligne
tree-mask-marker-to-verify = À vérifier
tree-mask-marker-to-train = À travailler
tree-mask-marker-dubious = Douteux
tree-mask-marker-to-remove = À retirer
tree-mask-marker-other = Autre marqueur
tree-mask-marker-none = Aucun marqueur
tree-mask-color-white = Blanc
tree-mask-color-green = Vert
tree-mask-color-yellow = Jaune
tree-mask-color-blue = Bleu
tree-mask-color-red = Rouge
tree-mask-color-other = Autre couleur
tree-mask-nag-brilliant = !! Brillant
tree-mask-nag-good = ! Bon
tree-mask-nag-interesting = !? Intéressant
tree-mask-nag-dubious = ?! Douteux
tree-mask-nag-poor = ? Faible
tree-mask-nag-blunder = ?? Gaffe
tree-mask-nag-unclear = ~ Peu clair
tree-mask-nag-none = Aucun NAG

tree-mask-ctx-add = Ajouter au masque : { $move }
tree-mask-ctx-remove = Retirer du masque : { $move }
tree-mask-ctx-comment-move = Commenter le coup
tree-mask-ctx-comment-position = Commenter la position
tree-mask-ctx-add-move = Ajouter ce coup au masque
tree-mask-ctx-no-moves = Aucun coup légal
tree-mask-ctx-marker-1 = Marqueur 1
tree-mask-ctx-marker-2 = Marqueur 2
tree-mask-ctx-color = Couleur
tree-mask-ctx-nag = NAG
tree-mask-ctx-apply-line = Appliquer à la ligne

tree-mask-fill-line-title = Remplir le masque avec la ligne
tree-mask-fill-line-body = Ajoute au masque les coups de la ligne, du début de la partie jusqu'au curseur. Quels coups ?
tree-mask-side-all = Tous les coups
tree-mask-side-white = Les coups des Blancs
tree-mask-side-black = Les coups des Noirs

tree-mask-progress-open = Ouverture du masque...
tree-mask-progress-save = Enregistrement du masque...
tree-mask-progress-fill = Remplissage du masque : partie { $done } sur { $total }
tree-mask-progress-fill-unknown = Remplissage du masque : { $done } parties
tree-mask-progress-search = Recherche dans le masque...
tree-mask-progress-outline = Construction de l'arborescence...
tree-mask-stop = Arrêter
tree-mask-stopping = Arrêt...

tree-mask-comment-move-title = Commentaire sur le coup { $move }
tree-mask-comment-position-title = Commentaire sur la position
tree-mask-comment-hint = { $shortcut } enregistre ; Échap annule.
tree-mask-comment-placeholder = Saisissez un commentaire...
tree-mask-comment-ok = OK

tree-mask-search-title = Rechercher dans le masque
tree-mask-search-nag = NAG
tree-mask-search-marker-1 = Marqueur 1
tree-mask-search-marker-2 = Marqueur 2
tree-mask-search-color = Couleur
tree-mask-search-move-text = Texte dans le commentaire du coup
tree-mask-search-position-text = Texte dans le commentaire de la position
tree-mask-search-run = Rechercher
tree-mask-search-close = Fermer
tree-mask-search-go = Aller à la position
tree-mask-search-col-move = Coup
tree-mask-search-col-comment = Commentaire
tree-mask-search-col-fen = FEN
tree-mask-search-position-row = (position)
tree-mask-search-summary = Positions { $positions_found }/{ $positions_total }, coups { $moves_found }/{ $moves_total }
tree-mask-search-truncated = Seules les { $limit } premières lignes sont listées.
tree-mask-search-empty = Aucun résultat.
tree-mask-search-hint = Double-cliquez sur une ligne pour ouvrir une nouvelle partie à cette position.

tree-mask-outline-title = Masque
tree-mask-outline-expand = Tout développer
tree-mask-outline-collapse = Tout réduire
tree-mask-outline-nags = Afficher les NAG et les marqueurs
tree-mask-outline-comments = Afficher les commentaires
tree-mask-outline-refresh = Actualiser
tree-mask-outline-truncated = L'arborescence a été coupée : il y a trop de lignes pour toutes les afficher.
tree-mask-outline-empty = Le masque n'a aucun coup depuis cette position.
tree-mask-outline-building = Construction de l'arborescence...
tree-mask-outline-hint = Double-cliquez sur une ligne pour ouvrir une nouvelle partie à cette position.
tree-mask-outline-toggle = Développer ou réduire
