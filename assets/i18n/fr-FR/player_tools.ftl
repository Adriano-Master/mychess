# Players, tournaments and the spelling file (spec M6-3, slice c).
menu-group-lichess = Lichess
menu-group-fics = FICS
menu-group-players = Joueurs
menu-stats-find-players = Recherche de joueurs...
menu-stats-find-tournaments = Recherche de tournois...
menu-stats-player-info = Informations sur le joueur...
menu-stats-spell = Vérifier l'orthographe des noms
menu-stats-spell-player = Noms de joueurs...
menu-stats-spell-event = Noms d'événements...
menu-stats-spell-site = Noms de lieux...
menu-stats-spell-round = Noms de rondes...
menu-stats-add-elo = Ajouter les classements Élo...
menu-file-load-spelling = Charger un fichier d'orthographe...
menu-file-reload-spelling = Recharger le fichier d'orthographe
menu-file-unload-spelling = Décharger le fichier d'orthographe
menu-file-cancel-spelling-load = Annuler le chargement du fichier d'orthographe
action-player-finder = Afficher ou masquer la recherche de joueurs
action-tournament-finder = Afficher ou masquer la recherche de tournois
action-player-info = Informations sur le joueur
file-dialog-open-spelling = Ouvrir un fichier d'orthographe
file-filter-spelling = Fichiers d'orthographe (.ssp, .ssp.gz)

# Common bits of the windows.
ptools-close = Fermer
ptools-stop = Arrêter
ptools-defaults = Valeurs par défaut
ptools-update = Mettre à jour
ptools-progress = { $done } sur { $total }
ptools-from-to = à

# Player finder (Scid: "Player Finder").
pfinder-title = Recherche de joueurs
pfinder-title-file = Recherche de joueurs : { $file }
pfinder-title-count = { $count ->
    [one] { $file }, 1 joueur
   *[other] { $file }, { $count } joueurs
}
pfinder-col-rank = #
pfinder-col-games = Parties
pfinder-col-oldest = La plus ancienne
pfinder-col-newest = La plus récente
pfinder-col-country = Pays
pfinder-col-elo = Élo
pfinder-col-name = Nom
pfinder-games = Parties
pfinder-player = Joueur
pfinder-elo = Élo
pfinder-list-size = Taille de la liste
pfinder-country = Pays
pfinder-country-tip = no : aucune colonne. yes : le pays de tout le monde. Ou le début d'un code, comme FRA.
pfinder-elo-tip = Le classement le plus élevé de la base. Certains viennent du fichier d'orthographe (estimés).
pfinder-building = Lecture de la base
pfinder-no-base = Ouvrez une base pour lister ses joueurs.
pfinder-empty = Aucun joueur ne correspond.
pfinder-shown = { $count ->
    [one] 1 joueur listé
   *[other] { $count } joueurs listés
}
finder-no-base = Il n'y a aucune base à lister.
finder-stale = La base a changé pendant la constitution de la liste ; redemandez-la.
finder-failed = La liste n'a pas pu être constituée.
tmt-filtered = { $games ->
    [one] Le filtre contient la seule partie du tournoi.
   *[other] Le filtre contient les { $games } parties du tournoi.
}

# Tournament finder (Scid: "Tournaments").
tmt-title = Tournois
tmt-title-file = Tournois : { $file }
tmt-title-player = Tournois : { $player } - { $file }
tmt-col-rank = #
tmt-col-date = Date
tmt-col-players = Joueurs
tmt-col-games = Parties
tmt-col-elo = Élo
tmt-col-event = Événement
tmt-col-site = Lieu
tmt-col-winner = Vainqueur
tmt-col-second = Deuxième
tmt-games = Parties
tmt-players = Joueurs
tmt-mean-elo = Élo moyen
tmt-date = Date
tmt-event = Événement
tmt-site = Lieu
tmt-player = Joueur
tmt-country = Pays
tmt-list-size = Taille de la liste
tmt-none = Aucun tournoi correspondant n'a été trouvé.
tmt-no-base = Ouvrez une base pour chercher ses tournois.
tmt-running = Recherche des tournois
tmt-crosstable = Tableau croisé
tmt-show-in-filter = Afficher dans le filtre
tmt-load-first = Charger la première partie
tmt-select-tip = Cliquez sur un tournoi, puis choisissez ce qu'il faut en faire. Un double clic ouvre son tableau croisé.
tmt-shown = { $count ->
    [one] 1 tournoi
   *[other] { $count } tournois
}

