# The tournament between engines (spec M8-2b). The Scid's texts are in
# `comp.tcl` (Computer Tournament) and `english.tcl`.

action-tournament-engines = Tournoi entre moteurs
menu-play-tournament = Tournoi entre moteurs...
menu-play-tournament-resume = Reprendre un tournoi...
menu-play-tournament-panel = Panneau du tournoi
pane-tournament = Tournoi

tournament-title = Tournoi entre moteurs
tournament-yes = Oui
tournament-no = Non
tournament-start = Démarrer
tournament-resume = Reprendre un tournoi...
tournament-new = Nouveau tournoi...
tournament-none = Il n'y a aucun tournoi. Démarrez-en un nouveau ou reprenez-en un enregistré.

tournament-section-participants = Participants
tournament-section-tournament = Tournoi
tournament-section-time = Temps
tournament-section-opening = Ouvertures
tournament-section-engines = Moteurs
tournament-section-adjudication = Adjudication
tournament-section-failures = Défaillances
tournament-section-recording = Enregistrement

tournament-add = Ajouter un moteur
tournament-duplicate = Dupliquer
tournament-remove = Supprimer
tournament-configure-engines = Configurer les moteurs...
tournament-no-engine = Aucun moteur n'est enregistré. Ajoutez des moteurs dans la fenêtre Moteurs.
tournament-engine-gone = (moteur introuvable)
tournament-options-hint = Options : Nom=Valeur; Nom=Valeur

tournament-name = Nom
tournament-site = Lieu
tournament-scheduling = Format
tournament-sched-round-robin = Toutes rondes
tournament-sched-carousel = Carrousel
tournament-sched-gauntlet = Un contre tous
tournament-tested = Moteur testé
tournament-cycles = Parties par paire

tournament-time-mode = Limite
tournament-time-clock = Pendule avec incrément
tournament-time-movetime = Temps par coup
tournament-time-depth = Profondeur fixe
tournament-time-nodes = Nombre de nœuds fixe
tournament-base = Temps de base
tournament-increment = Incrément
tournament-movetime = Temps par coup
tournament-leeway = Tolérance
tournament-depth = Profondeur
tournament-nodes = Nœuds
tournament-depth-limit = Plafond par coup
tournament-margin = Marge du watchdog
tournament-unit-seconds = secondes
tournament-unit-percent = %
tournament-unit-plies = demi-coups
tournament-unit-cp = centipions
tournament-unit-mb = Mio
tournament-estimate = { $games ->
    [one] { $games } partie, au plus { $time }
   *[other] { $games } parties, au plus { $time }
}

tournament-opening = Les parties commencent à
tournament-open-initial = La position initiale
tournament-open-current = La position actuelle
tournament-open-current-first = La position actuelle, première partie seulement
tournament-open-book = Une bibliothèque
tournament-open-suite = Une série d'ouvertures
tournament-book-file = Fichier de la bibliothèque
tournament-book-pick = Coup de la bibliothèque
tournament-book-weighted = Aléatoire pondéré
tournament-book-best = Meilleur coup
tournament-book-limit = Demi-coups de bibliothèque (vide : sans limite)
tournament-suite-file = Fichier de la série
tournament-suite-order = Ordre
tournament-suite-sequential = Dans l'ordre
tournament-suite-random = Aléatoire
tournament-suite-plies = Demi-coups pris dans chaque partie
tournament-pair-openings = Même ouverture pour les deux parties d'une paire
tournament-seed = Graine (0 : une nouvelle)
tournament-choose-file = Choisir un fichier...
tournament-clear-file = Effacer
tournament-no-file = Aucun fichier choisi
tournament-suite-dialog-title = Choisissez une série d'ouvertures
tournament-suite-filter = Fichiers EPD et PGN

tournament-ponder = Réfléchir sur le temps de l'adversaire (ponder)
tournament-restart-each = Redémarrer les moteurs avant chaque partie
tournament-hash = Hash (vide : comme enregistré)
tournament-threads = Threads (vide : comme enregistré)

