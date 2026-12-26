# The analysis panel (spec M4-4): one section per running engine. The
# equivalents of the Scid's texts are in the comments (`english.tcl`).

pane-analysis = Analyse
menu-view-pane-analysis = Analyse
action-toggle-analysis-pane = Afficher ou masquer la fenêtre d'analyse

analysis-empty = Aucun moteur n'est en marche. Démarrez-en un avec Outils > Moteurs...

# ---- state of a section ----
analysis-state-starting = démarrage...
analysis-state-restarting = redémarrage...
analysis-state-stopping = arrêt...
analysis-state-stopped = arrêté
analysis-state-checkmate = (échec et mat)
analysis-state-stalemate = (pat)
analysis-state-failed = échec : { $reason }

# ---- buttons (label, then tooltip; the tooltips are the Scid's) ----
analysis-tip-start = Démarrer le moteur
analysis-tip-stop = Arrêter le moteur
analysis-btn-add-move = + Coup
analysis-tip-add-move = Ajouter le coup (clic droit : ajouter le score)
analysis-btn-add-line = + Ligne
analysis-tip-add-line = Ajouter la variante (clic droit : deuxième ligne)
analysis-btn-add-all = + Toutes
analysis-tip-add-all = Ajouter toutes les variantes (clic droit : seulement la deuxième ligne ; Ctrl+clic : seulement les premiers coups)
analysis-tip-add-this-line = Ajouter cette ligne
analysis-lines = Lignes
analysis-tip-lines = Nombre de lignes
analysis-btn-lock = Verrouiller
analysis-btn-locked = Verrouillé
analysis-tip-lock = Verrouiller le moteur sur la position actuelle
analysis-tip-unlock = Verrouillé sur { $description }. Cliquez pour déverrouiller.
analysis-btn-exclude = Exclure
analysis-tip-exclude = Exclure le coup
analysis-tip-excluded = Coups exclus : { $moves }
analysis-btn-priority = CPU faible
analysis-tip-priority = Priorité CPU basse (redémarre le moteur)
analysis-btn-info = Info
analysis-tip-info = Afficher les informations du moteur
analysis-btn-display-hidden = Masquées
analysis-btn-display-nowrap = Sans retour
analysis-btn-display-wrap = Avec retour
analysis-tip-display = Affichage des lignes : masquées, sans retour à la ligne, avec retour (clic du milieu)
analysis-btn-stats = Actualiser
analysis-tip-stats = Demander ses statistiques au moteur
analysis-btn-log = Journal
analysis-tip-log = Journal du moteur
analysis-tip-close = Fermer ce moteur
analysis-unsupported = Non pris en charge par ce moteur.
analysis-unavailable-locked = Non disponible tant que la position est verrouillée.
analysis-unavailable-no-lines = Il n'y a pas encore de lignes.

# ---- lines ----
analysis-click-to-see = Cliquez ici pour voir les coups
analysis-history-line = { $depth } [{ $score }]  { $moves } ({ $time } s)
analysis-locked-hint = Verrouillé sur { $description }
analysis-lock-start = position de départ
analysis-lock-file-game = { $file }, partie { $game }, { $move }
analysis-lock-game = partie { $game }, { $move }
analysis-lock-vardepth =  (profondeur de variante { $depth })

# ---- information lines ----
analysis-info-main = { $score }  Prof. : { $depth }  Nœuds : { $nodes }  Temps : { $time } s
analysis-info-extra = NPS : { $nps }  Hash : { $hash }  Charge : { $load }  TB : { $tb }  Actuel : { $current }

# ---- exclusion box ----
analysis-exclude-title = Exclure des coups
analysis-exclude-help = Coups en SAN, séparés par des espaces ou des virgules. Laissez vide pour effacer.
analysis-exclude-placeholder = ex. : Nf3, d4

# ---- engine log ----
analysis-log-auto = Auto
analysis-log-update = Actualiser
analysis-log-find = Rechercher
analysis-log-save = Enregistrer sous...
analysis-log-close = Fermer
analysis-log-empty = Le journal est vide.
analysis-log-save-title = Enregistrer le journal du moteur
analysis-log-filter = Fichiers journaux