# Player information (Scid: "Player Information").
pinfo-title = Informations sur le joueur
pinfo-title-name = Informations sur le joueur : { $name }
pinfo-empty = Choisissez un joueur dans la recherche de joueurs ou dans les informations de la partie.
pinfo-no-base = Ouvrez une base pour voir les statistiques d'un joueur.
pinfo-working = Comptage des parties
pinfo-stale = Mise à jour...
pinfo-no-games = 0 partie
pinfo-not-in-base = Ce nom n'est pas dans la base.
pinfo-no-spelling = Aucun fichier d'orthographe n'est chargé, il n'y a donc ni titre, ni pays, ni biographie.
pinfo-approximate = Données approximatives : le nom ne fait que commencer comme celui du joueur.
pinfo-candidates = Correspondances possibles : { $names }
pinfo-title-label = Titre
pinfo-country-label = Pays
pinfo-born = Naissance
pinfo-peak = Élo maximal
pinfo-peak-estimate = { $peak } (estimé)
pinfo-bio = Biographie
pinfo-fide = Profil FIDE
pinfo-games = { $count ->
    [one] 1 partie
   *[other] { $count } parties
}
pinfo-dates = { $first }  à  { $last }
pinfo-filter-games = { $count ->
    [one] Filtre : 1 partie
   *[other] Filtre : { $count } parties
}
pinfo-legend = Gagnées / Perdues / Nulles
pinfo-won = Gagnées
pinfo-lost = Perdues
pinfo-drawn = Nulles
pinfo-all = Toutes les parties
pinfo-filter = Parties du filtre
pinfo-against = Contre { $name }
pinfo-total = Total
pinfo-white = Blancs
pinfo-black = Noirs
pinfo-openings-white = Ouvertures les plus fréquentes avec les Blancs
pinfo-openings-black = Ouvertures les plus fréquentes avec les Noirs
pinfo-rating-history = Évolution du classement
pinfo-lookup = Rechercher un nom
pinfo-tournaments = Tournois
pinfo-edit-ratings = Modifier les classements
pinfo-edit-name = Modifier le nom
pinfo-later-tip = Disponible avec l'éditeur de noms, dans une version ultérieure.
pinfo-recent = Joueurs récents
pinfo-no-player = Il n'y a aucun joueur à rechercher.
pinfo-bad-link = Ce lien n'est pas l'un de ceux de la fenêtre.
pinfo-no-fide = Les notes de ce joueur n'indiquent aucun profil FIDE.
pinfo-fide-failed = Le navigateur web n'a pas pu être démarré.
pinfo-filter-set = { $games ->
    [one] Le filtre contient 1 partie.
   *[other] Le filtre contient { $games } parties.
}

