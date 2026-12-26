# The maintenance of the databases (spec M7-1): the window, the confirmations,
# the notices and the Cleaner. The equivalents of the texts of Scid are in
# `english.tcl` (ToolsMaint*, Twin*, Compact*, Cleaner*, ...).

menu-tools-maintenance = Maintenance...
menu-tools-name-editor = Éditeur de noms...
menu-tools-repair-base = Réparer la base...
menu-db-compact = Compacter...
menu-db-sort = Trier...
menu-db-twins = Trouver les doublons...
menu-db-cleaner = Nettoyeur...
menu-db-check = Vérifier les parties...
menu-db-type = Type de base...
menu-db-description = Description...
menu-db-flags = Drapeaux personnalisés...
menu-db-tags = Tags supplémentaires...
menu-db-spelling-file = Fichier d'orthographe
maint-title = Maintenance de la base
maint-database = Base :
maint-games = Parties :
maint-deleted = Supprimées :
maint-in-filter = Dans le filtre :
maint-marked = Marquées :
maint-years = Années :
maint-ratings = Classements :
maint-type = Type de base
maint-description = Description
maint-custom-flags = Drapeaux personnalisés
maint-change = Modifier
maint-flags = Drapeaux
maint-delete-current = Supprimer la partie courante
maint-undelete-current = Récupérer la partie courante
maint-mark-current = Marquer la partie courante
maint-unmark-current = Démarquer la partie courante
maint-delete-filter = Supprimer les parties du filtre
maint-undelete-filter = Récupérer les parties du filtre
maint-mark-filter = Marquer les parties du filtre
maint-unmark-filter = Démarquer les parties du filtre
maint-delete-all = Supprimer toutes les parties
maint-undelete-all = Récupérer toutes les parties
maint-mark-all = Marquer toutes les parties
maint-unmark-all = Démarquer toutes les parties
maint-spell = Vérification orthographique
maint-operations = Opérations sur la base
maint-compact = Compacter la base
maint-sort = Trier la base
maint-eco = Classer les parties par code ECO
maint-add-elo = Ajouter les classements Elo
maint-duplicates = Supprimer les parties en doublon
maint-autoload = Chargement automatique d'une partie
maint-tags = Tags supplémentaires
maint-tag-strip = Supprimer un tag
maint-check = Vérifier les parties
maint-cleaner = Nettoyeur
maint-strip-comments = Supprimer les commentaires
maint-strip-variations = Supprimer les variantes
maint-drop-deleted = Retirer les parties supprimées du filtre
maint-cleaner-help = Le Nettoyeur exécute toutes les actions choisies sur la base courante. Les réglages actuels de l'ECO et des doublons s'appliquent.
maint-cleaner-confirm = Une fois lancée, la maintenance ne peut être arrêtée qu'entre deux étapes. Elle peut prendre beaucoup de temps. Exécuter les fonctions choisies ?
maint-notice-read-only = Cette base est en lecture seule
maint-notice-pgn = Un fichier PGN ne peut pas être modifié : enregistrez-le d'abord comme base
maint-notice-clipbase = La Clipbase n'accepte pas cette opération
maint-notice-no-current-game = Aucune partie de cette base n'est sur l'échiquier
maint-notice-nothing-to-do = Il n'y a rien à faire
maint-notice-invalid-value = La valeur n'est pas valide
maint-notice-bad-sort = Un tri demande entre un et quinze critères
maint-notice-repair-open = La base est ouverte : fermez-la avant de la réparer
maint-notice-repair-not-si4 = Choisissez le fichier .si4 de la base à réparer
maint-notice-no-pair = Il n'y a aucune paire de parties en doublon à montrer
maint-notice-flags-done =
    { $changed ->
        [one] { $changed } partie modifiée
       *[other] { $changed } parties modifiées
    }
maint-notice-header-done = L'en-tête de la base a été modifié
maint-notice-twins-found =
    { $marked ->
        [one] { $marked } partie en doublon trouvée ; { $protected } conservées par la protection
       *[other] { $marked } parties en doublon trouvées ; { $protected } conservées par la protection
    }
maint-notice-twins-none = Aucune partie en doublon n'a été trouvée
maint-notice-twins-marked =
    { $marked ->
        [one] { $marked } partie en doublon marquée pour suppression
       *[other] { $marked } parties en doublon marquées pour suppression
    }
