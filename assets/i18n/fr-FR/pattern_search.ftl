# Search for tactics and patterns (spec M6-2, slice d). The sentences of the
# cards are built from a key plus arguments (see the rustdoc of
# `mychess_app::Sentence`): a region is written with its own preposition and
# the front-end drops "anywhere" from inside a sentence.

menu-search-pattern = Tactiques et motifs...

pattern-title = Tactiques et motifs
pattern-tab-presets = Prêts à l'emploi
pattern-tab-advanced = Personnalisé
pattern-presets-hint = Choisissez une tactique et appuyez sur Rechercher.
pattern-customize = Personnaliser
pattern-customize-tip = Copier ce motif dans l'onglet Personnalisé pour le modifier
pattern-run = Rechercher
pattern-stop = Arrêter
pattern-stop-tip = Arrêter la recherche ; le filtre reste tel quel
pattern-close = Fermer
pattern-hide = Afficher l'échiquier
pattern-hide-tip = Masquer cette fenêtre pour voir les occurrences sur l'échiquier
pattern-show = Tactiques et motifs
pattern-show-tip = Rouvrir la fenêtre de recherche
pattern-test-game = Tester sur cette partie
pattern-test-game-tip = Appliquer le motif à la seule partie affichée sur l'échiquier, sans toucher au filtre
pattern-test-result = { $count ->
    [one] Se vérifie à une position de cette partie
   *[other] Se vérifie à { $count } positions de cette partie
}
pattern-test-none = Ne se vérifie nulle part dans cette partie

# Scope and execution.
pattern-scope-title = Où chercher
pattern-op = Réglage du filtre
pattern-op-reset = Chercher dans toutes les parties
pattern-op-and = Restreindre le filtre
pattern-op-or = Ajouter au filtre
pattern-reference = Rechercher dans la base
pattern-reference-none = Choisissez une base
pattern-move-range = Numéro de coup
pattern-hold = Doit se vérifier pendant au moins
pattern-hold-unit = { $count ->
    [one] demi-coup
   *[other] demi-coups
}
pattern-end-only = Position finale seulement
pattern-ignore-colors = Ignorer les couleurs
pattern-progress = { $done } sur { $total } parties
pattern-summary = { $matched } / { $start } parties ({ $secs } s)
pattern-interrupted = Recherche interrompue
pattern-unknown = { $count ->
    [one] Une position trop complexe à vérifier
   *[other] { $count } positions trop complexes à vérifier
}
pattern-unreadable = { $count ->
    [one] Une partie illisible
   *[other] { $count } parties illisibles
}
pattern-cost-title = Recherche longue
pattern-cost-warning = Cette recherche peut prendre beaucoup de temps (environ { $positions } positions dans { $games } parties). Continuer ?
pattern-cost-yes = Rechercher quand même
pattern-cost-no = Annuler

# Occurrences.
pattern-occurrence = Occurrence { $n } sur { $total }
pattern-occurrence-test = Test : occurrence { $n } sur { $total }
pattern-hit-prev = Occurrence précédente
pattern-hit-next = Occurrence suivante
pattern-hit-clear = Oublier les occurrences
pattern-hit-none = Aucune occurrence dans cette partie

