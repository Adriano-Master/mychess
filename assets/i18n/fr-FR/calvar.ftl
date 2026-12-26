# Calculation of variants, the Stoyko exercise (spec M8-6). The Scid's texts
# are in `english.tcl` (Calvar, ConfigureCalvar, ToolsTrainCalvar,
# DoneWithPosition).

action-calvar-trainer = Calcul de variantes
menu-play-calvar = Calcul de variantes...

calvar-title = Calcul de variantes
calvar-title-white = Calcul de variantes : trait aux Blancs
calvar-title-black = Calcul de variantes : trait aux Noirs

calvar-status-entering = Calculez de tête et saisissez les lignes que vous trouvez. Terminez chacune par votre évaluation.
calvar-status-ready = Vous pouvez appuyer sur « Terminé » maintenant, ou donner d'autres lignes.
calvar-status-evaluating = Le moteur évalue vos lignes...
calvar-status-waiting-root = En attente de la fin de l'analyse du moteur...
calvar-status-failed-engine = Le moteur n'a pas pu évaluer l'exercice.
calvar-status-failed-timed-out = Le moteur a mis trop de temps et a été abandonné.
calvar-status-failed-time-up = Le temps est écoulé et aucune ligne n'a été donnée.

calvar-engine-thinking = Moteur { $name } : réfléchit...
calvar-engine-ready = Moteur { $name } : prêt
calvar-lines-given = Lignes : { $count } sur { $required }
calvar-time-limit = limite { $count } s
calvar-line-in-progress = Ligne en cours : { $line }
calvar-no-line-in-progress = Saisissez les coups de la ligne suivante
calvar-entry-placeholder = Coups, par exemple : Nf3 d5 d4
calvar-entry-tip = Saisissez un ou plusieurs coups en SAN ou en UCI et appuyez sur Entrée, avec les lettres de pièce en anglais (N, B, R, Q, K). L'échiquier ne bouge pas.
calvar-rejected = Coup illégal ici : { $text }
calvar-end-line = Terminez la ligne par votre évaluation :
calvar-eval-tip = Terminer la ligne : { $symbol } ({ $meaning })
calvar-eval-black-winning = les Noirs gagnent
calvar-eval-black-better = les Noirs sont nettement mieux
calvar-eval-black-slightly = les Noirs sont légèrement mieux
calvar-eval-equal = égalité
calvar-eval-white-slightly = les Blancs sont légèrement mieux
calvar-eval-white-better = les Blancs sont nettement mieux
calvar-eval-white-winning = les Blancs gagnent

calvar-undo = Reprendre
calvar-undo-tip = Reprendre le dernier coup de la ligne en cours
calvar-done = Terminé
calvar-done-tip = Demander au moteur d'évaluer vos lignes
calvar-close = Fermer
calvar-close-tip = Terminer l'exercice et retrouver votre partie
calvar-remove-line = Supprimer
calvar-remove-line-tip = Supprimer cette ligne de l'exercice
calvar-add-to-game = Ajouter à la partie
calvar-add-to-game-tip = Ajouter vos lignes et les coups manqués à la partie comme variantes
calvar-new = Nouvel exercice
calvar-new-tip = Fermer ce résultat et préparer un autre exercice

calvar-result-score = Score : { $score } sur 100
calvar-result-found = Bons coups trouvés : { $found } sur { $total }
calvar-result-all-found = Vous avez envisagé tous les bons coups.
calvar-result-crucial = Coup décisif manqué : { $move } ({ $eval })
calvar-result-missed = Autres bons coups que vous n'avez pas envisagés : { $moves }
calvar-result-parts = Candidats { $candidates } %, évaluations { $accuracy } %, lignes { $quality } %{ $penalty ->
    [0] {""}
   *[other] , moins { $penalty } pour le coup décisif
}
calvar-result-line = { $line } : vous avez dit { $yours }, le moteur dit { $engine } ({ $eval }) ; { $plies } demi-coups suivent le moteur ; { $verdict }
calvar-result-line-unknown = { $line } : vous avez dit { $yours } ; le moteur n'a pas pu évaluer cette ligne
calvar-verdict-sound = la ligne tient
calvar-verdict-unsound = la ligne perd du terrain
calvar-verdict-weak = et son premier coup ne figure pas parmi les bons coups