tournament-adj-resign = Adjuger une partie gagnée
tournament-adj-draw = Adjuger une partie nulle
tournament-adj-max-plies = Nulle à un nombre de demi-coups
tournament-adj-cp = Score
tournament-adj-moves = Coups consécutifs
tournament-adj-after = Après le coup
tournament-adj-plies = Demi-coups
tournament-adj-both = Les deux moteurs doivent être d'accord
tournament-adj-tablebase = Adjuger avec la table de finales Syzygy
tournament-adj-tb-pieces = Jusqu'à ce nombre de pièces
tournament-unit-pieces = pièces

tournament-time-loss = Une partie perdue au temps
tournament-time-loss-loss = Compte comme une défaite
tournament-time-loss-replay = Est rejouée
tournament-retries = Nombre de fois qu'une partie interrompue est rejouée
tournament-max-failures = Défaillances avant que le tournoi attende une décision

tournament-comment-score = Commentaire d'évaluation
tournament-score-eval = [%eval]
tournament-score-pct = Entre crochets
tournament-score-text = Texte simple
tournament-score-none = Aucun
tournament-comment-clock = Pendule à chaque coup
tournament-comment-time = Temps de chaque coup
tournament-claim-draws = Nulle par répétition et par la règle des 50 coups

tournament-resume-title = Reprendre un tournoi
tournament-resume-none = Il n'y a aucun tournoi inachevé.
tournament-resume-progress = { $played } parties sur { $total }

tournament-tab-live = En direct
tournament-tab-pairings = Appariements
tournament-tab-standings = Classement
tournament-tab-cross = Tableau croisé
tournament-tab-log = Journal

tournament-pause = Pause
tournament-continue = Continuer
tournament-stop-after = Arrêter après cette partie
tournament-abort = Terminer
tournament-leave = Quitter
tournament-close = Fermer
tournament-restart = Nouveau tournoi...
tournament-open-pgn = Ouvrir le PGN comme base
tournament-skip-current = Passer la partie
tournament-adj-white = Les Blancs gagnent
tournament-adj-black = Les Noirs gagnent
tournament-adj-draw-result = Nulle
tournament-progress = { $done } parties sur { $total }
tournament-summary-winners = Vainqueurs : { $winners }

tournament-phase-running = En cours
tournament-phase-pausing = Mise en pause après le coup
tournament-phase-paused = En pause
tournament-phase-decision = En attente d'une décision
tournament-phase-stopped = Arrêté après une partie
tournament-phase-finished = Terminé
tournament-phase-aborted = Interrompu

tournament-live-none = Aucune partie n'est en cours.
tournament-live-preparing = Démarrage des moteurs...
tournament-live-game = Partie { $number }, tentative { $attempt }

tournament-to-front = Faire passer en tête
tournament-skip = Passer
tournament-redo = Rejouer
tournament-status-pending = En attente
tournament-status-playing = En cours
tournament-status-played = { $result } ({ $how })
tournament-status-replaced = Remplacée : { $result }
tournament-status-skipped = Passée
tournament-status-withdrawn = Retiré

tournament-term-normal = normale
tournament-term-time = perte au temps
tournament-term-rules = infraction aux règles
tournament-term-abandoned = abandonnée
tournament-term-adjudication = adjudication
tournament-term-unterminated = inachevée

tournament-col-rank = #
tournament-col-name = Nom
tournament-col-played = J
tournament-col-wins = V
tournament-col-draws = N
tournament-col-losses = D
tournament-col-points = Pts
tournament-col-percent = %
tournament-col-sb = SB
tournament-col-withdrawn = retiré

tournament-export = Exporter
tournament-export-csv = CSV
tournament-export-text = Texte
tournament-export-markdown = Markdown
tournament-export-html = HTML
tournament-export-save = Enregistrer...
tournament-export-copy = Copier
tournament-file-standings = classement
tournament-file-cross = croise
tournament-save-dialog-title = Enregistrer le tableau