# Presets.
pattern-preset-mate-in = Mat en { $n }
pattern-preset-pin = Clouage
pattern-preset-fork = Fourchette
pattern-preset-skewer = Enfilade
pattern-preset-discovered = Attaque à la découverte
pattern-preset-double-attack = Attaque double
pattern-preset-sacrifice = Sacrifice
pattern-preset-hanging = Pièce en prise
pattern-preset-passed-pawn = Pion passé
pattern-preset-exposed-king = Roi exposé
pattern-preset-back-rank = Mat du couloir
pattern-preset-promotion = Promotion
pattern-preset-iqp = Pion dame isolé (Blancs)
pattern-preset-iqp-black = Pion dame isolé (Noirs)
pattern-preset-iqp-both = Pions dame isolés (des deux côtés)
pattern-preset-hanging-pawns = Pions pendants
pattern-preset-maroczy = Étau Maróczy
pattern-preset-fianchetto-light = Fianchetto (fou de cases blanches)
pattern-preset-fianchetto-dark = Fianchetto (fou de cases noires)
pattern-preset-fianchetto-four = Double fianchetto
pattern-preset-opposite-castling = Roques opposés
pattern-preset-mate-in-desc = Un camp a un mat dans le nombre de coups choisi.
pattern-preset-pin-desc = Une pièce ne peut pas bouger sans exposer une pièce de plus grande valeur.
pattern-preset-fork-desc = Une pièce attaque en même temps deux cibles qui valent la peine d'être prises.
pattern-preset-skewer-desc = Une pièce de valeur est attaquée et doit bouger, ce qui expose celle qui est derrière elle.
pattern-preset-discovered-desc = En bougeant, une pièce ouvre la ligne d'une autre.
pattern-preset-double-attack-desc = Un coup attaque deux cibles en même temps.
pattern-preset-sacrifice-desc = Du matériel est cédé puis récupéré, ou cela finit par un mat.
pattern-preset-hanging-desc = Une pièce est attaquée et personne ne la défend.
pattern-preset-passed-pawn-desc = Un pion sans pion adverse devant lui ni à côté de son chemin.
pattern-preset-exposed-king-desc = Le roi a perdu la protection de ses pions.
pattern-preset-back-rank-desc = Échec et mat sur la première rangée, le roi étant enfermé par ses propres pions.
pattern-preset-promotion-desc = Un pion atteint la dernière rangée et se transforme en une autre pièce.
pattern-preset-iqp-desc = Pion blanc en d4, sans pion blanc sur les colonnes c et e.
pattern-preset-iqp-black-desc = Pion noir en d5, sans pion noir sur les colonnes c et e.
pattern-preset-iqp-both-desc = Pions dame isolés des deux côtés.
pattern-preset-hanging-pawns-desc = Pions côte à côte en c et d, sans pions en b et e.
pattern-preset-maroczy-desc = Pions blancs en c4 et e4, sans pion blanc sur la colonne d.
pattern-preset-fianchetto-light-desc = Le fou de cases blanches sur la grande diagonale.
pattern-preset-fianchetto-dark-desc = Le fou de cases noires sur la grande diagonale.
pattern-preset-fianchetto-four-desc = Les deux fous sur les grandes diagonales.
pattern-preset-opposite-castling-desc = Un roi a fait le grand roque, l'autre le petit.

# Parameters of the presets.
pattern-param-by = Qui
pattern-param-n = Coups pour mater
pattern-param-mate-mode = Mat
pattern-param-max-nodes = Effort de recherche (positions)
pattern-param-piece = Pièce
pattern-param-target-piece = Pièce cible
pattern-param-against-king = Cloué sur le roi
pattern-param-discovery = Type
pattern-param-min-net = Matériel cédé (au moins)
pattern-param-outcome = Ensuite
pattern-param-within = Coups pour récupérer
pattern-param-require-win = Seulement dans les parties gagnées par ce camp
pattern-param-min-own-rank = Avancé jusqu'à la rangée
pattern-param-rank-any = Quelconque
pattern-param-other = Option
pattern-mate-mode-played = Mat qui a été joué
pattern-mate-mode-available = Tout mat qui était possible
pattern-mate-forcing-only = Seulement les mats qui commencent par un échec
pattern-discovery-attack = Attaque
pattern-discovery-check = Échec
pattern-discovery-double-check = Échec double
pattern-any-piece-hint = Si aucune pièce n'est choisie, toute pièce convient.