maint-notice-interrupted = L'opération a été arrêtée ; ce qui a été fait est conservé
maint-notice-check-clean =
    { $examined ->
        [one] Aucun problème trouvé dans { $examined } partie
       *[other] Aucun problème trouvé dans { $examined } parties
    }
maint-notice-check-problems =
    { $problems ->
        [one] { $problems } partie a un problème
       *[other] { $problems } parties ont un problème
    }
maint-notice-compacted = Compactée : { $games_removed } parties et { $names_removed } noms supprimés
maint-notice-sorted =
    { $moved ->
        [one] La base a été triée ; { $moved } partie déplacée
       *[other] La base a été triée ; { $moved } parties déplacées
    }
maint-notice-filter-undeleted =
    { $removed ->
        [one] { $removed } partie supprimée retirée du filtre
       *[other] { $removed } parties supprimées retirées du filtre
    }
maint-notice-stripped = { $changed } parties réécrites, { $skipped } laissées telles quelles
maint-notice-tags-done = { $changed } parties réécrites, { $skipped } laissées telles quelles
maint-notice-tag-filtered =
    { $matched ->
        [one] Le filtre contient la { $matched } partie qui a ce tag
       *[other] Le filtre contient les { $matched } parties qui ont ce tag
    }
maint-notice-names-done = { $edits } noms modifiés dans { $games } parties
maint-notice-names-refused = L'éditeur de noms a refusé la demande
maint-notice-repaired = La base a été réparée ({ $games } parties). Les copies des fichiers d'origine sont conservées.
maint-notice-repair-failed = La réparation a échoué. Les fichiers d'origine sont intacts ; les copies faites sont conservées.
maint-notice-cleaner-done =
    { $failed ->
        [one] Le Nettoyeur a terminé ; { $failed } étape a échoué
       *[other] Le Nettoyeur a terminé ; { $failed } étapes ont échoué
    }
maint-notice-tags-shared =
    { $count ->
        [one] { $count } tag partagé
       *[other] { $count } tags partagés
    }
maint-notice-nothing-to-share = Les deux parties n'ont rien à partager
maint-notice-backups-kept = { $count } fichiers ont été copiés avant le travail et sont conservés
maint-notice-reports-stale = Les rapports ouverts affichent des données anciennes
maint-notice-busy = Une autre opération est en cours sur la liste des bases. Réessayez lorsqu'elle sera terminée
maint-confirm-mark-twins =
    { $count ->
        [one] { $count } partie en doublon sera marquée pour suppression. Continuer ?
       *[other] { $count } parties en doublon seront marquées pour suppression. Continuer ?
    }
maint-confirm-undelete-first =
    { $count ->
        [one] { $count } partie supprimée perdra sa marque de suppression avant la recherche. Continuer ?
       *[other] { $count } parties supprimées perdront leur marque de suppression avant la recherche. Continuer ?
    }
maint-confirm-undelete-all =
    { $count ->
        [one] Récupérer { $count } partie supprimée de la base ?
       *[other] Récupérer les { $count } parties supprimées de la base ?
    }
maint-confirm-compact =
    { $count ->
        [one] { $count } partie sera définitivement supprimée. Êtes-vous sûr ?
       *[other] { $count } parties seront définitivement supprimées. Êtes-vous sûr ?
    }
maint-confirm-sort =
    { $count ->
        [one] Le tri réécrit définitivement l'index de { $count } partie. Continuer ?
       *[other] Le tri réécrit définitivement l'index de { $count } parties. Continuer ?
    }
maint-confirm-strip =
    { $count ->
        [one] { $count } partie sera modifiée et cela ne peut pas être annulé. Continuer ?
       *[other] { $count } parties seront modifiées et cela ne peut pas être annulé. Continuer ?
    }
maint-confirm-tag-add =
    { $count ->
        [one] Le tag sera ajouté à { $count } partie. Continuer ?
       *[other] Le tag sera ajouté à { $count } parties. Continuer ?
    }
maint-confirm-tag-strip =
    { $count ->
        [one] Supprimer toutes les occurrences du tag de { $count } partie ? Cela ne peut pas être annulé.
       *[other] Supprimer toutes les occurrences du tag de { $count } parties ? Cela ne peut pas être annulé.
    }
maint-confirm-names =
    { $count ->
        [one] Les noms de { $count } partie au maximum seront modifiés définitivement. Continuer ?
       *[other] Les noms de { $count } parties au maximum seront modifiés définitivement. Continuer ?
    }
