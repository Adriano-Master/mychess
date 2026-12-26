# Player report (spec M7-3): notices of the application, the dialog and the
# words of the exported documents. The labels `preport-label-*` are filled by
# `mychess_app::player_report::player_labels`; `{ $n }` receives the literal
# text `{n}` (the name or the moves), replaced when a document is written.
# The words shared with the opening report are the `oprep-label-*`.

preport-title = Rapport sur le joueur
menu-tools-player-report = Rapport sur le joueur...
preport-dialog-title = Générer un rapport sur le joueur
preport-player = Joueur :
preport-color = Couleur :
preport-color-white = avec les Blancs
preport-color-black = avec les Noirs
preport-start = Position de départ :
preport-start-beginning = Début de la partie
preport-start-position = Position courante
preport-beginning = À partir de
preport-after = après { $moves }
preport-openings = Ouvertures
preport-clipbase = Vider la Clipbase et y copier les parties trouvées
preport-clipbase-confirm = La Clipbase va être vidée. Continuer ?
preport-overwrite-confirm = Remplacer le fichier « { $name } » ?
preport-change = Modifier...
preport-matching = Correspondance :
preport-matching-exact = Exacte
preport-matching-prefix = Commence par
preport-matching-contains = Contient
preport-none = Aucune partie de { $name }
preport-pov = du point de vue de { $name }
preport-no-games = Aucune partie dans la base courante

preport-err-unavailable = La base est en cours de rechargement ; réessayez dans un instant
preport-err-name = Saisissez le nom d'un joueur
preport-err-no-report = Il n'y a pas de rapport sur le joueur à utiliser
preport-stale = Le rapport n'est plus à jour
preport-err-busy = Une autre opération du rapport est en cours
preport-err-failed = Le rapport sur le joueur n'a pas pu être produit
preport-err-position = La position a trop de pièces pour la recherche
preport-err-line = Les coups du rapport ne sont pas légaux
preport-partial = Le rapport a été interrompu
preport-filter-set = Le filtre contient désormais les parties choisies
preport-saved = Rapport enregistré
preport-err-save = Le rapport n'a pas pu être enregistré
preport-err-save-base = Ce fichier est une base ouverte ; choisissez un autre nom
preport-err-view = Le navigateur n'a pas pu être lancé
preport-err-clipbase = La Clipbase ne peut pas être vidée pour recevoir ses propres parties
preport-err-no-name = La partie sur l'échiquier n'a aucun nom de joueur

preport-label-player = Joueur
preport-label-with-white = avec les Blancs
preport-label-with-black = avec les Noirs
preport-label-after = après { $n }
preport-label-openings = Ouvertures
preport-label-most-frequent-opponents = Adversaires les plus fréquents
preport-label-wins = Victoires
preport-label-draws = Nulles
preport-label-losses = Défaites
preport-label-pov = du point de vue de { $n } ; les lignes « Toutes les parties » comptent toute la base, et non les seules parties de { $n }
preport-label-none = Aucune partie de { $n }
preport-label-player-rating = Classement Elo du joueur
preport-label-opponents-rating = Classement Elo des adversaires
preport-label-player-perf = Performance du joueur
preport-label-opponents-perf = Performance des adversaires

# The window and the dialog (slice c, M7-3c).
preport-ui-recent = Joueurs récents :
preport-ui-white-of = Blancs : { $name }
preport-ui-black-of = Noirs : { $name }
preport-ui-close = Fermer
preport-ui-update = Mettre à jour
preport-ui-save = Enregistrer
preport-ui-save-title = Enregistrer le rapport sur le joueur
preport-ui-save-choose = Enregistrer sous...
preport-ui-save-dialog = Enregistrer le rapport sur le joueur
preport-ui-view-html = Voir le HTML
preport-ui-stop = Arrêter
preport-ui-progress = Production du rapport sur le joueur
preport-ui-part = Section du rapport
preport-ui-format = Format
preport-ui-part-full = Rapport complet
preport-ui-part-compact = Rapport compact
preport-ui-part-table = Table de théorie seulement
preport-ui-fmt-text = Texte
preport-ui-fmt-html = HTML
preport-ui-fmt-latex = LaTeX
preport-ui-score = { $name } a marqué +{ $wins } ={ $draws } -{ $losses } ({ $percent } %) en { $games } parties
preport-ui-report-line = { $games } parties dans { $database }
preport-ui-opponents-hint = Cliquez sur un adversaire pour voir les informations du joueur
preport-ui-opponent-row = { $games } parties, { $percent } %
preport-ui-opponent-row-year = { $games } parties, { $percent } % ({ $first })
preport-ui-opponent-row-years = { $games } parties, { $percent } % ({ $first }-{ $last })
preport-ui-rating-line = { $rating } : { $average } ({ $games } parties) ; { $perf } : { $performance } ({ $percent } % contre { $against })
preport-ui-game-elo = ({ $elo })
preport-ui-game-ref = #{ $n }
preport-ui-eco-row = { $games } parties, { $percent } %
preport-ui-games = Parties du rapport
preport-ui-games-shown = Les { $shown } premières parties sur { $total } sont listées
preport-ui-theory = Table de théorie
preport-ui-theory-row = { $count } parties, { $percent } %
preport-ui-themes = Thèmes positionnels
preport-ui-endgames = Finales
preport-ui-all = Toutes les parties
preport-ui-info = Rapport sur le joueur
preport-ui-info-tip = Produire un rapport sur les parties de ce joueur
preport-ui-white = Blancs
preport-ui-black = Noirs
