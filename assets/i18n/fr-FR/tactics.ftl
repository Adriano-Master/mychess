# The tactics training: "mate in N" and "find the best move" (spec M8-4).
# The Scid's texts are in `english.tcl` (MateFound, BestSolutionNotFound,
# MateNotFound, ShorterMateExists, WinWonGame, ShowSolution, ...).

action-tactics-trainer = Entraînement tactique
menu-group-training = Entraînement
menu-play-tactics = Entraînement tactique...

tactics-title = Entraînement tactique
tactics-title-mate = Mat en { $n }
tactics-title-best = Trouver le meilleur coup

tactics-status-closed = Aucun problème sur l'échiquier
tactics-status-opening = Lecture des problèmes...
tactics-status-searching = Recherche du problème suivant... ({ $count } parties examinées)
tactics-status-judging = Vérification de votre coup...
tactics-status-solving-mate = À vous de jouer : trouvez le mat en { $n }
tactics-status-solving-best = À vous de jouer : trouvez le meilleur coup
tactics-status-exhausted = Plus aucun problème ici : tous ont été résolus ou passés
tactics-feedback-correct = Exact ! Continuez : mat en { $n }
tactics-feedback-no-mate = Pas celui-là : le mat forcé a disparu
tactics-feedback-longer-mate = Il existe un mat plus court
tactics-feedback-not-best = Ce n'est pas le meilleur coup
tactics-result-perfect = Résolu du premier coup !
tactics-result-mistakes = Résolu, après quelques erreurs
tactics-result-help = Résolu, avec un indice
tactics-result-gave-up = La solution est sur l'échiquier
tactics-result-no-attempts = Plus d'essais : la solution est sur l'échiquier
tactics-result-time-up = Le temps est écoulé : la solution est sur l'échiquier

tactics-notice-busy = Terminez d'abord la partie, le tournoi ou le mode analyse en cours
tactics-notice-unsaved-game = Enregistrez ou abandonnez d'abord la partie de l'éditeur
tactics-notice-no-source = Choisissez un fichier PGN (ou utilisez la base actuelle)
tactics-notice-source-unreadable = Le fichier n'a pas pu être lu
tactics-notice-source-upgrade = La base est à l'ancien format SI3 : convertissez-la d'abord
tactics-notice-source-corrupt = Les fichiers de la base sont endommagés ou proviennent d'une autre version
tactics-notice-source-unfinished = La base a une transaction inachevée : ouvrez-la comme base et réparez-la d'abord
tactics-notice-no-engine = Aucun moteur de la liste ne peut donner un deuxième avis
tactics-notice-opinion-unavailable = Le moteur n'a pas répondu : le coup a été jugé d'après la partie seule
tactics-notice-no-engine-to-play = Aucun moteur UCI de la liste ne peut jouer la partie
tactics-notice-parked-unsaved = Fermez d'abord l'entraînement : la partie mise de côté a des modifications non enregistrées
tactics-notice-no-games = La source n'a aucune partie
tactics-notice-locked = L'échiquier est verrouillé tant qu'un problème est ouvert
tactics-notice-timed-out = La demande a mis trop de temps et a été abandonnée
tactics-notice-inconclusive = Ce coup n'a pas pu être vérifié : essayez-en un autre ou voyez la solution
tactics-notice-no-hint = Il n'y a aucun indice pour cette position
tactics-notice-store-not-saved = Le score n'a pas pu être enregistré
tactics-notice-store-unreadable = Le score enregistré était illisible et a été mis de côté
tactics-notice-store-newer = Le score enregistré provient d'une version plus récente du programme et ne sera pas modifié
tactics-notice-source-changed = La base a changé ou a été fermée, l'entraînement s'est donc terminé

tactics-stats = { $solved } résolus sur { $shown } ({ $percent } %), série { $streak } (meilleure { $best }), moyenne { $time }
tactics-hint-piece = Indice : déplacez la pièce en { $square }
tactics-time-limit = limite { $count } s
tactics-attempts = essais { $count }/{ $max }

tactics-hint = Indice
tactics-hint-tip = Montrer quelle pièce déplacer, puis le coup lui-même
tactics-show-solution = Voir la solution
tactics-show-solution-tip = Abandonner et voir la solution sur l'échiquier
tactics-retry = Réessayer
tactics-retry-tip = Reproposer le même problème
tactics-continue = Continuer
tactics-continue-tip = Poursuivre la partie contre le moteur à partir de cette position
tactics-next = Problème suivant
tactics-next-tip = Passer au problème suivant (celui-ci est passé s'il n'est pas résolu)
tactics-close = Fermer
tactics-close-tip = Terminer l'entraînement et retrouver votre partie

tactics-mode = Entraînement
tactics-mode-mate = Mat en N
tactics-mode-best = Meilleur coup
tactics-source = Problèmes issus de
tactics-source-file = Fichier (SI4 ou PGN)
tactics-source-base = Base actuelle (filtre)
tactics-choose-file = Choisir...
tactics-file-dialog-title = Choisissez le fichier contenant les problèmes
tactics-file-filter = Bases Scid et fichiers PGN
tactics-second-opinion = Interroger le moteur quand mon coup n'est pas celui de la partie
tactics-flagged-only = Seulement les parties portant le drapeau Tactique (bases)
tactics-beyond-limit =
    { $count ->
        [0] Aucun problème de mat ne dépasse la limite
        [one] { $count } problème de mat de plus de { $limit ->
            [one] { $limit } coup
           *[other] { $limit } coups
        } a été passé : augmentez « Mat le plus long »
       *[other] { $count } problèmes de mat de plus de { $limit ->
            [one] { $limit } coup
           *[other] { $limit } coups
        } ont été passés : augmentez « Mat le plus long »
    }
tactics-scan-mates = Chercher des mats dans les parties sans marqueurs
tactics-no-file = Aucun fichier choisi
tactics-order = Ordre
tactics-order-sequential = Dans l'ordre
tactics-order-random = Aléatoire
tactics-mate-min = Mat le plus court
tactics-mate-max = Mat le plus long
tactics-difficulty-min = Difficulté la plus faible
tactics-difficulty-max = Difficulté la plus élevée
tactics-elo-min = Classement le plus bas
tactics-elo-max = Classement le plus haut
tactics-attempts-label = Essais par problème
tactics-time-limit-label = Limite de temps (secondes)
tactics-include-solved = Afficher les problèmes déjà résolus
tactics-hints = Autoriser les indices
tactics-accept-longer = Accepter un mat jusqu'à deux coups plus long
tactics-reset = Réinitialiser le score
tactics-reset-confirm = Cliquez de nouveau pour confirmer
tactics-reset-tip = Efface le score de ce mode et les problèmes résolus de cette source
tactics-off = désactivée
tactics-cancel = Annuler
tactics-start = Démarrer
