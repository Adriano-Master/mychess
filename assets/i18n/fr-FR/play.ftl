# The game against an engine (spec M8-1b). The Scid's texts are in
# `english.tcl` (ComputerGame, UCIGame) and `sergame.tcl`.

action-play-engine = Jouer contre le moteur

play-title = Jouer contre le moteur
play-submit = Jouer
play-engine = Moteur
play-no-engine = Aucun moteur UCI n'est enregistré. Ajoutez-en un dans la fenêtre des moteurs pour jouer.
play-open-engines = Ouvrir les moteurs...
play-configure-engine = Configurer le moteur...
play-configure-engine-tip = Ouvre la fenêtre des moteurs pour ajouter ou régler des moteurs
play-color = Vous jouez
play-color-white = Blancs
play-color-black = Noirs
play-color-random = Au hasard
play-section-time = Cadence
play-section-start = Position de départ
play-section-book = Bibliothèque d'ouvertures
play-section-strength = Force du moteur
play-section-record = Enregistrement
play-store-clock = Inscrire la pendule dans les commentaires des coups
play-mode = Mode
play-mode-timebonus = Pendule avec incrément
play-mode-movetime = Temps par coup
play-mode-depth = Profondeur fixe
play-mode-nodes = Nœuds fixes
play-white-minutes = Temps des Blancs
play-white-bonus = Incrément des Blancs
play-black-minutes = Temps des Noirs
play-black-bonus = Incrément des Noirs
play-depth = Profondeur
play-nodes = Nœuds
play-movetime = Temps par coup
play-unit-minutes = minutes
play-unit-bonus = secondes par coup
play-unit-plies = demi-coups
play-unit-nodes = nœuds
play-unit-seconds = secondes
play-range = (de { $min } à { $max })
play-start = Partir de
play-start-new = Nouvelle partie
play-start-current = Position courante
play-start-opening = Ouverture précise
play-openings-pick = Ouverture
play-openings-empty = Aucune ligne valide pour l'instant. Écrivez-en une par rangée ci-dessous.
play-openings-help = Une ligne par rangée, sous la forme « Nom : coups », par exemple « Sicilienne : 1.e4 c5 2.Nf3 d6 ». Le moteur joue les coups de la ligne.
play-book-use = Jouer depuis une bibliothèque
play-book-file = Fichier de bibliothèque
play-book-choose = Choisir un fichier...
play-book-none = Aucun fichier choisi
play-book-selection = Coup de bibliothèque
play-book-weighted = Hasard pondéré
play-book-best = Meilleur coup
play-book-dialog-title = Choisir une bibliothèque d'ouvertures
play-book-filter = Bibliothèques Polyglot
play-strength-elo = Limiter la force (UCI_Elo)
play-strength-skill = Skill Level
play-strength-none = Ce moteur ne déclare aucune option de force.
play-strength-unknown = Le moteur déclare ces options à son démarrage ; elles ne sont utilisées que s'il les prend en charge.

play-status-your-turn = À vous de jouer
play-status-engine-thinking = Le moteur réfléchit...
play-status-question = En attente de votre réponse
play-status-engine-lost = Le moteur ne répond plus
play-status-paused = Partie en pause
play-status-over = Partie terminée
play-status-closed = Partie fermée
play-versus = Contre { $name }
play-resign = Abandonner
play-resign-tip = Abandonner la partie ; elle est enregistrée comme une défaite
play-restart = Recommencer
play-restart-tip = Recommencer avec les mêmes réglages
play-quit = Quitter
play-quit-tip = Quitter la partie sans résultat et sans l'enregistrer
play-resume = Reprendre
play-resume-tip = Poursuivre la partie en pause
play-take-back = Revenir en arrière
play-take-back-tip = Annuler votre dernier coup et la réponse du moteur
play-offer-draw = Proposer la nulle
play-offer-draw-tip = Proposer la nulle au moteur
play-yes = Oui
play-no = Non

play-ask-book-title = Quitter la bibliothèque ?
play-ask-book = Votre coup n'est pas dans la bibliothèque, qui a encore des coups pour cette position. Continuer avec votre coup ?
play-ask-line-title = Quitter la ligne ?
play-ask-line = Votre coup quitte la ligne d'ouverture. Continuer avec votre coup ?

play-end-title = Partie terminée
play-end-won = Vous avez gagné.
play-end-lost = Vous avez perdu.
play-end-draw = Vous avez fait nulle.
play-end-no-result = La partie s'est terminée sans résultat.
play-end-result = Résultat :
play-end-save = Enregistrer la partie
play-end-close = Fermer
play-end-read-only = La base courante est en lecture seule : la partie est enregistrée dans un fichier PGN.