tournament-confirm-abort-title = Terminer le tournoi ?
tournament-confirm-abort = La partie en cours est abandonnée sans résultat. Les parties déjà jouées sont conservées et le tournoi pourra être repris plus tard.
tournament-confirm-adjudicate-title = Décider de la partie ?
tournament-confirm-adjudicate = La partie en cours se termine maintenant : { $result }.
tournament-confirm-skip-title = Passer la partie ?
tournament-confirm-skip = La partie en cours est abandonnée sans résultat et sera rejouée plus tard.
tournament-confirm-close-title = Quitter le tournoi ?
tournament-confirm-close = Les moteurs s'arrêtent. Le tournoi est enregistré et pourra être repris plus tard.
tournament-confirm-quit-title = Quitter avec un tournoi en cours ?
tournament-confirm-quit = Les moteurs s'arrêtent et la partie en cours est perdue. Le tournoi est enregistré et pourra être repris plus tard.

tournament-decision-title = Un moteur ne cesse de défaillir
tournament-decision-body = { $name } a défailli trop de fois. Que faire maintenant ?
tournament-decision-retry = Réessayer
tournament-decision-withdraw = Le retirer
tournament-decision-replace = Le remplacer
tournament-decision-replace-with = Remplacer par
tournament-decision-later = Plus tard
tournament-decision-reopen = Répondre...

tournament-status-progress = Tournoi { $name } : { $done } parties sur { $total }

tournament-fail-start = n'a pas pu démarrer
tournament-fail-died = s'est arrêté
tournament-fail-hung = n'a pas répondu
tournament-fail-time = a perdu au temps

tournament-log-started = Le tournoi a commencé.
tournament-log-game-started = La partie { $number } a commencé (tentative { $attempt }).
tournament-log-game-finished = Partie { $number } : { $result } ({ $how }).
tournament-log-engine-failed = { $name } a défailli : { $reason }.
tournament-log-discarded = La partie { $number } a été écartée.
tournament-log-withdrawn = { $name } a quitté le tournoi.
tournament-log-replaced = Un autre moteur a pris la place de { $name }.
tournament-log-suite-wrapped = La série d'ouvertures a recommencé (partie { $number }).
tournament-log-skipped = La partie { $number } a été passée.
tournament-log-redo = La partie { $number } sera rejouée.
tournament-log-paused = En pause.
tournament-log-resumed = Reprise.
tournament-log-stopped = Arrêté après une partie.
tournament-log-aborted = Le tournoi a été terminé.
tournament-log-finished = Le tournoi est fini.

tournament-notice-started = Tournoi démarré.
tournament-notice-finished = Tournoi terminé. Vainqueurs : { $winners }
tournament-notice-paused = Tournoi en pause.
tournament-notice-resumed = Le tournoi continue.
tournament-notice-stopped = Tournoi arrêté après la partie.
tournament-notice-aborted = Tournoi terminé.
tournament-notice-engine-failed = { $name } a défailli : { $reason }.
tournament-notice-too-many-failures = { $name } a défailli trop de fois : le tournoi attend une décision.
tournament-notice-not-applicable = Cela ne s'applique pas maintenant.
tournament-notice-game-not-saved = Une partie n'a pas pu être écrite dans le PGN du tournoi.
tournament-notice-state-not-saved = L'état du tournoi n'a pas pu être enregistré.
tournament-notice-destination-read-only = La base de destination est en lecture seule : les parties ne vont que dans le PGN.
tournament-notice-play-busy = Terminez d'abord la partie contre le moteur.
tournament-notice-already-running = Un tournoi est déjà en cours.
tournament-notice-busy = Une annotation ou un mode d'entraînement est en cours.
tournament-notice-missing-engines = Moteurs introuvables : { $names }
tournament-notice-book-unreadable = La bibliothèque n'a pas pu être lue : les parties continuent sans elle.
tournament-notice-suite-unreadable = La série d'ouvertures n'a pas pu être lue.
tournament-notice-resume-failed = Le tournoi enregistré n'a pas pu être lu.
tournament-notice-tablebase-unavailable = La règle des tables de finales est active, mais aucune table Syzygy n'a pu être ouverte : les parties continuent sans elle.
tournament-notice-exported = Tableau exporté.
tournament-notice-export-failed = Le tableau n'a pas pu être écrit.

