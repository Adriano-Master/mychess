# Automatic annotation (spec M4-6): the "Configure annotation" dialog, the
# progress and the remarks. The Scid's texts (`english.tcl`) are in the
# comments.

# AnnotateTitle
annotate-title = Configurer l'annotation
annotate-start = Démarrer
annotate-stop = Arrêter
annotate-engine = Moteur
annotate-engine-default = Automatique
# MoveControl, Depth, Time
annotate-control = Type d'analyse
annotate-control-depth = Profondeur
annotate-control-time = Temps
annotate-xboard-note = Ce moteur ne peut être limité que par le temps.
# DepthPerMove, SecondsPerMove
annotate-depth = Profondeur par coup
annotate-seconds = Secondes par coup
# Blunder ("Threshold"), CutOff
annotate-threshold = Seuil
annotate-cutoff = Interruption
# AddScores, AnnotateAllMoves, BlundersNotBest, Variations, No
annotate-add-score = Ajouter le score
annotate-score-all = Tous les coups
annotate-score-blunders = Gaffes/Coups non optimaux
annotate-score-variations = Variantes
annotate-score-no = Non
# AddVars, AnnotateBlundersOnly, AnnotateNotBest, AnnotateAllMoves
annotate-add-vars = Ajouter des variantes
annotate-vars-blunders = Quand le coup est une gaffe
annotate-vars-notbest = Quand le coup n'est pas le meilleur
annotate-vars-all = Tous les coups
annotate-vars-no = Non
# AnnotateMissedMates, AnnotateEnd
annotate-missed-mates = Mats manqués ou plus courts
annotate-end = À la fin de la partie
# AnnotateWhich, AnnotateAll, AnnotateWhite, AnnotateBlack
annotate-side = Quel camp
annotate-side-all = Les deux
annotate-side-white = Blancs
annotate-side-black = Noirs
# ScoreFormat
annotate-score-format = Format du score
annotate-format-plain = +1.5
annotate-format-bracket = [% +1.5]
annotate-format-eval = [%eval +1.5]
# UseBook (disabled until the books of M5)
annotate-use-book = Utiliser la bibliothèque
annotate-book-needs-book = Choisissez une bibliothèque d'ouvertures dans Outils > Bibliothèques d'ouvertures
# FindOpeningErrors, addAnnotatorTag, AnnotateVariations, MarkTacticalExercises
annotate-opening-only = Erreurs d'ouverture uniquement
annotate-opening-moves = Coups de l'ouverture
annotate-batch = Annoter toutes les parties du filtre (enregistre dans la base)
annotate-add-tag = Ajouter le tag Annotator
annotate-variations = Traiter les variantes
annotate-exercises = Marquer les exercices tactiques
# ConfigureInformant and Informant!?, ?, ??, ?!, +=, +/-, +-, ++-
annotate-informant-show = Configurer les valeurs de notation...
annotate-informant-hide = Masquer les valeurs de notation
annotate-informant-defaults = Valeurs par défaut
annotate-informant-interesting = Coup intéressant (!?)
annotate-informant-poor = Coup faible (?)
annotate-informant-blunder = Gaffe (??)
annotate-informant-dubious = Coup douteux (?!)
annotate-informant-slight = Léger avantage (+=)
annotate-informant-moderate = Avantage net (+/-)
annotate-informant-decisive = Avantage décisif (+-)
annotate-informant-won = Partie gagnée (++-)
# The run
annotate-estimate-moves =
    { $moves ->
        [one] { $moves } coup à annoter
       *[other] { $moves } coups à annoter
    }
annotate-estimate-time = Temps estimé : { $minutes } min { $seconds } s
annotate-progress = Annotation en cours... coup { $done } sur { $total }
annotate-progress-starting = Annotation en cours... démarrage du moteur
annotate-progress-batch = Annotation de la partie { $game } sur { $games }... coup { $done } sur { $total }
annotate-progress-batch-starting = Annotation de la partie { $game } sur { $games }... démarrage

# ---- remarks of the status bar ----
annotate-notice-already-running = Une annotation est déjà en cours.
annotate-notice-no-engine = Aucun moteur n'est en cours d'exécution et aucun n'est associé à F2.
annotate-notice-trial-mode = Quittez le mode d'essai avant d'annoter.
annotate-notice-nothing-to-annotate = Il n'y a aucun coup à annoter à partir d'ici.
annotate-notice-busy = La partie ne peut pas être modifiée pendant son annotation. Appuyez sur Échap pour arrêter.
annotate-notice-finished =
    Annotation terminée : { $plies ->
        [one] { $plies } coup
       *[other] { $plies } coups
    }, { $variations ->
        [one] { $variations } variante
       *[other] { $variations } variantes
    }.
annotate-notice-cancelled = Annotation arrêtée après { $plies ->
    [one] { $plies } coup
   *[other] { $plies } coups
} ; les modifications ont été conservées.
annotate-notice-game-changed = La partie a changé pendant l'annotation ; elle s'est arrêtée après { $plies ->
    [one] { $plies } coup
   *[other] { $plies } coups
}.
annotate-notice-engine-failed = Le moteur a échoué ; l'annotation s'est arrêtée après { $plies ->
    [one] { $plies } coup
   *[other] { $plies } coups
}.
annotate-notice-no-score = Le moteur n'a donné aucun score ; l'annotation s'est arrêtée après { $plies ->
    [one] { $plies } coup
   *[other] { $plies } coups
}.
annotate-notice-batch-unavailable = L'annotation par lot exige une base Scid modifiable (.si4) dans l'emplacement actuel.
annotate-notice-batch-dirty = Enregistrez ou abandonnez la partie en cours avant d'annoter un lot.
annotate-notice-batch-finished = Lot terminé : { $games ->
    [one] { $games } partie annotée et enregistrée
   *[other] { $games } parties annotées et enregistrées
}, { $skipped } sans coups.
annotate-notice-batch-stopped = Lot arrêté : { $games } parties sur { $total } annotées et enregistrées.
