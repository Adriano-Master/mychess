status-ready = Prêt
status-turn-white = Trait aux Blancs ({ $move })
status-turn-black = Trait aux Noirs ({ $move })
status-check = Échec
status-checkmate = Échec et mat
status-stalemate = Pat
status-modified = Modifiée
status-notice-illegal-move = Coup illégal
status-notice-null-move-in-check = Un coup nul n'est pas autorisé lorsque l'on est en échec
status-notice-prompt-pending = Répondez d'abord à la boîte de dialogue ouverte
status-notice-stale-node = Cette position n'existe plus
status-notice-no-move-here = Il n'y a aucun coup ici
status-notice-not-a-variation = Ce n'est pas une variante
status-notice-not-in-variation = Vous n'êtes pas dans une variante
status-notice-undo-disabled = L'annulation est désactivée en mode d'essai
status-notice-unreadable-move = Coup illisible : { $text }
status-notice-game-too-large = La partie est trop grande
status-notice-other = Opération non effectuée
status-file-error = { $reason } ({ $path })
file-error-not-found = Fichier introuvable
file-error-permission-denied = Permission refusée
file-error-already-exists = Le fichier existe déjà
file-error-too-large = Le fichier dépasse la limite de { $limit } Mio
file-error-unsupported-encoding = Codage de texte non pris en charge : { $encoding }
file-error-corrupt-gzip = Le fichier compressé est endommagé
file-error-no-games-found = Aucune partie n'a été trouvée dans le fichier
file-error-encoding-lossy = Le codage du fichier ne peut pas représenter tous les caractères de la partie
file-error-io = Le fichier n'a pas pu être lu ni écrit
clipboard-error-empty = Le presse-papiers est vide
clipboard-error-too-large = Le texte du presse-papiers dépasse la limite de { $limit } Mio
clipboard-error-unavailable = Le presse-papiers n'a pas pu être lu
clipboard-error-write-failed = Le presse-papiers n'a pas pu être écrit
paste-fen-error-empty = Il n'y a aucune position à coller
paste-fen-error-invalid = Le presse-papiers ne contient pas de FEN valide : { $excerpt }
app-notice-host-effect-not-handled = Le programme n'a pas pu exécuter cette demande
setup-chess960-unsupported = Les positions Chess960 ne peuvent pas encore être composées à la main
prefs-issue-invalid-value = Valeur non valide pour { $key } dans les préférences ; la valeur par défaut a été utilisée
prefs-issue-clamped = La valeur de { $key } dans les préférences était hors limites et a été ajustée
prefs-issue-newer-version = Les préférences proviennent d'une version plus récente ({ $found })
prefs-issue-unreadable = Le fichier de préférences n'a pas pu être lu ; les valeurs par défaut sont utilisées
prefs-issue-save-failed = Les préférences n'ont pas pu être enregistrées
prefs-issue-no-config-dir = Il n'y a aucun dossier de configuration ; les préférences ne sont pas enregistrées
shortcut-issue-unknown-action = Action inconnue dans les raccourcis : { $name }
shortcut-issue-invalid-binding = Touche non valide pour { $action } : { $text }
shortcut-issue-conflict = La touche de { $action } est déjà utilisée par { $other }
status-move-entry = Saisir le coup : [{ $text }] { $candidates }
status-altered = modifiée
status-read-only = lecture seule
app-notice-save-in-progress = Un enregistrement est déjà en cours
file-error-needs-confirmation = Le fichier doit être confirmé avant d'être remplacé
status-move-entry-no-match = Aucun coup légal ne commence par « { $text } »
status-comment-too-long = Le commentaire est trop long.
status-nothing-to-strip = Il n'y a rien à supprimer.
status-nag-draft-discarded = Les annotations saisies n'ont pas été enregistrées : l'une d'elles n'est pas une annotation connue.
base-notice-no-free-slot = Trop de bases sont ouvertes ; fermez-en une d'abord
base-notice-open-in-progress = Une base est déjà en cours d'ouverture
base-notice-already-in-clipbase = Vous êtes déjà dans la Clipbase
base-notice-clipbase-empty = La Clipbase n'a aucune partie à coller
base-error-si3-needs-upgrade = Cette base est à l'ancien format SI3 ; convertissez-la d'abord en SI4
base-error-corrupt = Les fichiers de la base sont endommagés ou ont une version non prise en charge
base-error-pending-journal = La base a une opération inachevée et doit d'abord être réparée
base-error-unsupported-format = Le fichier n'est pas un texte PGN
base-error-too-many-games = Le fichier contient plus de parties qu'il n'est possible d'en ouvrir
base-error-too-large = Les parties occupent trop de mémoire
base-error-out-of-memory = Mémoire insuffisante pour ouvrir la base
base-error-no-games = Le fichier ne contient aucune partie
base-error-cancelled = Ouverture annulée
base-error-game-unreadable = La partie ne peut pas être lue
base-error-clipbase-limit = La Clipbase a atteint sa limite de parties
base-error-unencodable = La partie ne peut pas être stockée dans une base
base-error-unsupported-start = La partie ne peut pas être stockée dans une base car elle part d'une position Chess960 (ou d'une position que le format SI4 ne peut pas contenir). Enregistrez-la au format PGN avec Fichier > Enregistrer sous...
base-error-internal = Erreur interne
base-notice-not-activated = Une base a été ouverte mais pas sélectionnée ; répondez d'abord à la question sur la partie
base-notice-game-not-loaded = La partie n'a pas été chargée car une question sur la partie en cours est ouverte ; réessayez
base-notice-list-busy = Une recherche, un tri ou une copie est encore en cours ; attendez la fin ou annulez-la
base-notice-not-found = Aucune partie trouvée ; la liste est revenue au début
base-notice-filtered = { $removed } parties retirées du filtre
base-notice-copied = { $count } parties copiées dans la Clipbase
base-notice-read-only = Cette base ne peut pas être modifiée (un fichier PGN, la Clipbase ou une base en lecture seule)
base-notice-nothing-selected = Sélectionnez d'abord une ou plusieurs parties
base-notice-unreadable-entries = { $count } parties n'ont pas pu être lues et ont été retirées du filtre
base-error-already-open = La base est ouverte en écriture ailleurs
base-error-read-only = La base est en lecture seule
base-error-stale = La base a changé sur le disque ; elle a été rechargée et rien n'a été écrit
base-notice-stale = La base a changé pendant l'opération ; le résultat a été abandonné
base-notice-list-reset = La base a été rechargée avec un nombre de parties différent ; le filtre, la sélection et le tri ont été réinitialisés
base-error-name-limit = La base ne peut plus accepter de noms (joueurs, événements, lieux ou rondes)
base-notice-copy-same = Copie impossible : la source et la cible sont la même base ({ $from })
base-notice-copy-source-closed = Copie impossible de { $from } vers { $to } : la base source n'est pas ouverte
base-notice-copy-target-closed = Copie impossible de { $from } vers { $to } : la base cible n'est pas ouverte
base-notice-copy-target-read-only = Copie impossible de { $from } vers { $to } : la cible est en lecture seule
base-notice-copy-empty-filter = Copie impossible de { $from } vers { $to } : le filtre de la source ne contient aucune partie
base-notice-copy-nothing-selected = Copie impossible de { $from } vers { $to } : aucune partie n'est sélectionnée
base-notice-filter-copied = { $count ->
    [one] Une partie copiée
   *[other] { $count } parties copiées
} de { $from } vers { $to }
base-notice-copy-cancelled = Copie de { $from } vers { $to } interrompue : { $count ->
    [one] une partie a été copiée
   *[other] { $count } parties ont été copiées
}
base-notice-copy-failed = La copie de { $from } vers { $to } a échoué après { $count ->
    [one] une partie
   *[other] { $count } parties
} : { $reason }
base-notice-filter-copied-notes = { $count ->
    [one] Une partie copiée
   *[other] { $count } parties copiées
} de { $from } vers { $to }{ $truncated ->
    [0] {""}
    [one]  ; un nom a été raccourci pour tenir dans le format
   *[other]  ; { $truncated } noms ont été raccourcis pour tenir dans le format
}{ $reset ->
    [0] {""}
   *[other]  ; la liste de la cible a été réinitialisée car le fichier avait un nombre de parties différent
}
base-notice-browser-limit = Le navigateur n'affiche que les { $shown } premières parties sur { $asked }