maint-confirm-repair = L'index et le fichier de noms seront reconstruits. Des copies des originaux sont faites à côté d'eux et conservées. Continuer ?
maint-confirm-cleaner = Le Nettoyeur exécute les étapes choisies et certaines d'entre elles ne peuvent pas être annulées. Continuer ?
maint-confirm-share-tags =
    { $count ->
        [one] { $count } tag sera copié entre les deux parties. Continuer ?
       *[other] { $count } tags seront copiés entre les deux parties. Continuer ?
    }
maint-confirm-weak-twins = Les critères sont peu stricts. Continuer ?
maint-confirm-backup = Copier d'abord les trois fichiers de la base
maint-weak-no-moves = Les coups ne sont pas comparés et les couleurs, l'événement, le lieu, l'année ou le mois ne sont pas tous exigés : beaucoup de parties qui ne sont pas des doublons risquent d'être marquées.
maint-weak-few-fields = Moins de deux critères parmi le lieu, la ronde et l'année sont exigés : les critères sont peu stricts.
maint-cleaner-step-players = Orthographe des noms de joueurs
maint-cleaner-step-events = Orthographe des noms d'événements
maint-cleaner-step-sites = Orthographe des noms de lieux
maint-cleaner-step-rounds = Orthographe des noms de rondes
maint-cleaner-step-eco = Classification ECO
maint-cleaner-step-elo = Ajouter les classements Elo
maint-cleaner-step-twins = Marquer les parties en doublon
maint-cleaner-step-compact-names = Compacter le fichier de noms
maint-cleaner-step-compact-games = Compacter le fichier de parties
maint-cleaner-step-tree = Remplir le cache de l'arbre
maint-cleaner-status-done = Terminée
maint-cleaner-status-skipped = Ignorée
maint-cleaner-status-interrupted = Interrompue
maint-cleaner-status-failed = Échouée
maint-cleaner-detail-no-spelling = Aucun fichier d'orthographe n'est chargé
maint-cleaner-detail-no-elo = Le fichier d'orthographe n'a aucun classement
maint-cleaner-detail-no-eco-book = Aucun livre ECO n'est chargé
maint-cleaner-detail-stale = Les fichiers ont changé en dehors du programme
maint-cleaner-detail-failed = L'étape a échoué
maint-cleaner-detail-stopped-before = Arrêté avant cette étape
maint-check-cause-index = L'entrée de l'index ne peut pas être lue
maint-check-cause-record = L'enregistrement de la partie ne peut pas être lu
maint-check-cause-decode = La partie ne peut pas être décodée
maint-check-cause-names = Un nom de la partie est manquant
maint-check-cause-illegal-move = Un coup de la partie n'est pas légal
maint-repair-backup-kept = Copie de l'original conservée dans { $path }

