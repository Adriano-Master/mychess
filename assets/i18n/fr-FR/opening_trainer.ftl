# The opening trainer (spec M8-5). The Scid's texts are in `english.tcl`
# (Openingtrainer, PlayerBestMove, OpponentBestMove, RemoveGames,
# OnlyFlaggedLines, resetStats, MaxPly, Movenotinrepertoire, EndOfVar, ...).

action-opening-trainer = Entraîneur d'ouvertures
menu-play-opening-trainer = Entraîneur d'ouvertures...

opening-title = Entraîneur d'ouvertures
opening-title-white = Entraîneur d'ouvertures - Blancs
opening-title-black = Entraîneur d'ouvertures - Noirs

opening-side = Camp à travailler
opening-side-white = Blancs
opening-side-black = Noirs
opening-side-both = Les deux
opening-source = Répertoire
opening-source-typed = Par type de base
opening-source-base = Base courante
opening-source-file = Fichier...
opening-choose-file = Choisir...
opening-file-dialog-title = Choisir le répertoire (bibliothèque, masque ou parties)
opening-file-filter = Bibliothèques, masques, bases Scid et fichiers PGN
opening-no-file = Aucun fichier choisi
opening-uses = Utilise : { $names }
opening-uses-none = Aucune base du type « Ouvertures pour ... » n'est ouverte
opening-depth = Profondeur maximale (demi-coups)
opening-strict = N'autoriser que les meilleurs coups
opening-opponent-best = L'adversaire joue les meilleurs coups
opening-no-repeat = Ne pas répéter une ligne
opening-only-flagged = Uniquement les lignes marquées
opening-show-candidates = Afficher les coups candidats
opening-only-marked = À partir d'un masque : uniquement les coups marqués « à travailler » ou en vert
opening-reset = Réinitialiser les statistiques
opening-reset-confirm = Cliquez de nouveau pour confirmer
opening-reset-tip = Efface le score de ce répertoire
opening-start = Démarrer
opening-cancel = Annuler

opening-status-closed = Aucune ligne sur l'échiquier
opening-status-building = Lecture du répertoire...
opening-status-user-turn = À vous de jouer
opening-status-line-complete = Fin de la ligne : le répertoire n'a plus de coup ici
opening-status-line-depth = Fin de la ligne : profondeur maximale atteinte
opening-status-exhausted = Toutes les lignes possibles ont été jouées dans cette session

opening-notice-busy = Terminez d'abord la partie, le tournoi ou l'entraînement en cours
opening-notice-no-repertoire = Aucune base du type « Ouvertures pour ... » n'est ouverte
opening-notice-no-source = Choisissez un fichier de répertoire (ou utilisez la base courante)
opening-notice-source-unreadable = Le fichier n'a pas pu être lu
opening-notice-source-upgrade = La base est à l'ancien format SI3 : convertissez-la d'abord
opening-notice-source-corrupt = Les fichiers de la base sont endommagés ou proviennent d'une autre version
opening-notice-source-unfinished = La base a une transaction inachevée : ouvrez-la comme base et réparez-la d'abord
opening-notice-book-unreadable = La bibliothèque n'a pas pu être lue
opening-notice-mask-unreadable = Le masque n'a pas pu être lu
opening-notice-empty-repertoire = Le répertoire n'a aucun coup pour le camp à travailler
opening-notice-one-side-empty = Le répertoire n'a des coups que pour un seul camp : c'est celui-là qui sera travaillé
opening-notice-truncated = Le répertoire a été tronqué par une limite (parties ou positions)
opening-notice-locked = L'échiquier est verrouillé tant que c'est à vous de jouer
opening-notice-timed-out = La demande a pris trop de temps et a été abandonnée
opening-notice-no-hint = Il n'y a aucun indice pour cette position
opening-notice-dubious = Ce coup est dans le répertoire mais il est marqué comme douteux
opening-notice-out-of-repertoire = Coup hors du répertoire
opening-notice-store-not-saved = Le score n'a pas pu être enregistré
opening-notice-store-unreadable = Le score enregistré était illisible et a été mis de côté
opening-notice-store-newer = Le score enregistré provient d'une version plus récente du programme et ne sera pas modifié
opening-notice-source-changed = La base a été modifiée ou fermée pendant la lecture du répertoire

opening-session = Lignes { $lines } (parfaites { $perfect }), justes { $good }, douteux { $dubious }, hors répertoire { $out }
opening-candidates = Répertoire : { $moves }
opening-report = Positions { $positions }, jamais jouées { $never }, jouées { $played }, à revoir { $due }, acquises { $learned } - justes { $good }, douteux { $dubious }, hors répertoire { $out }
opening-hint-piece = Indice : déplacez la pièce en { $square }

opening-hint = Indice
opening-hint-tip = Montre quelle pièce déplacer, puis le coup lui-même
opening-retry = Répéter la ligne
opening-retry-tip = Recommence la même ligne
opening-next = Ligne suivante
opening-next-tip = Tire une autre ligne (Entrée à la fin d'une ligne)
opening-report-button = Rapport
opening-report-tip = Montre quelle part du répertoire vous connaissez
opening-close = Fermer
opening-close-tip = Met fin à l'entraînement et ramène votre partie

opening-notice-game-not-restored = Votre partie précédente n'a pas pu être rétablie : l'éditeur contient une autre partie avec des modifications non enregistrées et aucun emplacement n'est libre pour la conserver
