# Playing on Lichess (spec M8-3, phase c). No equivalent in the Scid.

menu-online = En ligne
menu-online-connect = Se connecter à Lichess...
menu-online-seek = Chercher une partie...
menu-online-challenge = Défier un utilisateur...
menu-online-incoming = Défis reçus ({ $number })...
menu-online-disconnect = Se déconnecter
menu-online-fics = FICS...
menu-online-remove-lock = Lever le verrou d'assistance...

action-online-connect = Se connecter à Lichess
action-online-seek = Chercher une partie sur Lichess

# Connect window
online-connect-title = Se connecter à Lichess
online-connect-steps = 1. Copiez le lien ci-dessous et ouvrez-le dans votre navigateur pour créer un jeton personnel avec les portées « Play games with the board API », « Read incoming challenges » et « Create, accept, decline challenges ».
    2. Collez le jeton ici. Il n'est jamais affiché, journalisé ni enregistré dans les préférences.
online-connect-copy-link = Copier le lien qui crée le jeton
online-connect-token-placeholder = Jeton d'accès personnel
online-connect-store = Où conserver le jeton :
online-store-keyring = Dans le trousseau du système (recommandé)
online-store-file = Dans un fichier que vous seul pouvez lire (j'accepte de le garder sur le disque)
online-store-session = Ne pas le conserver (cette session seulement)
online-connect-fairplay = Pendant que vous jouez, les moteurs, l'arbre d'ouvertures, les tables de finales et les recherches de position sont désactivés, comme l'exigent les règles de fair-play de Lichess.
online-connect-connecting = Connexion...
online-connect-saved = Utiliser le jeton enregistré ({ $login })
online-connect-button = Se connecter

# Windows
online-minutes = Minutes
online-increment = Incrément (s)
online-rated = Partie classée
online-assist-warning = Quand une partie commence, les moteurs et les requêtes sont désactivés jusqu'à la fin.
online-close = Fermer
online-no = Non
online-yes = Oui

online-seek-title = Chercher une partie
online-seek-waiting = Recherche d'un adversaire...
online-seek-cancel = Arrêter la recherche
online-seek-invalid = Lichess n'accepte pas cette cadence pour une recherche (rapide ou plus lente).
online-seek-button = Rechercher

online-challenge-title = Défier un utilisateur
online-challenge-user = Nom d'utilisateur Lichess
online-challenge-waiting = En attente de la réponse de { $user }...
online-challenge-cancel = Retirer le défi
online-challenge-invalid = Saisissez un nom d'utilisateur valide et une cadence blitz ou plus lente.
online-challenge-button = Défier
online-color-random = Au hasard
online-color-white = Blancs
online-color-black = Noirs
online-variant = Variante
online-variant-standard = Standard
online-variant-chess960 = Chess960
online-challenge-start = Position (0-959)
online-challenge-start-hint = au hasard
online-challenge-start-invalid = Saisissez une position de 0 à 959 (vide : Lichess en tire une). Une position fixe exige une partie amicale.

online-incoming-title = Défis reçus
online-incoming-empty = Aucun défi.
online-incoming-rated = { $who } : { $time }, classée
online-incoming-casual = { $who } : { $time }, amicale
online-incoming-unplayable = MyChess ne peut pas jouer celle-ci (variante ou cadence).
online-incoming-chess960 = Variante Chess960.
online-incoming-accept = Accepter
online-incoming-decline = Refuser

online-confirm-resign-title = Abandonner ?
online-confirm-resign = Voulez-vous abandonner cette partie ?
online-confirm-unlock-title = Lever le verrou d'assistance ?
online-confirm-unlock = Je comprends que la partie peut continuer sur le serveur et que je ne dois y utiliser aucune assistance.
online-confirm-quit-title = Une partie est en cours
online-confirm-quit = Fermer le programme ne met pas fin à la partie : la pendule continue de tourner sur le serveur. Fermer quand même ?

# Panel under the board
online-status-your-turn = À vous de jouer
online-status-opponent-turn = Au tour de l'adversaire
online-status-reconnecting = Reconnexion...
online-status-over = Partie terminée
online-versus = contre { $name }
online-info-rated = Classée { $time }
online-info-casual = Amicale { $time }
online-abort = Annuler
online-abort-tip = Annuler la partie avant qu'elle ne commence vraiment
online-resign = Abandonner
online-resign-tip = Abandonner la partie
online-offer-draw = Proposer la nulle
online-offer-draw-tip = Proposer la nulle à l'adversaire
online-draw-accept = Accepter la nulle
online-draw-accept-tip = Accepter la nulle proposée par l'adversaire
online-draw-decline = Refuser
online-draw-decline-tip = Refuser la nulle proposée par l'adversaire
online-takeback-accept = Accepter la reprise
online-takeback-accept-tip = Laisser l'adversaire reprendre son dernier coup
online-takeback-decline = Refuser la reprise
online-takeback-decline-tip = Refuser la reprise
online-claim = Réclamer la victoire
online-claim-tip = Gagner la partie : l'adversaire est parti
online-gone-waiting = L'adversaire est parti. Vous pourrez réclamer la victoire dans { $secs } s.
online-gone-claimable = L'adversaire est parti. Vous pouvez réclamer la victoire maintenant.
online-restore = Rétablir la partie précédente
online-restore-tip = Remettre la partie qui était dans l'éditeur auparavant
online-close-tip = Quitter cette partie
online-premove-set = Précoup enregistré (Échap l'annule)
online-link-up = Connecté
online-link-reconnecting = Reconnexion
online-link-down = Hors ligne
online-ping = { $ms } ms
online-assist-off = Partie en ligne : assistance désactivée (moteurs, arbre d'ouvertures, tables de finales et recherches)
online-remove-lock = Lever le verrou...

# End of a game
online-end-line = { $outcome } { $reason }
online-end-no-result = La partie s'est terminée sans résultat.
online-end-mate = Par échec et mat.
online-end-resign = Par abandon.
online-end-stalemate = Par pat.
online-end-timeout = Au temps.
online-end-draw = Par accord ou par les règles.
online-end-insufficient = Par matériel insuffisant.
online-end-cheat = Infraction aux règles.
online-end-variant = Par les règles de la variante.
online-end-aborted = La partie a été annulée.
online-end-unknown = Le serveur n'a pas dit pourquoi.

# Reasons for declining a challenge
online-decline-generic = L'utilisateur ne veut pas jouer maintenant.
online-decline-later = L'utilisateur demande à jouer plus tard.
online-decline-too-fast = La cadence est trop rapide pour l'utilisateur.
online-decline-too-slow = La cadence est trop lente pour l'utilisateur.
online-decline-time-control = L'utilisateur n'accepte pas cette cadence.
online-decline-rated = L'utilisateur ne joue que des parties classées.
online-decline-casual = L'utilisateur ne joue que des parties amicales.
online-decline-standard = L'utilisateur ne joue qu'aux échecs standard.
online-decline-variant = L'utilisateur ne joue pas cette variante.
online-decline-no-bot = L'utilisateur ne joue pas contre des bots.
online-decline-only-bot = L'utilisateur ne joue que contre des bots.

# Remarks of the status bar
online-notice-rejected-wrong-state = Ce n'est pas possible dans l'état actuel de la connexion.
online-notice-rejected-not-connected = Connectez-vous d'abord à Lichess.
online-notice-rejected-busy = Terminez d'abord la partie contre un moteur, le tournoi ou l'annotation.
online-notice-rejected-game-in-progress = Une partie est en cours.
online-notice-rejected-events-not-ready = La connexion n'est pas encore prête ; réessayez dans un instant.
online-notice-rejected-time-control = Lichess n'accepte pas cette cadence.
online-notice-rejected-not-your-turn = Ce n'est pas à vous de jouer.
online-notice-rejected-no-game = Aucune partie n'est en cours.
online-notice-rejected-illegal-move = Ce coup ne peut pas être joué.
online-notice-rejected-challenge = Ce défi ne peut pas être joué.
online-notice-rejected-not-available = Ce n'est pas disponible maintenant.
online-notice-rejected-bad-user = Ce n'est pas un nom d'utilisateur Lichess valide.
online-notice-rejected-move-pending = Attendez que le serveur confirme votre dernier coup.
online-notice-assistance-disabled = Désactivé pendant une partie en ligne.
online-notice-assistance-will-be-disabled = Quand une partie commencera, les moteurs et les requêtes seront désactivés.
online-notice-connected = Connecté à Lichess.
online-notice-signed-out = Déconnecté. Pour révoquer le jeton, allez sur lichess.org/account/oauth/token.
online-notice-disconnected = La connexion à Lichess ne revient pas.
online-notice-another-game = Une autre partie est en cours ailleurs ; poursuivez-la dans le navigateur.
online-notice-resumed = Une partie en cours a été reprise.
online-notice-unsupported-variant = MyChess ne joue en ligne qu'aux échecs standard ; poursuivez cette partie dans le navigateur.
online-notice-move-rejected = Le serveur a refusé votre coup : { $reason }
online-notice-move-uncertain = Le serveur n'a peut-être pas reçu votre dernier coup ; l'échiquier suit le serveur.
online-notice-resynchronised = La partie a été resynchronisée avec le serveur.
online-notice-desynced = La partie à l'écran ne peut plus suivre le serveur ; poursuivez dans le navigateur.
online-notice-game-lost = La partie n'a pas pu être suivie et a été fermée ici ; elle est peut-être encore en cours sur Lichess. Poursuivez dans le navigateur.
online-notice-search-timed-out = Aucune partie n'a commencé ; la recherche est terminée.
online-notice-challenge-declined = Défi refusé.
online-notice-challenge-declined-reason = Défi refusé : { $reason }
online-notice-imported = La partie a été enregistrée dans la Clipbase.
online-notice-already-imported = Cette partie est déjà enregistrée.
online-notice-not-imported = La partie s'est terminée sans coups et n'a pas été enregistrée.
online-notice-import-failed = La partie n'a pas pu être enregistrée.
online-notice-lock-released = Le verrou d'assistance a été levé.
online-notice-marker-cleared = La partie qui était en cours est terminée ; le verrou a disparu.
online-notice-previous-restored = La partie précédente est de retour dans l'éditeur.
online-notice-game-over = La partie est terminée.

# Failures
online-error-unauthorized = Lichess a refusé le jeton. Il a peut-être expiré ou été révoqué.
online-error-scope-missing = Il manque une permission au jeton. Créez-le de nouveau avec les portées indiquées dans le lien.
online-error-rate-limited = Trop de requêtes. Attendez { $secs } s.
online-error-network = Aucune connexion à Lichess.
online-error-timeout = Lichess n'a pas répondu à temps.
online-error-not-found = Introuvable sur Lichess.
online-error-rejected = Lichess a refusé : { $reason }
online-error-protocol = Lichess a envoyé quelque chose d'incompréhensible.
online-error-bot-account = Ce compte est un compte Bot. MyChess ne joue qu'avec des comptes humains.
online-error-insecure-url = L'adresse du serveur n'est pas sûre pour un jeton. Seul https est accepté.
online-error-no-token = Aucun jeton n'est enregistré. Collez-en un.
online-error-bad-token = Cela ne ressemble pas à un jeton Lichess.
online-error-token-store = Le jeton n'a pas pu être enregistré. Choisissez un autre emplacement et reconnectez-vous.
online-error-time-control = Lichess n'accepte pas cette cadence.
online-error-server = Lichess a un problème. Réessayez plus tard.
online-error-other = Quelque chose s'est mal passé avec Lichess.

menu-online-watch = Regarder une partie...
menu-online-stop-watch = Ne plus regarder

online-oauth-button = Se connecter avec le navigateur
online-oauth-hint = Ouvre lichess.org pour que vous y autorisiez MyChess ; aucun jeton à copier.
online-oauth-waiting = En attente de votre autorisation de MyChess dans le navigateur...
online-oauth-not-opened = Le programme n'a pas pu ouvrir le navigateur. Copiez le lien et ouvrez-le vous-même.
online-oauth-copy = Copier le lien d'autorisation
online-oauth-cancel = Annuler la connexion
online-error-login-failed = La connexion dans le navigateur n'a pas abouti.

online-watch-title = Regarder une partie
online-watch-help = Collez un lien vers une partie Lichess ou son identifiant de 8 caractères.
online-watch-placeholder = https://lichess.org/abcd1234
online-watch-delay = Les parties en cours arrivent avec 3 coups de retard.
online-watch-button = Regarder
online-watch-names = { $white } contre { $black }
online-watch-live = En train de regarder. Les parties en cours ont 3 coups de retard.
online-watch-over = La partie est terminée.
online-watch-incomplete = En train de regarder. Les coups avant cette position ne sont pas disponibles.
online-watch-stop = Ne plus regarder
online-watch-stop-tip = Fermer la partie et rétablir celle que vous aviez

online-promotion-title = Promouvoir le pion en
online-promotion-queen = Dame
online-promotion-rook = Tour
online-promotion-bishop = Fou
online-promotion-knight = Cavalier

online-takeback-propose = Demander une reprise
online-takeback-propose-tip = Demander à l'adversaire de reprendre votre dernier coup
online-claim-draw = Réclamer la nulle
online-claim-draw-tip = Demander la nulle : l'adversaire est parti
online-rematch = Revanche
online-rematch-tip = Défier de nouveau le même adversaire avec les couleurs inversées

online-notice-rejected-bad-game-ref = Ce n'est pas un lien ni un identifiant de partie Lichess.
online-notice-rejected-own-game = Vous ne pouvez pas regarder la partie que vous jouez.
online-notice-rejected-bad-variant = La position Chess960 doit être un nombre de 0 à 959, dans un défi amical (une recherche ne peut pas la fixer).
online-notice-watching = Ouverture de la partie à regarder...
online-notice-watch-ended = La partie regardée est terminée.
online-notice-watch-incomplete = Les coups avant cette position ne sont pas disponibles.
online-notice-watch-steps-dropped = Les coups sont arrivés plus vite que l'historique n'a pu être chargé et certains ont été sautés.
online-notice-browser-not-opened = Impossible d'ouvrir le navigateur : copiez le lien de la fenêtre de connexion.
online-notice-rematch-sent = Revanche proposée. En attente de la réponse.

# Arena tournaments (spec m8-13)
action-online-arena = Ouvrir un tournoi Arena de Lichess
action-online-arena-create = Créer un tournoi Arena de Lichess
action-online-berserk = Berserk dans la partie de tournoi
online-notice-rejected-arena-engaged = Mettez d'abord le tournoi en pause ou quittez-le.
online-notice-rejected-bad-arena-ref = Ce n'est pas un lien ni un identifiant de tournoi.
online-notice-not-board-compatible = Cette partie ne peut pas être jouée depuis MyChess ; continuez dans votre navigateur.
online-error-arena-forbidden = Lichess n'autorise pas ce compte à rejoindre des tournois.
online-error-not-the-creator = Seul le joueur qui a créé le tournoi peut le modifier.
online-error-form-rejected = Lichess a refusé le formulaire.