# Values.
pattern-who-white = Blancs
pattern-who-black = Noirs
pattern-who-any = L'un ou l'autre camp
pattern-who-mover = Camp au trait
pattern-who-opponent = Camp adverse
pattern-role-king = roi
pattern-role-queen = dame
pattern-role-rook = tour
pattern-role-bishop = fou
pattern-role-knight = cavalier
pattern-role-pawn = pion
pattern-role-any = n'importe quelle pièce
pattern-role-minor = pièce mineure
pattern-phase-opening = ouverture
pattern-phase-middlegame = milieu de partie
pattern-phase-endgame = finale
pattern-status-check = en échec
pattern-status-checkmate = mat
pattern-status-stalemate = pat
pattern-result-white-wins = Les Blancs gagnent
pattern-result-draw = nulle
pattern-result-black-wins = Les Noirs gagnent
pattern-result-unknown = résultat inconnu
pattern-flag-yes = oui
pattern-flag-no = non
pattern-flag-both = indifférent
pattern-castle-none = aucun
pattern-castle-short = petit roque
pattern-castle-long = grand roque
pattern-castle-any = quelconque
pattern-gain-any = toute attaque
pattern-gain-undefended = seulement si elle n'est pas défendue
pattern-gain-wins-material = seulement si cela gagne du matériel
pattern-when-any = à tout moment
pattern-when-actor-just-moved = juste après que la pièce a bougé
pattern-when-actor-to-move = quand son camp a le trait
pattern-outcome-recovered = le matériel est récupéré
pattern-outcome-mate = cela finit par un mat
pattern-outcome-either = le matériel est récupéré ou cela finit par un mat
pattern-outcome-any = rien d'autre n'est exigé
pattern-bishops-either = Fous quelconques
pattern-bishops-same = fous sur des cases de même couleur
pattern-bishops-opposite = fous de couleurs opposées
pattern-list-and = { $head } et { $last }
pattern-list-or = { $head } ou { $last }

# Regions.
pattern-region-anywhere = n'importe où
pattern-region-kind-anywhere = N'importe où
pattern-region-kind-squares = Cases
pattern-region-kind-file = Colonne
pattern-region-kind-rank = Rangée
pattern-region-kind-own-rank = Rangée propre
pattern-region-kind-rect = Rectangle
pattern-region-kind-named = Zone
pattern-region-pick = Cliquez sur les cases pour les choisir
pattern-region-use-marks = Utiliser les cases marquées
pattern-region-clear = Effacer
pattern-region-from = De
pattern-region-to = À

# The pieces of the sentences of the cards.
pattern-ref-actor = { $piece } ({ $side }){ $where }
pattern-ref-target = { $piece }{ $where }
pattern-material-count =
    { $piece } ({ $side }) : { $same ->
        [1] { $min }
       *[other] { $min } à { $max }
    }
pattern-material-diff =
    différence (Blancs - Noirs) : { $same ->
        [1] { $min }
       *[other] { $min } à { $max }
    }

# The sentences of the cards.
pattern-sentence-piece = { $side } : { $piece }{ $where }
pattern-sentence-piece-none = { $side } : { $piece }{ $where } (nombre : 0)
pattern-sentence-piece-exactly = { $side } : { $piece }{ $where } (nombre : { $count })
pattern-sentence-piece-between = { $side } : { $piece }{ $where } (nombre : { $min } à { $max })
pattern-sentence-piece-at-least = { $side } : { $piece }{ $where } (nombre : au moins { $min })
pattern-sentence-material = Matériel : { $parts }
pattern-sentence-material-any = Matériel : quelconque
pattern-sentence-side-to-move = Trait : { $side }
pattern-sentence-phase = Phase : { $phase }
pattern-sentence-status = Le camp au trait est { $status }
pattern-sentence-move-previous = Coup précédent : { $by }, { $piece }{ $from }{ $to } ; prise : { $capture } ; échec : { $check } ; promotion : { $promotion } ; roque : { $castling }
pattern-sentence-move-next = Coup suivant : { $by }, { $piece }{ $from }{ $to } ; prise : { $capture } ; échec : { $check } ; promotion : { $promotion } ; roque : { $castling }
pattern-sentence-result = Résultat de la partie : { $results }
pattern-sentence-passed-pawn = { $side } : pion passé{ $where } (au moins { $min })
pattern-sentence-isolated-pawn = { $side } : pion isolé{ $where } (au moins { $min })
pattern-sentence-doubled-pawns = { $side } : pions doublés{ $where } (au moins { $min })
pattern-sentence-exposed-king = { $side } : roi exposé{ $where }
pattern-sentence-bishop-pair = { $side } : a la paire de fous
pattern-sentence-attacks =
    { $actor } attaque { $target } ({ $gain } ; { $when }{ $new ->
        [1]  ; créé par le dernier coup
       *[other] { "" }
    })
