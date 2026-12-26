# Tablebases (spec M8-8). The Scid has them in `tcl/tools/tablebase.tcl`
# (Nalimov and online); MyChess uses Syzygy files and the Lichess tablebase.
action-toggle-tablebase-pane = Afficher ou masquer le panneau des tables de finales
menu-tools-tablebase = Tables de finales
pane-tablebase = Tables de finales
pane-close-tablebase = Fermer le panneau des tables de finales
file-dialog-tablebase-dir = Choisir un dossier contenant des fichiers de tables Syzygy

tablebase-source-local = Local (Syzygy)
tablebase-source-online = En ligne (Lichess)
tablebase-position-result = Position : { $result }
tablebase-counts = Gains { $wins }, nulles { $draws }, pertes { $losses }, inconnu { $unknown }
tablebase-no-moves = La partie est terminée dans cette position.

tablebase-col-move = Coup
tablebase-col-result = Résultat
tablebase-col-dtz = DTZ
tablebase-col-dtm = DTM
tablebase-dtz-tip = Distance au zéro : demi-coups jusqu'à la prochaine capture ou au prochain coup de pion, le résultat étant conservé. Ce n'est pas le nombre de coups jusqu'au mat.
tablebase-dtm-tip = Distance au mat. Syzygy n'a pas cette valeur ; seule la source en ligne la donne, pour certaines positions.
tablebase-mate-in = #{ $moves }
tablebase-best-tip = Meilleur coup

tablebase-result-win = Victoire
tablebase-result-maybe-win = Victoire ?
tablebase-result-cursed-win = Victoire maudite
tablebase-result-draw = Nulle
tablebase-result-blessed-loss = Défaite bénie
tablebase-result-maybe-loss = Défaite ?
tablebase-result-loss = Défaite
tablebase-result-unknown = Inconnu
tablebase-result-cursed-win-tip = Une victoire, mais la règle des 50 coups la transforme en nulle.
tablebase-result-blessed-loss-tip = Une défaite, mais la règle des 50 coups la transforme en nulle.
tablebase-result-maybe-tip = La distance est arrondie : c'est le compteur des 50 coups qui décide.

tablebase-status-not-configured = Aucune table de finales n'est activée. Activez les fichiers Syzygy locaux ou la table en ligne ci-dessous.
tablebase-status-locked = Les tables de finales ne sont pas disponibles pendant une partie en ligne.
tablebase-status-loading = Lecture des dossiers de tables...
tablebase-status-waiting = Recherche de la position...
tablebase-status-stale = Affichage de la position précédente.

tablebase-issue-no-tables = Aucun fichier Syzygy n'a été trouvé dans les dossiers.
tablebase-issue-too-many-pieces = { $pieces } pièces : la table ne couvre que jusqu'à { $max }.
tablebase-issue-too-few-pieces = Deux rois seulement : il n'y a rien à chercher.
tablebase-issue-castling = Il reste un droit de roque : les tables de finales ne le couvrent pas.
tablebase-issue-missing-table = La table { $material } n'est pas disponible.
tablebase-issue-corrupt = La table { $material } est endommagée.
tablebase-issue-network = Aucune connexion au serveur de tables.
tablebase-issue-timed-out = La table de finales a mis trop de temps à répondre.
tablebase-issue-rate-limited = Le serveur demande une pause : réessayez dans { $seconds } s.
tablebase-issue-server = Le serveur de tables a échoué.
tablebase-issue-invalid = La réponse du serveur n'a pas pu être comprise.
tablebase-issue-internal = La table de finales a échoué de façon inattendue.