play-lost-title = Moteur perdu
play-lost-message = Le moteur ne répond plus. Continuez avec un autre moteur ou terminez la partie.
play-lost-switch = Continuer avec { $name }
play-lost-end = Terminer la partie

play-notice-already-running = Une partie contre un moteur est déjà en cours.
play-notice-no-engine = Le moteur n'est pas disponible.
play-notice-not-uci = Seuls les moteurs UCI peuvent jouer.
play-notice-chess960-unsupported = Le moteur ne prend pas en charge le Chess960 (aucune option UCI_Chess960).
play-notice-busy = Terminez d'abord l'annotation, l'entraînement ou les fenêtres ouvertes.
play-notice-locked = La partie ne peut pas être modifiée pendant que le moteur joue.
play-notice-unsaved-game = Enregistrez ou abandonnez d'abord la partie dans l'éditeur.
play-notice-book-unreadable = La bibliothèque n'a pas pu être lue ; le jeu continue sans elle.
play-notice-bad-opening = L'ouverture précise contient un coup illégal.
play-notice-illegal-move = Ce coup est illégal.
play-notice-not-your-turn = Ce n'est pas à vous de jouer.
play-notice-move-taken-back = Le coup a été annulé.
play-notice-nothing-to-take-back = Il n'y a aucun coup à annuler pour l'instant.
play-notice-draw-not-allowed = La nulle ne peut pas être proposée maintenant.
play-notice-draw-declined = Le moteur a refusé la nulle.
play-notice-engine-lost = Le moteur ne répond plus ; la partie est en pause.
play-notice-unsaved = La partie est dans l'éditeur avec son résultat ; enregistrez-la pour la conserver.
play-notice-end-checkmate = Échec et mat.
play-notice-end-stalemate = Pat : nulle.
play-notice-end-material = Nulle : aucun camp ne peut mater.
play-notice-end-fifty = Nulle par la règle des cinquante coups.
play-notice-end-repetition = Nulle par triple répétition.
play-notice-end-timeout = Perte au temps.
play-notice-end-timeout-draw = Nulle : le temps est écoulé mais l'adversaire ne peut pas mater.
play-notice-end-resignation = Abandon.
play-notice-end-draw-agreed = Nulle par accord mutuel.
play-notice-end-engine-failure = Le moteur a joué un coup illégal ou n'en a joué aucun ; la partie s'est arrêtée sans résultat.

play-confirm-resign-title = Abandonner ?
play-confirm-resign = Vous abandonnez la partie et elle est enregistrée comme une défaite.
play-confirm-restart-title = Recommencer ?
play-confirm-restart = La partie en cours est abandonnée et une nouvelle commence avec les mêmes réglages.
play-confirm-quit-title = Quitter la partie ?
play-confirm-quit = La partie est laissée sans résultat et n'est pas enregistrée.
play-status-starting = Démarrage du moteur...
play-start-dropped = La partie n'a pas démarré. Cliquez de nouveau sur Jouer quand vous serez prêt.
play-restart-dropped = La partie n'a pas redémarré. Cliquez de nouveau sur Recommencer quand vous serez prêt.