pattern-sentence-defends =
    { $actor } défend { $target } ({ $when }{ $new ->
        [1]  ; créé par le dernier coup
       *[other] { "" }
    })
pattern-sentence-pin =
    { $actor } cloue { $target } sur { $behind } ({ $when }{ $new ->
        [1]  ; créé par le dernier coup
       *[other] { "" }
    })
pattern-sentence-skewer =
    { $actor } enfile { $target } devant { $behind } ({ $when }{ $new ->
        [1]  ; créé par le dernier coup
       *[other] { "" }
    })
pattern-sentence-fork =
    { $actor } attaque en fourchette { $count } cibles ou plus parmi : { $target } ({ $when }{ $new ->
        [1]  ; créé par le dernier coup
       *[other] { "" }
    })
pattern-sentence-discovered-attack = { $by } : attaque à la découverte (pièce déplacée : { $piece })
pattern-sentence-discovered-check = { $by } : échec à la découverte (pièce déplacée : { $piece })
pattern-sentence-double-check = { $by } : échec double (pièce déplacée : { $piece })
pattern-sentence-double-attack = { $by } : attaque double
pattern-sentence-sacrifice = { $by } : sacrifie { $piece } (perte nette d'au moins { $net }) ; { $outcome } en { $within } { $within ->
    [one] coup
   *[other] coups
}
pattern-sentence-mate =
    { $by } : mat en { $same ->
        [1] { $min }
       *[other] { $min } à { $max }
    } { $max ->
        [one] coup
       *[other] coups
    } ({ $mode }{ $forcing ->
        [1]  ; { pattern-mate-forcing-only }
       *[other] { "" }
    })

# The editor.
pattern-add-condition = Ajouter une condition
pattern-cat-logic = Groupes
pattern-cat-pieces = Pièces et cases
pattern-cat-relations = Relations
pattern-cat-tactics = Tactiques
pattern-cat-structure = Structure et sécurité du roi
pattern-cat-move = Coup et état
pattern-group-all = Toutes ces conditions (ET)
pattern-group-any = L'une de ces conditions (OU)
pattern-group-not = Pas ceci (NON)
pattern-group-short-all = ET
pattern-group-short-any = OU
pattern-group-short-not = NON
pattern-cond-piece = Pièce sur des cases
pattern-cond-material = Matériel
pattern-cond-side = Trait
pattern-cond-phase = Phase
pattern-cond-status = État
pattern-cond-previous-move = Coup précédent
pattern-cond-next-move = Coup suivant
pattern-cond-result = Résultat de la partie
pattern-cond-passed-pawn = Pion passé
pattern-cond-isolated-pawn = Pion isolé
pattern-cond-doubled-pawns = Pions doublés
pattern-cond-exposed-king = Roi exposé
pattern-cond-bishop-pair = Paire de fous
pattern-cond-attacks = Attaque
pattern-cond-defends = Défend
pattern-cond-pins = Cloue
pattern-cond-skewers = Enfile
pattern-cond-forks = Fait une fourchette
pattern-cond-discovered = Attaque à la découverte
pattern-cond-double-attack = Attaque double
pattern-cond-sacrifice = Sacrifice
pattern-cond-mate = Mat en N
pattern-empty-tree = Ajoutez une condition pour commencer.
pattern-pick-card = Choisissez une carte pour la modifier.
pattern-remove = Supprimer
pattern-move-up = Monter
pattern-move-down = Descendre
pattern-wrap = Grouper dans
pattern-unwrap = Dégrouper
pattern-change-group = Transformer en
pattern-new = Nouveau motif
pattern-name-label = Nom
pattern-name-placeholder = Nom du motif
pattern-description-placeholder = Description (facultative)
pattern-issue-here = Corrigez d'abord cette carte.
pattern-field-side = Camp
pattern-field-piece = Pièce
pattern-field-where = Cases
pattern-field-actor = Pièce agissante
pattern-field-target = Cible
pattern-field-behind = Pièce derrière
pattern-field-count = Nombre
pattern-field-min = Au moins
pattern-field-max = Au plus
pattern-field-limit = Limite
pattern-field-diff = Différence
pattern-field-bishops = Fous
pattern-field-gain = Gain
pattern-field-when = Quand
pattern-field-new = Seulement si le dernier coup l'a créé
pattern-field-targets = Nombre de cibles
pattern-field-capture = Prise
pattern-field-check = Échec
pattern-field-promotion = Promotion
pattern-field-castling = Roque
pattern-field-net = Perte nette (au moins)
pattern-field-within = En (coups)
pattern-field-outcome = Ensuite
pattern-field-mate-min = Minimum de coups
pattern-field-mate-max = Maximum de coups
pattern-field-nodes = Effort de recherche
pattern-field-phase = Phase
pattern-field-status = État
pattern-field-results = Résultats
pattern-field-discovery = Type
pattern-field-moved = Pièce qui a bougé

