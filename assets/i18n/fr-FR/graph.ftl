# The score and time graph (spec M4-7). The equivalents of the Scid's texts
# are in the comments (`english.tcl`).

pane-graph = Graphique de la partie
menu-view-pane-graph = Graphique de la partie
menu-tools-graph = Graphique des scores
action-toggle-graph-pane = Afficher ou masquer le graphique des scores

# Auto, Score, Time, Score Combo, Time Combo
graph-kind-auto = Auto
graph-kind-score = Score
graph-kind-time = Temps
graph-kind-score-combo = Score combiné
graph-kind-time-combo = Temps combiné

# GraphOptionsBar "Highlight Current Move"
graph-highlight = Mettre en évidence le coup courant
graph-highlight-tip = Marque la barre du coup affiché sur l'échiquier.
# GraphOptionsWhite / GraphOptionsBlack ("Invert White" / "Invert Black"):
# the flag names the side to move in the evaluated position.
graph-invert-white = Inverser les Blancs
graph-invert-white-tip = Inverse les scores inscrits après les coups des Noirs (positions avec le trait aux Blancs), pour les moteurs qui donnent le point de vue du camp au trait.
graph-invert-black = Inverser les Noirs
graph-invert-black-tip = Inverse les scores inscrits après les coups des Blancs (positions avec le trait aux Noirs), pour les moteurs qui donnent le point de vue du camp au trait.

graph-empty = Aucun score ni temps dans cette partie
graph-hover-score = { $move } { $value }
graph-hover-time = { $move } { $value } s
graph-style-line = Ligne continue
graph-style-line-tip = Dessine les scores en une seule courbe avec l'avantage rempli ; sinon, une barre par coup comme dans Scid.

# ---- classes of the game report (M4-10a) ----
report-class-brilliant = Brillant
report-class-great = Excellent
report-class-best = Meilleur
report-class-excellent = Très bon
report-class-good = Bon
report-class-book = Théorie
report-class-inaccuracy = Imprécision
report-class-mistake = Erreur
report-class-miss = Occasion manquée
report-class-blunder = Gaffe

# Game report panel (spec M4-10b)
menu-tools-report = Rapport de partie
pane-report = Rapport
report-side-white = Blancs
report-side-black = Noirs
report-accuracy = Précision
report-preset-fast = Rapide
report-preset-standard = Standard
report-preset-deep = Approfondi
report-generate = Générer le rapport
report-regenerate = Analyser de nouveau
report-clear = Effacer
report-empty = Analysez toute la partie avec le moteur pour voir comment chaque coup se compare au meilleur. La partie n'est pas modifiée.
report-running = Analyse de la partie avec le moteur... la partie ne peut pas être modifiée entre-temps.
report-partial = Rapport partiel : { $done } coups analysés sur { $total }.
report-moments = Coups à revoir
report-moments-filtered = Coups de la classe choisie
report-no-moments = Aucun coup à afficher.
report-moment-loss = -{ $loss } pts
report-estimate-note = La précision et les classes sont des estimations issues de modèles publics de probabilité de gain ; elles ne correspondent à aucun site.
report-progress = Analyse en cours... coup { $done } sur { $total }
report-progress-starting = Analyse en cours... démarrage du moteur
annotate-notice-report-stopped = Rapport arrêté après { $plies } coups sur { $total } ; le rapport partiel a été conservé.
report-write = Inscrire dans la partie
report-write-tip = Inscrit dans la partie les évaluations, les marques des coups et la meilleure ligne de chaque faute (une seule étape d'annulation).
report-from-game = Utiliser les évaluations de la partie
report-from-game-tip = Construit le rapport à partir des commentaires [%eval] déjà présents dans la partie, sans moteur. Le meilleur coup n'est pas connu ainsi.
annotate-notice-report-written = Rapport inscrit dans la partie : { $moves } coups jugés, { $variations ->
    [one] { $variations } variante ajoutée
   *[other] { $variations } variantes ajoutées
}.
annotate-notice-report-no-evals = La partie n'a aucune évaluation ([%eval]) pour construire un rapport.
annotate-notice-report-continued-other-engine = Le moteur qui a commencé le rapport a disparu : l'analyse s'est poursuivie avec un autre, les évaluations peuvent donc différer.
annotate-notice-review-move-ignored = Cherchez le meilleur coup sur l'échiquier : l'ajout de coups et de variantes est suspendu pendant la révision.
annotate-notice-report-write-failed = Le rapport n'a pas pu être inscrit dans la partie.
annotate-notice-report-kept = Exécution annulée après { $plies } coups ; le rapport précédent de { $kept } coups a été conservé.
report-review-start = Revoir les coups de :
report-review-both = Les deux
report-review-title = Moment { $index } sur { $total }
report-review-looking-best = { $played } a été joué, { $class } : ce coup perd environ { $loss } points. Le meilleur coup était { $best }.
report-review-looking = { $played } a été joué, { $class } : ce coup perd environ { $loss } points.
report-review-trying = Trouvez un meilleur coup que { $played } sur l'échiquier.
report-review-hint = Pas celui-là. Indice : déplacez la pièce en { $square }.
report-review-solved = Correct ! { $best } est le meilleur coup.
report-review-revealed = Le meilleur coup était { $best }.
report-review-try = Réessayer
report-review-show-best = Voir le meilleur coup
report-review-previous = Précédent
report-review-next = Suivant
report-review-exit = Quitter
report-review-arrow = Afficher la flèche du meilleur coup

# Report: settings, continue, user side, time left, board marks (M4-10 close)
report-configure = Configurer...
report-continue = Poursuivre l'analyse
report-continue-tip = N'analyse que les coups que l'exécution interrompue n'a pas atteints ; ceux déjà analysés sont conservés.
report-progress-eta = Analyse en cours... coup { $done } sur { $total }, environ { $time } restant
report-user-side = J'ai joué :
report-user-none = Non défini
report-user-ask = Choisissez votre camp pour voir d'abord votre précision et vos erreurs.
report-side-you = { $side } (vous)
report-review-keys = Les touches Gauche et Droite vont au moment précédent et au suivant.
report-config-title = Configurer le rapport
report-config-limit-label = Limite de chaque recherche
report-config-limits = Classes de coup : perte de probabilité de gain, en points
report-config-limit = { $class } : jusqu'à
report-config-last = Au-delà de la dernière limite, un coup est classé { $class }.
report-config-marks = Afficher la classe du coup sur sa case de l'échiquier
report-config-defaults = Rétablir les valeurs par défaut
report-config-note = Brillant, Excellent, Théorie et Occasion manquée gardent leurs propres règles et ne sont pas modifiés ici.