tablebase-config = Réglages
tablebase-config-tip = Afficher ou masquer les réglages des tables de finales
tablebase-config-local = Tables locales (fichiers Syzygy)
tablebase-config-online = Table en ligne (Lichess)
tablebase-config-online-privacy = Activer cette option envoie la position (FEN) à tablebase.lichess.ovh. Rien n'est envoyé lorsqu'elle est désactivée.
tablebase-config-folders = Dossiers contenant les fichiers .rtbw et .rtbz
tablebase-config-folder-placeholder = Saisissez ou collez un dossier
tablebase-config-add = Ajouter
tablebase-config-browse = Parcourir...
tablebase-config-remove = Retirer
tablebase-config-reload = Relire
tablebase-config-dir-counts = { $wdl } WDL, { $dtz } DTZ
tablebase-config-dir-unreadable = introuvable
tablebase-config-dir-uppercase =
    { $count ->
        [one] { $count } fichier a une extension en majuscules (.RTBW ou .RTBZ) et est ignoré : renommez-le en minuscules
       *[other] { $count } fichiers ont une extension en majuscules (.RTBW ou .RTBZ) et sont ignorés : renommez-les en minuscules
    }
tablebase-config-dir-bad =
    { $count ->
        [one] { $count } fichier inutilisable
       *[other] { $count } fichiers inutilisables
    }
tablebase-config-summary = Fichiers : WDL { $wdl }, DTZ { $dtz } ; table la plus grande : { $pieces } pièces
tablebase-config-help = Les tables ne sont pas fournies. Téléchargez-les depuis tablebase.lichess.ovh/tables (3-4-5 pièces : environ 1 Gio ; 6 pièces : environ 150 Gio) et choisissez leur dossier ici.

tablebase-train = S'entraîner
tablebase-train-tip = Jouez cette position contre la table de finales ; les résultats sont masqués
tablebase-train-stop = Arrêter l'entraînement
tablebase-train-new = Nouvelle position
tablebase-train-new-tip = Remplace la partie par une position au hasard avec ce matériel et lance l'entraînement
tablebase-train-material-placeholder = Matériel, par exemple KRvKP
tablebase-train-go = Lancer
tablebase-train-status =
    Entraînement avec les { $side } : { $moves ->
        [one] { $moves } coup
       *[other] { $moves } coups
    }, { $slips ->
        [one] { $slips } faux pas
       *[other] { $slips } faux pas
    }. Position de départ : { $grade }.
tablebase-train-thinking = La table de finales répond...
tablebase-train-your-move = À vous de jouer.
tablebase-side-white = Blancs
tablebase-side-black = Noirs
tablebase-grade-win = gagnante
tablebase-grade-draw = nulle
tablebase-grade-loss = perdante
tablebase-verdict-converted = Vous avez converti le gain.
tablebase-verdict-held = Vous avez tenu la nulle.
tablebase-verdict-escaped = Vous avez obtenu plus que ne valait la position.
tablebase-verdict-lost-as-expected = La position était perdue et la table de finales a gagné.
tablebase-verdict-failed = Vous avez laissé filer le résultat.
tablebase-verdict-inconclusive = L'entraînement s'est terminé sans résultat.
tablebase-end-checkmate = Échec et mat.
tablebase-end-stalemate = Pat.
tablebase-end-insufficient-material = Nulle : matériel insuffisant pour mater.
tablebase-end-fifty-moves = Nulle par la règle des 50 coups.
tablebase-end-repetition = Nulle par répétition.
tablebase-end-out-of-range = La position est sortie de la table de finales.
tablebase-outcome-summary =
    { $moves ->
        [one] { $moves } coup
       *[other] { $moves } coups
    }, { $slips ->
        [one] { $slips } faux pas
       *[other] { $slips } faux pas
    }.
tablebase-dismiss = Fermer

tablebase-notice-busy = Terminez d'abord la partie, le tournoi, l'entraînement ou la boîte de dialogue ouverte
tablebase-notice-not-at-end = Allez à la fin de la ligne pour vous entraîner
tablebase-notice-nothing-to-train = Activez une table de finales et utilisez une position qui n'est pas terminée
tablebase-notice-bad-material = Ce n'est pas un matériel tel que KRvKP
tablebase-notice-folder-not-saved = Ce nom de dossier ne peut pas être conservé dans les réglages
tablebase-notice-too-many-folders = La liste des dossiers est pleine