# My patterns.
pattern-saved-title = Mes motifs
pattern-save = Enregistrer le motif...
pattern-save-tip = Enregistrer le motif sous ce nom
pattern-import = Importer...
pattern-export = Exporter...
pattern-import-title = Importer un motif
pattern-export-title = Exporter le motif
pattern-file-filter = Motifs MyChess
pattern-saved-empty = Aucun motif enregistré pour l'instant.
pattern-saved-load-tip = Ouvrir ce motif dans l'onglet Personnalisé
pattern-saved-delete-tip = Supprimer ce motif
pattern-saved-damaged = (fichier illisible)
pattern-saved-no-folder = Il n'y a pas de dossier pour les motifs enregistrés.

# Remarks.
pattern-notice-unknown-preset = Il n'y a pas de motif prêt à l'emploi nommé { $name }.
pattern-notice-unknown-preset-blank = Il n'y a pas de motif prêt à l'emploi.
pattern-notice-no-database = Il n'y a aucune base à parcourir.
pattern-notice-stale = La base a changé pendant la recherche ; le résultat a été abandonné.
pattern-notice-failed = La recherche n'a pas pu être menée à son terme.
pattern-notice-hits-failed = Les occurrences dans cette partie n'ont pas pu être calculées.
pattern-notice-no-saved-folder = Il n'y a pas de dossier pour les motifs enregistrés.
pattern-notice-saved = Motif « { $name } » enregistré.
pattern-notice-deleted = Motif « { $name } » supprimé.
pattern-notice-saved-not-found = Il n'y a pas de motif enregistré nommé « { $name } ».
pattern-notice-invalid-saved-name = Ce nom ne peut pas être utilisé pour un motif.
pattern-notice-saved-failed = Le motif enregistré n'a pas pu être lu ou écrit.
pattern-notice-imported = Motif « { $name } » importé.
pattern-notice-import-failed = Le motif n'a pas pu être importé.
pattern-notice-exported = Motif exporté.
pattern-notice-export-failed = Le motif n'a pas pu être exporté.
pattern-error-empty-group = Ce groupe est vide.
pattern-error-too-deep = Le motif comporte trop de niveaux imbriqués.
pattern-error-too-many-nodes = Le motif comporte trop de conditions.
pattern-error-mover-not-allowed = « Camp au trait » ne peut pas être utilisé ici : après le coup, utilisez « Camp adverse ».
pattern-error-invalid = Valeur non valide dans { $path }.
pattern-error-invalid-param = Valeur non valide pour « { $field } ».
pattern-error-file = Impossible de lire ce fichier de motif.
pattern-error-newer-version = Ce motif a été enregistré par une version plus récente de MyChess.
pattern-edit-refused-bad-path = Cette carte n'existe plus.
pattern-edit-refused-not-a-group = Seul un groupe ET / OU accepte de nouveaux éléments.
pattern-edit-refused-root = Le premier groupe ne peut être ni supprimé ni déplacé.
pattern-edit-refused-too-deep = Les groupes seraient imbriqués trop profondément.
pattern-edit-refused-too-many-nodes = Le motif aurait trop de conditions.
pattern-edit-refused-group-full = Un groupe accepte au plus { $limit } éléments.
pattern-edit-refused-move-into-itself = Une carte ne peut pas être déplacée dans elle-même.
pattern-edit-refused-needs-one-item = Le groupe doit avoir exactement un élément.
pattern-edit-refused-no-region = Cette carte n'a pas de cases à définir.
pattern-edit-refused-no-marks = Le commentaire sur l'échiquier ne marque aucune case.