# Ponder and coach (spec M8-1d).
play-section-help = Aide et réflexion
play-ponder = Laisser le moteur réfléchir sur mon temps (Ponder)
play-ponder-unsupported = Le moteur doit déclarer l'option Ponder ; sinon ceci est ignoré.
play-coach = L'entraîneur surveille mes coups (un second moteur)
play-coach-engine = Moteur de l'entraîneur
play-coach-no-engine = Ajoutez un second moteur UCI dans la fenêtre des moteurs (différent de l'adversaire) pour utiliser un entraîneur.
play-coach-depth = Profondeur de l'entraîneur
play-coach-seconds = Temps par coup de l'entraîneur
play-coach-hint = Montrer le meilleur coup quand le mien était faible
play-coach-numbers = Afficher la perte en pions
play-pondering = Réflexion sur votre temps
play-coach-line = Entraîneur : { $remark }
play-coach-busy = évalue votre coup...
play-coach-wait = surveille
play-coach-lost = indisponible (le moteur s'est arrêté)
play-coach-best = meilleur coup
play-coach-good = bon coup
play-coach-inaccuracy = imprécision
play-coach-mistake = erreur
play-coach-blunder = gaffe
play-coach-loss = { $word } (-{ $loss })
play-coach-better = { $text }, le meilleur était { $san }
play-notice-ponder-unsupported = Le moteur n'a aucune option Ponder ; le jeu continue sans réflexion permanente.
play-notice-coach-unavailable = L'entraîneur a besoin d'un moteur UCI différent de l'adversaire ; le jeu continue sans lui.
play-notice-coach-lost = Le moteur de l'entraîneur s'est arrêté ; la partie continue sans lui.
play-notice-coach-no-take-back = Le retour en arrière est désactivé pendant que l'entraîneur surveille.

# The tactical game (spec M8-7).
menu-play-tactical = Partie tactique...
action-tactical-game = Partie tactique
play-tactical-title = Partie tactique
play-tactical-section-strength = Force (Elo)
play-tactical-section-start = Position de départ
play-tactical-elo = Elo du moteur
play-tactical-adjust = Modifier l'Elo après chaque partie
play-tactical-adjust-step = Pas
play-tactical-plan-unknown = La force est fixée au début de la partie, d'après les options que le moteur déclare.
play-tactical-plan-elo = Le moteur se limite avec UCI_Elo { $elo }.
play-tactical-plan-elo-clamped = Le moteur n'accepte UCI_Elo que de { $min } à { $max } : { $elo } sera utilisé.
play-tactical-plan-skill = Aucun UCI_Elo : Skill Level { $level } sera utilisé (approximatif).
play-tactical-plan-depth = Aucune option de force : chaque recherche est coupée à la profondeur { $depth } (approximatif).
play-tactical-stats-none = Aucune partie pour l'instant.
play-tactical-stats =
    { $count ->
        [one] { $count } partie
       *[other] { $count } parties
    }. Gagnées : { $wins }, nulles : { $draws }, perdues : { $losses } ({ $percent } %). Meilleure série : { $streak }. Elo le plus élevé battu : { $elo }.
play-tactical-reset = Remettre le score à zéro
play-tactical-reset-confirm = Confirmer ?
play-tactical-start-new = Nouvelle partie
play-tactical-start-current = Position courante
play-tactical-start-opening = Ouverture précise
play-tactical-start-problem = Problème de l'entraînement tactique
play-tactical-start-problem-none = Ouvrez d'abord un problème tactique pour utiliser sa position.
play-tactical-start-fen = FEN
play-tactical-start-fen-hint = Collez une FEN
play-tactical-fen-bad = Ce n'est pas une FEN valide.
play-tactical-fen-ended = Il n'y a rien à jouer dans cette position.
play-tactical-start-file = Position au hasard dans un fichier
play-tactical-start-base = Position au hasard dans la base courante
play-tactical-file-choose = Choisir...
play-tactical-file-none = Aucun fichier choisi.
play-tactical-line =
    Tactique : { $plan } · score { $wins }-{ $draws }-{ $losses }
play-tactical-line-elo = moteur à Elo { $elo }
play-tactical-line-skill = Skill Level { $level } (environ Elo { $elo })
play-tactical-line-depth = profondeur jusqu'à { $depth } (environ Elo { $elo })
play-tactical-next-elo = Elo de la prochaine partie : de { $from } à { $to }.
play-notice-tactical-elo-clamped = L'Elo est hors de ce que le moteur accepte ; la valeur la plus proche sera utilisée.
play-notice-tactical-depth-limited = Le moteur n'a aucune option de force : sa recherche est coupée à une profondeur, la force n'est donc qu'approximative.
play-notice-tactical-pick-failed = Impossible de tirer une position de cette source.
play-notice-tactical-pick-empty = Cette source n'a aucune partie.
play-notice-tactical-bad-position = Il n'y a rien à jouer dans cette position.
play-status-picking = Tirage d'une position...

# Resign and Rematch for every mode of play (spec M8-12)
action-resign-game = Abandonner la partie
action-rematch = Revanche
menu-game-resign = Abandonner
menu-game-rematch = Revanche
game-cmd-resign = Abandonner
game-cmd-resign-tip = Abandonner la partie en cours
game-cmd-rematch = Revanche
game-cmd-rematch-tip = Rejouer avec les couleurs inversées
play-rematch-dropped = La revanche n'a pas démarré. Cliquez de nouveau sur Revanche quand vous serez prêt.

# Premove against the engine (D4452)
play-premove = Précoup
play-premove-tip = Pendant que le moteur réfléchit, faites glisser une de vos pièces : le coup est joué dès que le moteur répond, s'il est toujours légal. Échap ou le clic droit l'annule.
play-premove-set = Précoup enregistré (Échap l'annule)