# Spelling file and the name checker (Scid: "Spellcheck").
spell-title = Vérification orthographique
spell-title-kind = Vérification orthographique : { $kind }
spell-kind-player = noms de joueurs
spell-kind-event = noms d'événements
spell-kind-site = noms de lieux
spell-kind-round = noms de rondes
spell-col-apply = Appliquer
spell-col-old = Nom dans la base
spell-col-new = Nom correct
spell-col-games = Parties
spell-col-life = Vie
spell-ambiguous = Ambigus
spell-ambiguous-tip = Affiche aussi les noms auxquels plus d'un nom correct correspond. Ils ne sont jamais cochés.
spell-surnames = Noms de famille
spell-surnames-tip = Examine aussi les noms qui ne sont qu'un nom de famille.
spell-select-all = Tout cocher
spell-select-none = Tout décocher
spell-find-placeholder = Rechercher dans la liste
spell-copy-text = Copier comme texte
spell-rescan = Analyser de nouveau
spell-apply = Appliquer les corrections
spell-ambiguous-mark = ambigu
spell-found = { $count ->
    [one] 1 correction trouvée ({ $kind }).
   *[other] { $count } corrections trouvées ({ $kind }).
}
spell-ticked = { $ticked } cochés sur { $total }
spell-scanning = Recherche des corrections
spell-reading = Lecture du fichier d'orthographe
spell-writing = Écriture des corrections
spell-empty = Aucune correction n'a été trouvée.
spell-partial = L'analyse a été arrêtée : la liste est partielle.
spell-read-only = Cette base ne peut pas être modifiée.
spell-confirm = Veuillez confirmer l'application des corrections. Cette opération est irréversible.
spell-confirm-yes = Appliquer les corrections
spell-loaded = Fichier d'orthographe chargé : { $players } joueurs, { $events } événements, { $sites } lieux, { $rounds } rondes.
spell-read-error = Le fichier d'orthographe n'a pas pu être lu : { $reason }
spell-error-not-a-file = ce n'est pas un fichier
spell-error-too-large = il est trop volumineux
spell-error-gzip = les données compressées sont endommagées
spell-error-unclosed-quote = un en-tête de section à la ligne { $line } a un guillemet non fermé
spell-error-cancelled = la lecture a été annulée
spell-not-loaded = Aucun fichier d'orthographe n'est chargé. Vous pouvez en charger un depuis le menu Fichier.
spell-no-elo = Le fichier d'orthographe n'a aucun classement Élo (lignes %Elo). Chargez un fichier qui en a.
spell-no-base = Il n'y a aucune base sur laquelle travailler.
spell-none-valid = Aucune correction valide n'a été trouvée.
spell-interrupted = Arrêté avant la fin.
spell-done = { $names ->
    [one] 1 nom ({ $kind }) apparaissant { $times } fois au total a été corrigé.
   *[other] { $names } noms ({ $kind }) apparaissant { $times } fois au total ont été corrigés.
}
spell-done-skipped = { $count ->
    [one] 1 changement de nom de joueur a été ignoré en raison de l'âge du joueur ou de la date de la partie.
   *[other] { $count } changements de nom de joueur ont été ignorés en raison de l'âge du joueur ou de la date de la partie.
}
spell-not-found = { $count ->
    [one] 1 nom n'était plus dans la base.
   *[other] { $count } noms n'étaient plus dans la base.
}
spell-game-not-refreshed = Les balises de la partie à l'écran affichent encore les anciens noms ; rechargez la partie.

# Add Elo (Scid: "Add Elo ratings").
spell-add-elo = Ajouter les classements Élo
spell-elo-description = Ajoute l'Élo des joueurs aux parties, à partir des informations du fichier d'orthographe (classements).
spell-elo-overwrite = Écraser les classements existants
spell-elo-scope = Ajouter les classements à
spell-elo-all = Toutes les parties
spell-elo-filter = Parties du filtre
spell-elo-plan = Vérifier
spell-elo-planning = Calcul de ce qui changerait
spell-elo-planned = { $games ->
    [one] { $ratings } classements seraient ajoutés à 1 partie.
   *[other] { $ratings } classements seraient ajoutés à { $games } parties.
}
spell-elo-add = Ajouter les classements
spell-elo-writing = Écriture des classements
spell-elo-done = { $games ->
    [one] { $ratings } classements Élo ont été ajoutés à 1 partie.
   *[other] { $ratings } classements Élo ont été ajoutés à { $games } parties.
}
spell-elo-nothing = Il n'y a rien à ajouter.
menu-group-statistics = Statistiques et graphiques