pattern-region-squares =
    { $mode ->
        [from] depuis { $squares }
        [to] vers { $squares }
       *[at] sur { $squares }
    }

pattern-region-file =
    { $mode ->
        [from] depuis la colonne { $file }
        [to] vers la colonne { $file }
       *[at] sur la colonne { $file }
    }

pattern-region-rank =
    { $mode ->
        [from] depuis la rangée { $rank }
        [to] vers la rangée { $rank }
       *[at] sur la rangée { $rank }
    }

pattern-region-own-rank =
    { $mode ->
        [from] depuis sa propre rangée { $rank }
        [to] vers sa propre rangée { $rank }
       *[at] sur sa propre rangée { $rank }
    }

pattern-region-rect =
    { $mode ->
        [from] depuis l'intérieur du rectangle { $from }-{ $to }
        [to] vers l'intérieur du rectangle { $from }-{ $to }
       *[at] à l'intérieur du rectangle { $from }-{ $to }
    }

pattern-region-named-center =
    { $mode ->
        [from] depuis les cases centrales
        [to] vers les cases centrales
       *[at] sur les cases centrales
    }

pattern-region-named-extended-center =
    { $mode ->
        [from] depuis le centre élargi
        [to] vers le centre élargi
       *[at] dans le centre élargi
    }

pattern-region-named-queen-side =
    { $mode ->
        [from] depuis l'aile dame
        [to] vers l'aile dame
       *[at] sur l'aile dame
    }

pattern-region-named-king-side =
    { $mode ->
        [from] depuis l'aile roi
        [to] vers l'aile roi
       *[at] sur l'aile roi
    }

pattern-region-named-white-half =
    { $mode ->
        [from] depuis la moitié de l'échiquier des Blancs
        [to] vers la moitié de l'échiquier des Blancs
       *[at] dans la moitié de l'échiquier des Blancs
    }

pattern-region-named-black-half =
    { $mode ->
        [from] depuis la moitié de l'échiquier des Noirs
        [to] vers la moitié de l'échiquier des Noirs
       *[at] dans la moitié de l'échiquier des Noirs
    }

pattern-region-named-light-squares =
    { $mode ->
        [from] depuis les cases blanches
        [to] vers les cases blanches
       *[at] sur les cases blanches
    }

pattern-region-named-dark-squares =
    { $mode ->
        [from] depuis les cases noires
        [to] vers les cases noires
       *[at] sur les cases noires
    }

pattern-region-named-edge =
    { $mode ->
        [from] depuis le bord de l'échiquier
        [to] vers le bord de l'échiquier
       *[at] sur le bord de l'échiquier
    }

pattern-region-named-long-diagonals =
    { $mode ->
        [from] depuis les grandes diagonales
        [to] vers les grandes diagonales
       *[at] sur les grandes diagonales
    }