tournament-error-too-few = Il faut au moins deux participants.
tournament-error-too-many = Trop de participants (32 au plus).
tournament-error-empty-name = Le participant { $number } n'a pas de nom.
tournament-error-duplicate-name = Le nom { $name } est utilisé deux fois.
tournament-error-cycles = Le nombre de parties par paire n'est pas valide.
tournament-error-tested = Choisissez le moteur testé du tournoi un contre tous.
tournament-error-time = La cadence n'est pas valide ({ $what }).
tournament-error-watchdog = La marge du watchdog n'est pas valide ({ $what }).
tournament-error-opening-data = Les ouvertures ont besoin de plus de données ({ $what }).
tournament-error-start-fen = La position sur l'échiquier ne peut pas commencer une partie.
tournament-error-book-limit = Le nombre de demi-coups de bibliothèque n'est pas valide.
tournament-error-seed = La graine n'est pas valide.
tournament-error-title-long = Le nom ou le lieu est trop long.
tournament-error-adjudication = Une règle d'adjudication n'est pas valide ({ $what }).
tournament-error-failure-limit = La limite de défaillances n'est pas valide.
tournament-error-too-many-games = Le calendrier a trop de parties.
tournament-error-book-missing = La bibliothèque est introuvable : { $path }
tournament-error-suite = La série d'ouvertures ne peut pas être lue : { $path }

# M8-2c: games at once, Elo and LOS, time report, extra destination, XBoard.
tournament-concurrency = Parties simultanées
tournament-concurrency-hint = conseillé { $recommended }, { $max } au plus sur cette machine
tournament-estimate-parallel = { $games ->
    [one] { $games } partie, { $lanes } à la fois, au plus { $time }
   *[other] { $games } parties, { $lanes } à la fois, au plus { $time }
}
tournament-destination = Copier les parties dans
tournament-dest-none = Le PGN seulement
tournament-dest-slot = La base actuelle
tournament-dest-clipbase = La Clipbase

tournament-tab-ratings = Élo
tournament-tab-time = Temps

tournament-col-elo = Élo
tournament-col-margin = Marge
tournament-col-los = LOS %
tournament-col-performance = Performance
tournament-col-sample = Échantillon
tournament-col-moves = Coups
tournament-col-mean = Moyenne
tournament-col-slowest = Le plus lent
tournament-col-overhead = Surcoût
tournament-col-overruns = Dépassements
tournament-col-forfeits = Drapeaux
tournament-col-clock-used = Pendule %
tournament-col-verdict = Verdict

tournament-sample-empty = aucune partie
tournament-sample-very-uncertain = très incertain
tournament-sample-low = faible
tournament-sample-fair = correct

tournament-time-verdict-none = aucune donnée
tournament-time-verdict-ok = respecte la pendule
tournament-time-verdict-overruns = dépasse le temps
tournament-time-verdict-forfeits = a perdu au temps

tournament-ratings-note = L'Élo est relatif aux adversaires rencontrés (0 correspond à un score de 50 %), avec une marge à 95 %. Le LOS est la probabilité d'être le plus fort. Avec peu de parties, ces chiffres disent peu de chose.
tournament-time-note = Le temps de réponse est mesuré du début de la recherche jusqu'au coup. Le surcoût est l'excédent moyen par rapport à un temps fixe par coup. Un moteur XBoard ne connaît pas les millisecondes : avec moins d'une seconde par coup, il reçoit une seconde entière, ce qui peut le faire apparaître comme dépassant le temps. Une partie rejouée ne retire pas les chiffres de la première.

tournament-file-ratings = elo
tournament-file-time = temps

tournament-notice-unsupported-time = { $name } parle XBoard, qui n'a pas de limite de nœuds. Choisissez une autre limite.
tournament-notice-concurrency-reduced = Parties simultanées ramenées de { $from } à { $to }, ce que cette machine supporte.
tournament-notice-destination-failed = Une partie n'a pas pu être copiée dans la base choisie. Le PGN du tournoi la contient.

tournament-error-concurrency = Les parties simultanées doivent être comprises entre 1 et 16.
tournament-notice-destination-not-reopened = La partie a été copiée dans le fichier de la base choisie, mais la base n'a pas pu être rouverte. Fermez-la et rouvrez-la pour voir la partie.
tournament-notice-destination-unavailable = La base choisie n'est pas disponible (elle a été fermée ou modifiée, ou le tournoi a été repris) : les parties ne vont que dans le PGN.