bookmark-notice-added = Signet ajouté
bookmark-notice-cannot-add = Seule une partie d'une base ouverte peut être mise en signet
bookmark-notice-path-not-utf8 = Ce chemin de base ne peut pas être enregistré dans un signet
bookmark-notice-tree-full = Les signets sont pleins ou les dossiers sont trop imbriqués
bookmark-notice-base-unavailable = Impossible d'ouvrir la base du signet « { $title } »
bookmark-notice-game-not-found = Aucune partie à atteindre pour le signet « { $title } »
bookmark-notice-dropped = { $count ->
    [one] Un signet non valide a été écarté
   *[other] { $count } signets non valides ont été écartés
}
bookmark-notice-file-unreadable = Le fichier des signets n'a pas pu être lu et a été mis de côté
bookmark-notice-newer-version = Le fichier des signets provient d'une version plus récente ; une copie de sauvegarde a été conservée
bookmark-notice-save-failed = Les signets n'ont pas pu être enregistrés
base-error-exists = Une base portant ce nom existe déjà ; rien n'a été créé
base-error-import-self = Un fichier source est l'un des fichiers de la base et a été ignoré
base-error-export-self = La destination est le fichier d'une base ouverte : choisissez un autre nom
status-chess960 = Chess960
status-chess960-number = Chess960 n° { $n }
