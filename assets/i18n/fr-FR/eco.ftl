# The ECO tools (spec M5-7b): the ECO browser, the classification of a
# database, "Identify opening" and "Find novelty". The equivalents of the
# texts of Scid are in `english.tcl` (WindowsECO, ToolsMaintClass, GameDeepest,
# GameNovelty, Classify*, ECO*, Novelty*).

menu-game-identify-opening = Identifier l'ouverture
menu-game-novelty = Trouver la nouveauté...
menu-tools-eco-browser = Navigateur ECO...
menu-tools-eco-classify = Classer les parties par ECO...

# The translation of the names of the openings: one `from => to` per line. As
# in Scid, the pairs act from the last to the first: the single words are at
# the bottom and act first, and the word-order corrections, which match the
# text once it is already in French, are at the top and act last. A word that
# is part of another one (`Open`, `Opening`) comes before it.
eco-glossary =
    King's Gambit => Gambit du Roi
    Queen's Gambit => Gambit de la Dame
    Main Line => Ligne principale
    Sicilian Défense => Défense sicilienne
    French Défense => Défense française
    Caro-Kann Défense => Défense Caro-Kann
    Dutch Défense => Défense hollandaise
    Slav Défense => Défense slave
    Alekhine Défense => Défense Alekhine
    Pirc Défense => Défense Pirc
    Scandinavian Défense => Défense scandinave
    Philidor Défense => Défense Philidor
    Benoni Défense => Défense Benoni
    Modern Défense => Défense moderne
    English Défense => Défense anglaise
    English Ouverture => Ouverture anglaise
    Reti Ouverture => Ouverture Réti
    Bird's Ouverture => Ouverture Bird
    Polish Ouverture => Ouverture polonaise
    Hungarian Ouverture => Ouverture hongroise
    Exchange Variante => Variante d'échange
    Classical Variante => Variante classique
    Modern Variante => Variante moderne
    Open Variante => Variante ouverte
    Closed Variante => Variante fermée
    London Système => Système de Londres
    Colle Système => Système Colle
    Defence => Défense
    Defense => Défense
    Attack => Attaque
    Variation => Variante
    Opening => Ouverture
    System => Système
    Accepted => accepté
    Declined => refusé

eco-close = Fermer
eco-stop = Arrêter

eco-browser-title = Navigateur ECO
eco-browser-all = Toutes les sections ECO
eco-browser-section = Section ECO { $code }
eco-browser-code = Code ECO { $code }
eco-browser-summary = { $games } parties : +{ $white } ={ $draw } -{ $black } ({ $whole },{ $tenth } %)
eco-browser-counting = Comptage des parties...
eco-browser-base = Base { $name } ({ $classified } parties classées sur { $total })
eco-browser-no-bars = Rien en dessous de ce code : les ouvertures du fichier ECO sont listées.
eco-browser-up = Remonter
eco-browser-search = Rechercher
eco-browser-search-placeholder = Rechercher une ouverture par son nom ou son code
eco-browser-scope-all = Toutes les parties
eco-browser-scope-filter = Seulement le filtre
eco-browser-no-book = Aucun fichier ECO n'est chargé.
eco-browser-load-file = Charger un fichier ECO...
eco-browser-no-entries = Le fichier ECO n'a aucune ouverture ici.
eco-browser-truncated = Seules les { $count } premières ouvertures sont affichées.
eco-browser-list-all = Ouvertures du fichier ECO (cliquez sur l'une d'elles pour importer sa ligne)
eco-browser-list-node = Ouvertures de ce code (cliquez sur l'une d'elles pour importer sa ligne)
eco-browser-found = Ouvertures qui contiennent « { $text } » (cliquez sur l'une d'elles pour importer sa ligne)

eco-classify-title = Classer les parties par ECO
eco-classify-base = Base { $name } ({ $games } parties)
eco-classify-which = Parties à classer
eco-classify-new = Seulement les parties qui n'ont pas encore de code ECO
eco-classify-all = Toutes les parties (écrase les anciens codes ECO)
eco-classify-filter = Seulement les parties du filtre ({ $count })
eco-classify-year = Toutes les parties jouées durant la dernière année
eco-classify-month = Toutes les parties jouées durant le dernier mois
eco-classify-since = Parties jouées depuis
eco-classify-since-placeholder = AAAA.MM.JJ
eco-classify-invalid-date = Saisissez une date qui commence par l'année, comme 2020.01.31.
eco-classify-codes = Codes ECO à utiliser
eco-classify-basic = Codes de base seulement (« B12 »)
eco-classify-extended = Extensions (« B12j »)
eco-classify-preview = Aperçu
eco-classify-run = Classer
eco-classify-no-book = Aucun fichier ECO n'est chargé. Chargez-en un d'abord dans le navigateur ECO.
eco-classify-read-only = Cette base ne peut pas être écrite : seul l'aperçu est disponible.
eco-classify-progress = Classement : { $percent } %
eco-classify-preview-done = { $classified } parties examinées : { $changed } changeraient.
eco-classify-done = { $classified } parties classées : { $changed } modifiées, { $written } écrites.
eco-classify-stopped = Interrompu : { $classified } parties examinées, { $written } écrites.
eco-classify-unreadable = { $count } parties n'ont pas pu être lues.
eco-classify-error = Le classement s'est arrêté : { $reason }

eco-novelty-title = Trouver la nouveauté
eco-novelty-help = Trouve le premier coup de cette partie qu'aucune autre partie de la base choisie n'a joué.
eco-novelty-database = Base
eco-novelty-older = Seulement les parties plus anciennes (avant { $date })
eco-novelty-find = Trouver la nouveauté
eco-novelty-searching = Recherche : { $percent } %
eco-novelty-found = Nouveauté : { $move }
eco-novelty-none = Aucune nouveauté n'a été trouvée dans cette partie.
eco-novelty-stopped = Recherche de nouveauté interrompue.
eco-novelty-non-standard = Cette partie commence par une position qui lui est propre : il n'y a pas de recherche de nouveauté.
eco-novelty-failed = La recherche a échoué : une partie de la base ne peut pas être lue.
eco-novelty-empty = La partie n'a aucun coup.

eco-notice-no-book = Aucun fichier ECO n'est chargé.
eco-notice-opening = Ouverture { $eco } : { $name } (après le demi-coup { $ply })
eco-notice-no-opening = Aucune position de cette partie n'est dans le fichier ECO.
eco-notice-preview = Aperçu ECO : { $classified } parties examinées, { $changed } changeraient.
eco-notice-classified = Classement ECO : { $classified } parties examinées, { $changed } modifiées, { $written } écrites.
eco-notice-classify-stopped = Classement ECO interrompu : { $classified } parties examinées, { $written } écrites.
eco-notice-read-only = Cette base ne peut pas être écrite : seul l'aperçu est possible.
eco-notice-novelty = Nouveauté : { $move }
eco-notice-no-novelty = Aucune nouveauté n'a été trouvée dans cette partie.
eco-notice-novelty-stopped = Recherche de nouveauté interrompue.
eco-notice-novelty-non-standard = Cette partie commence par une position qui lui est propre : il n'y a pas de recherche de nouveauté.
eco-notice-novelty-failed = La recherche de nouveauté a échoué : une partie de la base ne peut pas être lue.
eco-notice-line-failed = Les coups de cette ouverture n'ont pas pu être joués.