# ---- window M7-1c: labels of the forms and the window ----
maint-ui-refresh = Actualiser
maint-ui-close = Fermer
maint-ui-stop = Arrêter
maint-ui-working = Travail en cours...
maint-ui-counting = Comptage de la base...
maint-ui-no-base = Aucune base n'est ouverte. La réparation d'une base fermée est disponible ci-dessous.
maint-ui-info = Base
maint-ui-edit = Modifier
maint-ui-apply = Appliquer
maint-ui-confirm = Veuillez confirmer
maint-ui-state = État
maint-ui-state-rw = lecture et écriture
maint-ui-state-ro = lecture seule (cette session)
maint-clipbase = Clipbase
maint-count-percent = { $count } ({ $percent } %)
maint-range = { $low }-{ $high } ({ $mean })
maint-range-empty = -
maint-flag-entry = { $letter } : { $name }
maint-more = { $count } de plus
maint-scope-all = Toutes les parties
maint-scope-filter = Les parties du filtre
maint-open-checker = Vérificateur de doublons
maint-repair = Réparer la base
maint-names-editor = Éditeur de noms
maint-spell-players = Joueurs
maint-spell-events = Événements
maint-spell-sites = Lieu
maint-spell-rounds = Rondes
maint-flag-delete = Supprimée
maint-flag-white-opening = Ouverture des Blancs
maint-flag-black-opening = Ouverture des Noirs
maint-flag-middlegame = Milieu de partie
maint-flag-endgame = Finale
maint-flag-novelty = Nouveauté
maint-flag-pawn-structure = Structure de pions
maint-flag-tactics = Tactique
maint-flag-kingside = Aile roi
maint-flag-queenside = Aile dame
maint-flag-brilliancy = Spectaculaire
maint-flag-blunder = Gaffe
maint-flag-user = Utilisateur
maint-flag-custom = Personnalisé { $number }
maint-flag-custom-described = { $description } ({ $number })
maint-compact-name-file = Fichier de noms
maint-compact-game-file = Fichier de parties
maint-compact-players = Joueurs
maint-compact-events = Événements
maint-compact-sites = Lieu
maint-compact-rounds = Rondes
maint-compact-names-col = Noms
maint-compact-unused = Inutilisés
maint-compact-games-col = Parties
maint-compact-size = Taille (Kio)
maint-compact-current = État actuel
maint-compact-after = Après compactage
maint-compact-names = Compacter le fichier de noms
maint-compact-games = Compacter le fichier de parties
maint-compact-names-clean = Il n'y a aucun nom inutilisé : le fichier de noms est déjà entièrement compact.
maint-compact-games-clean = Le fichier de parties est déjà entièrement compact.
maint-sort-criteria = Critères
maint-sort-none = (aucun)
maint-sort-add = Ajouter un critère
maint-sort-common = Tris courants
maint-sort-common-1 = Année, mois, lieu, événement, date, ronde
maint-sort-common-2 = Année, événement, date, ronde
maint-sort-common-3 = ECO, classement
maint-sort-remove-last = Retirer le dernier
maint-sort-clear = Effacer
maint-sort-reverse = Inverser l'ordre
maint-sort-compact-after = Compacter les parties ensuite
maint-sort-note = Le tri réécrit définitivement l'index. Le fichier de parties reste désordonné jusqu'à son compactage, ce qui ralentit les recherches.
maint-sort-go = Trier
maint-sort-key-date = Date
maint-sort-key-year = Année
maint-sort-key-event = Événement
maint-sort-key-site = Lieu
maint-sort-key-round = Ronde
maint-sort-key-white = Blancs
maint-sort-key-black = Noirs
maint-sort-key-eco = ECO
maint-sort-key-result = Résultat
maint-sort-key-length = Longueur
maint-sort-key-rating = Classement
maint-sort-key-welo = Elo des Blancs
maint-sort-key-belo = Elo des Noirs
maint-sort-key-country = Pays
maint-sort-key-month = Mois
maint-sort-key-deleted = Supprimée
maint-sort-key-eventdate = Date de l'événement
maint-sort-key-variations = Variantes
maint-sort-key-comments = Commentaires
maint-twins-note = Pour être des doublons, les parties doivent avoir les mêmes joueurs et répondre aux autres critères ci-dessous. Il vaut mieux corriger d'abord l'orthographe des noms.
maint-twins-criteria = Critères
maint-twins-names-exact = Noms de joueurs exacts
maint-twins-names-four = Les quatre premières lettres seulement
maint-twins-colors = Mêmes couleurs
maint-twins-event = Même événement
maint-twins-site = Même lieu
maint-twins-round = Même ronde
maint-twins-year = Même année
maint-twins-month = Même mois
maint-twins-day = Même jour
maint-twins-result = Même résultat
maint-twins-eco = Même code ECO
maint-twins-moves = Mêmes coups
maint-twins-which-games = Quelles parties
maint-twins-scope-all = Toutes les parties
maint-twins-scope-filter = Les parties du filtre
maint-twins-when-deleting = Lors de la suppression
maint-twins-skip-short = Ignorer les parties courtes (moins de 5 coups)
maint-twins-undelete-first = Récupérer d'abord toutes les parties (cela efface vos propres marques de suppression)
maint-twins-set-filter = Mettre dans le filtre les doublons à supprimer
maint-twins-keep-commented = Toujours conserver les parties commentées
maint-twins-keep-variations = Toujours conserver les parties avec variantes
maint-twins-which-delete = Laquelle supprimer
maint-twins-delete-shorter = La partie la plus courte
maint-twins-delete-lower = Le plus petit numéro de partie
maint-twins-delete-higher = Le plus grand numéro de partie
maint-twins-defaults = Valeurs par défaut
maint-twins-go = Trouver les doublons
maint-checker-title = Vérificateur de parties en doublon
maint-checker-position = Paire { $position } sur { $total }
maint-checker-game = Partie { $game }
maint-checker-deleted = Supprimée
maint-checker-comparing = Comparaison des parties...
maint-checker-too-large = Les parties sont trop grandes pour être comparées.
maint-checker-share = Partager les tags...
maint-checker-undelete-all = Récupérer toutes les parties
maint-checker-delete-twins = Supprimer les doublons...
maint-cleaner-go = Exécuter
maint-cleaner-report = Rapport
maint-cleaner-step-unknown = Étape inconnue
maint-check-all = Vérifier toutes les parties
maint-check-filter = Vérifier les parties du filtre
maint-check-summary = { $examined } parties examinées, { $problems } avec un problème
maint-check-item = Partie { $game } : { $cause }
maint-strip-title = Supprimer les commentaires ou les variantes
maint-strip-note = La suppression des commentaires ou des variantes ne peut pas être annulée.
maint-strip-go = Supprimer
maint-tags-list = Lister les tags
maint-tags-filter = Filtrer par le tag
maint-tags-interrupted = La recherche a été arrêtée : la liste et les comptes ne sont pas corrects.
maint-tags-add = Ajouter un tag
maint-tags-name = Nom du tag
maint-tags-value = Valeur
maint-tags-add-go = Ajouter le tag
maint-tags-note = Le nom ne contient que des lettres, des chiffres et des traits de soulignement. Ajouter des tags fait grossir le fichier de parties : l'espace n'est récupéré qu'au compactage.
maint-names-type = Type de nom à modifier
maint-names-kind-player = Joueur
maint-names-kind-event = Événement
maint-names-kind-site = Lieu
maint-names-kind-round = Ronde
maint-names-kind-rating = Classement
maint-names-kind-date = Date
maint-names-kind-event-date = Date de l'événement
maint-names-games = Parties à modifier
maint-names-scope-tournament = Uniquement les parties du tournoi courant
maint-names-replace = Remplacer
maint-names-with = Par
maint-names-player = Joueur
maint-names-elo = Classement
maint-names-old-date = Remplacer (AAAA.MM.JJ, * pour n'importe laquelle)
maint-names-new-date = Par (AAAA.MM.JJ)
maint-names-pattern = Correspondance par motif (* et ?)
maint-names-go = Remplacer
maint-autoload-number = Numéro de partie (0 pour aucune)
maint-autoload-none = Aucune
maint-autoload-first = Première
maint-autoload-current = Courante
maint-autoload-last = Dernière
maint-repair-note = Choisissez le fichier .si4 d'une base qui n'est pas ouverte. L'index et le fichier de noms sont reconstruits ; des copies des originaux sont faites et conservées.
maint-repair-none = Aucun fichier choisi
maint-repair-choose = Choisir un fichier...
maint-repair-dialog-title = Choisir la base à réparer
maint-repair-file-filter = Bases Scid (.si4)
maint-repair-drop = Supprimer aussi les entrées dont la partie ne peut pas être lue
maint-repair-go = Réparer
maint-type-0 = Inconnu
maint-type-1 = Base temporaire
maint-type-2 = Clipbase
maint-type-3 = Fichier PGN
maint-type-4 = Mes parties
maint-type-5 = Grande base
maint-type-6 = Échecs par correspondance
maint-type-7 = Échecs par ordinateur
maint-type-8 = Index de parties
maint-type-9 = Collection d'un joueur
maint-type-10 = Tournoi
maint-type-11 = Internet
maint-type-12 = Parties de GM
maint-type-13 = Parties de MI
maint-type-14 = Parties de blitz
maint-type-15 = Tactique
maint-type-16 = Finales
maint-type-17 = Ouvertures pour les Blancs
maint-type-18 = Ouvertures pour les Noirs
maint-type-19 = Ouvertures pour les deux couleurs
maint-type-20 = Théorie : 1.c4
maint-type-21 = Théorie : 1.d4
maint-type-22 = Théorie : 1.d4 d5
maint-type-23 = Théorie : gambit dame refusé
maint-type-24 = Théorie : défense slave
maint-type-25 = Théorie : 1.d4 Nf6
maint-type-26 = Théorie : 1.e4
maint-type-27 = Théorie : sicilienne
maint-type-28 = Théorie : sicilienne 1.e4 c5 2.Nf3 d6 3.d4
maint-type-29 = Théorie : Caro-Kann
maint-type-30 = Théorie : française
maint-type-31 = Théorie : parties ouvertes
maint-custom-note = Chaque drapeau a une description de 8 caractères au maximum ; sa première lettre apparaît dans la liste des parties.