# ---- remarks of the status bar ----
analysis-notice-at-game-end = Cette position est la fin de la partie : utilisez Ajouter le coup ou Ajouter le score.
analysis-notice-line-truncated = La ligne contient un coup qui ne peut pas être joué ; { $count ->
    [one] { $count } coup a été ajouté.
   *[other] { $count } coups ont été ajoutés.
}
analysis-notice-exclude-invalid = « { $token } » n'est pas un coup légal ici.
analysis-notice-exclude-all = Il doit rester au moins un coup à analyser.
analysis-notice-exclude-unsupported = Ce moteur ne peut pas exclure de coups.
analysis-notice-multipv-unsupported = Ce moteur n'a pas d'option MultiPV.
analysis-notice-locked = Non disponible tant que l'analyse est verrouillée.
analysis-notice-log-saved = Le journal du moteur a été enregistré.

# ---- M4-5: arrows, evaluation bar and traffic lights ----
analysis-btn-arrows = Flèches
analysis-tip-arrows = Afficher les flèches de ce moteur sur l'échiquier (cliquez de nouveau pour les masquer)
analysis-arrow-mode-arrows = Flèches
analysis-arrow-mode-sequence = Séquence
analysis-arrow-seq-both = Séquence : les deux camps
analysis-arrow-seq-white = Séquence : coups des Blancs
analysis-arrow-seq-black = Séquence : coups des Noirs
analysis-arrow-seq-len = Coups de la séquence
action-toggle-eval-bar = Afficher ou masquer la barre d'évaluation
action-toggle-traffic-lights = Afficher ou masquer les feux MultiPV
action-toggle-arrow-numbers = Numéroter ou non les flèches du moteur

# ---- M4-6 and M4-8: annotation and engine modes ----
analysis-btn-annotate = Annoter
analysis-tip-annotate = Annoter la partie avec ce moteur
analysis-tip-annotate-stop = Arrêter l'annotation (les modifications sont conservées)
# FinishGame, Training
analysis-btn-threat = Menace
analysis-tip-threat = Analyse de la menace : passe le trait (coup nul) et analyse la position (cliquez de nouveau pour quitter)
analysis-tip-threat-check = Il n'y a pas de menace en échec
analysis-btn-finish-game = Terminer la partie
analysis-tip-finish-game = Le moteur joue les deux camps jusqu'à la fin de la partie
analysis-btn-training = Entraînement
analysis-tip-training = Le moteur répond à chacun de vos coups
analysis-threat-label = Menace de l'adversaire :
analysis-training-thinking = Réflexion.....
analysis-training-your-move = À vous de jouer.....
# AnnotateTime ("Seconds per Move"), "Engine thinking time"
analysis-training-title = Temps de réflexion du moteur
analysis-training-help = Le moteur répond à chacun de vos coups après ce temps (0,1 à 300 s ; les autres valeurs sont ajustées).
analysis-training-seconds = Secondes par coup
analysis-training-start = Démarrer
analysis-tip-commandeered = Non disponible pendant que le moteur joue
analysis-mode-conflict = Un autre mode, la lecture automatique ou une annotation était en cours : un seul s'exécute à la fois.
analysis-mode-trial = Quittez d'abord le mode essai.
analysis-mode-shootout-busy = Le moteur est en train de jouer la partie : arrêtez-le avant de modifier.
analysis-mode-ended-checkmate = Arrêté : échec et mat.
analysis-mode-ended-stalemate = Arrêté : pat.
analysis-mode-ended-insufficient-material = Arrêté : matériel insuffisant.
analysis-mode-ended-fifty-moves = Arrêté : règle des cinquante coups.
analysis-mode-ended-repetition = Arrêté : triple répétition.
analysis-mode-ended-no-move = Arrêté : le moteur n'a donné aucun coup.
analysis-mode-ended-engine-error = Arrêté : le moteur a échoué ou a donné des coups qui ne peuvent pas être joués.
analysis-mode-ended-user-stopped = Arrêté.
analysis-mode-ended-game-changed = Arrêté : la partie a été modifiée.