calvar-stats = Exercices : { $done }, score moyen { $mean }, meilleur { $best } ; bons coups trouvés { $found } sur { $good }
calvar-recent = Derniers scores : { $scores }
calvar-no-history = Aucun exercice effectué pour l'instant

calvar-position = Position
calvar-position-current = Position actuelle de la partie
calvar-position-fen = FEN
calvar-fen-placeholder = Collez une FEN ici
calvar-engine = Moteur
calvar-engine-auto = Automatique
calvar-engine-none = Aucun moteur UCI dans la liste : ajoutez-en un dans Outils > Moteurs
calvar-lines-label = Lignes demandées
calvar-multipv-label = Lignes du moteur au départ (MultiPV)
calvar-root-time-label = Temps de réflexion du moteur au départ (secondes)
calvar-line-time-label = Temps pour chaque recherche d'une ligne (secondes)
calvar-time-limit-label = Limite de temps
calvar-off = désactivée
calvar-minutes = { $count } min
calvar-follow-board = Afficher les pièces de la ligne sur l'échiquier
calvar-follow-board-tip = Désactivé : l'échiquier reste immobile et vous calculez de tête
calvar-reset = Effacer l'historique
calvar-reset-confirm = Cliquez de nouveau pour confirmer
calvar-reset-tip = Efface les compteurs et la liste des exercices
calvar-cancel = Annuler
calvar-start = Démarrer

calvar-notice-busy = Terminez d'abord la partie, le tournoi, le mode analyse ou l'entraînement en cours
calvar-notice-no-engine = Aucun moteur UCI de la liste ne peut être utilisé
calvar-notice-bad-fen = La FEN n'est pas valide
calvar-notice-no-moves = La position n'a aucun coup légal
calvar-notice-illegal-move = Un coup a été refusé : il n'est pas légal dans la ligne que vous calculez
calvar-notice-use-keyboard = Ce coup n'est pas légal dans la ligne que vous calculez : saisissez-le
calvar-notice-line-open = Terminez d'abord la ligne en cours par votre évaluation
calvar-notice-need-more-lines = Donnez d'abord les lignes demandées
calvar-notice-empty-line = Il n'y a aucun coup dans la ligne en cours
calvar-notice-too-many-lines = L'exercice a atteint le nombre maximal de lignes
calvar-notice-line-too-long = La ligne a atteint le nombre maximal de coups
calvar-notice-locked = L'échiquier est verrouillé pendant l'exercice
calvar-notice-timed-out = La demande a mis trop de temps et a été abandonnée
calvar-notice-engine-failed = Le moteur n'a pas répondu
calvar-notice-time-up = Le temps est écoulé et il n'y avait aucune ligne à évaluer
calvar-notice-store-not-saved = L'historique n'a pas pu être enregistré
calvar-notice-store-unreadable = L'historique enregistré était illisible et a été mis de côté
calvar-notice-store-newer = L'historique enregistré provient d'une version plus récente du programme et ne sera pas modifié
calvar-notice-cannot-add = Rien ne peut être ajouté : les lignes sont déjà dans la partie, ou la position est au dernier coup
calvar-notice-game-unreadable = La partie n'a pas pu être lue
calvar-notice-no-problem = L'entraînement tactique n'a aucun problème sur l'échiquier
calvar-notice-no-review = Cet exercice n'a aucune ligne enregistrée à revoir

calvar-origin-game = Position de la partie { $number }
calvar-origin-tactic = Position du problème tactique
calvar-origin-review = Révision de l'exercice du { $date } (lecture seule)
calvar-reading-game = Lecture de la partie...
calvar-history-title = Exercices passés
calvar-history-row = { $date } : { $score } points, { $found } bons coups sur { $good }, { $lines } lignes
calvar-history-review = Revoir
calvar-history-review-tip = Afficher les lignes, les évaluations et l'analyse enregistrées pour cet exercice, sans démarrer de moteur
calvar-history-old = (aucune ligne enregistrée)
calvar-from-tactics = Calculer les variantes
calvar-from-tactics-tip = Terminer l'entraînement et calculer les variantes à partir de la position de ce problème
