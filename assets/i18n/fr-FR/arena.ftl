# Lichess Arena tournaments (spec m8-13). No equivalent in the Scid: the
# tournament of the Scid is between engines (see tournament.ftl).
# Phase b holds the texts of the state machine; the window of phase c adds
# its own.

menu-online-arena = Tournoi Arena...
menu-online-arena-create = Créer un tournoi Arena...
menu-online-arena-leave = Mettre en pause ou quitter le tournoi

# What the user is doing
arena-state-none = Aucun tournoi
arena-state-loading = Chargement...
arena-state-viewing = Non inscrit
arena-state-joining = Inscription...
arena-state-registered = Inscrit
arena-state-waiting = En attente d'un appariement...
arena-state-playing = Partie de tournoi en cours
arena-state-paused = En pause
arena-state-ended = Tournoi terminé

# Refusals
arena-refused-bad-ref = Ce n'est pas un lien ni un identifiant de tournoi.
arena-refused-swiss = Les tournois suisses ne sont pas encore pris en charge.
arena-refused-game-link = C'est une partie ; utilisez « Regarder une partie ».
arena-refused-no-arena = Aucun tournoi n'est ouvert.
arena-refused-time-control = MyChess ne joue pas cette cadence ; vous pouvez seulement suivre ce tournoi.
arena-refused-variant = MyChess ne joue pas cette variante ; vous pouvez seulement suivre ce tournoi.
arena-refused-team-battle = Les batailles d'équipes ne sont pas prises en charge.
arena-refused-finished = Ce tournoi est terminé.
arena-refused-scope-missing = Ce jeton ne peut pas rejoindre de tournois. Utilisez « Autoriser les tournois... » pour le permettre.
arena-refused-game-in-progress = Terminez d'abord la partie.
arena-refused-events-not-ready = Pas encore connecté à Lichess ; la prochaine partie n'arriverait pas.
arena-refused-too-many-joins = Trop de tentatives d'affilée ; attendez un instant.
arena-refused-form = Vérifiez les champs signalés dans le formulaire.
arena-refused-wrong-state = Cela ne peut pas être fait maintenant.

# Notices
arena-notice-joined = Vous êtes inscrit au tournoi.
arena-notice-paused = Vous êtes en pause ; vos points sont conservés.
arena-notice-left = Vous avez quitté le tournoi.
arena-notice-pause-not-over = Votre pause n'est pas encore terminée.
arena-notice-wrong-entry-code = Mot de passe ou code d'entrée incorrect.
arena-notice-restrictions = Vous ne remplissez pas les conditions d'entrée de ce tournoi.
arena-notice-not-allowed = Lichess n'autorise pas ce compte à rejoindre les arènes.
arena-notice-too-many-joins = Vous rejoignez trop de tournois à la fois.
arena-notice-withdrawn-no-move = Vous avez été retiré du tournoi faute d'avoir joué. Appuyez sur Reprendre.
arena-notice-paused-unplayable = L'organisateur a changé la pendule pour une cadence que MyChess ne joue pas : vous avez été mis en pause.
arena-notice-pairing-stuck = Impossible de s'inscrire à un appariement ; vérifiez la connexion.
arena-notice-created = Tournoi créé.
arena-notice-create-uncertain = La réponse n'est pas arrivée. Vérifiez sur lichess.org si le tournoi existe avant de réessayer.
arena-notice-saved = Tournoi enregistré.
arena-notice-terminated = Tournoi arrêté.
arena-notice-not-the-creator = Seul le joueur qui a créé le tournoi peut faire cela.
arena-notice-forbidden = Lichess n'autorise pas ce compte à rejoindre des tournois.
arena-notice-not-found = Tournoi introuvable.

# Window of the tournament (phase c)
pane-arena = Tournoi Lichess
arena-empty = Aucun tournoi. Ouvrez-en un depuis le menu En ligne.
arena-tab-info = Tournoi
arena-tab-standing = Classement
arena-tab-games = Parties

arena-open-title = Ouvrir un tournoi
arena-open-field = Lien ou identifiant du tournoi
arena-open-button = Voir le tournoi

arena-state-created = Commence dans { $time }
arena-state-started = En cours, { $time } restant
arena-state-finished = Terminé

arena-pace-not-playable = MyChess ne peut pas jouer à ce rythme (moins de 8 minutes de durée estimée). Vous pouvez le suivre, mais pas le rejoindre. Rythmes jouables : 8+0, 10+0, 6+3, 5+5, 15+10...
arena-variant-unsupported = Cette variante n'est pas prise en charge : suivi seulement.
arena-team-battle-unsupported = Les batailles d'équipes ne sont pas prises en charge : suivi seulement.

arena-join = Rejoindre
arena-pause = Pause
arena-resume = Reprendre
arena-leave = Quitter le tournoi
arena-forget = Ne plus suivre
arena-refresh = Actualiser
arena-updated-ago = Mis à jour il y a { $secs } s
arena-stale = Aucune mise à jour depuis { $secs } s.
arena-copy-link = Copier le lien
arena-terminate = Arrêter le tournoi
arena-terminate-confirm = Cela met fin au tournoi pour tous les joueurs.
arena-quit-confirm = Une partie de tournoi est en cours. Fermer MyChess n'y met pas fin : votre pendule continue de tourner sur Lichess.
arena-quit-warning = Dans un tournoi, perdre au temps compte comme une défaite.
arena-confirm-title = Confirmer
arena-confirm-yes = Oui
arena-confirm-no = Non

arena-password-title = Mot de passe ou code d'entrée
arena-password-hint = Si l'organisateur vous a donné un mot de passe ou un code, saisissez-le. Laissez vide sinon.
arena-password-field = Mot de passe ou code

arena-waiting = En attente d'un appariement... { $time }
arena-waiting-others = En attente d'autres joueurs.
arena-pairings-closed = Les appariements sont clos ; le tournoi se termine dans { $time }.
arena-first-move = Jouez votre premier coup dans { $secs } s, sinon vous quittez le tournoi.
arena-paused = Vous êtes en pause ; vos points sont conservés.
arena-registered = Vous êtes inscrit. Les appariements commencent avec le tournoi.
arena-playing = Vous jouez une partie de tournoi.
arena-berserk = Berserk
arena-berserk-tip = Divisez votre temps par deux pour gagner un point de plus en cas de victoire
arena-your-rank = Votre place : #{ $rank } sur { $total }, { $score } points

arena-info-by = Par { $name }
arena-info-clock = { $clock }, { $minutes } min, { $players } joueurs
arena-info-variant = Variante : { $variant }
arena-info-rated = Classé
arena-info-casual = Amical
arena-info-berserk = Berserk autorisé
arena-info-private = Nécessite un mot de passe ou un code
arena-conditions = Conditions d'entrée
arena-condition-line = « { $condition } » : { $verdict }
arena-reauth = Ce jeton ne peut pas rejoindre ni créer de tournois.
arena-reauth-button = Autoriser les tournois...
arena-scope-checkbox = Autoriser aussi à rejoindre et à créer des tournois Arena
arena-scope-help = Permet à MyChess de rejoindre des tournois et d'en créer en votre nom. Il ne peut pas jouer de coups.

arena-col-rank = #
arena-col-player = Joueur
arena-col-rating = Élo
arena-col-score = Points
arena-streak = série
arena-row-paused = en pause
arena-page-label = Page { $page } sur { $total }
arena-page-prev = Précédente
arena-page-next = Suivante
arena-page-mine = Ma page
arena-standing-limit = Seuls les 50 premiers joueurs peuvent être parcourus ici.
arena-games-note = Lichess ne liste que les parties des meilleurs joueurs.
arena-featured = Partie en vedette
arena-duel-line = { $white } ({ $white_rating }) x { $black } ({ $black_rating })
arena-watch = Regarder
arena-final-title = Résultat final
arena-final-you = Vous avez terminé #{ $rank } avec { $score } points (performance { $perf }).
arena-final-incomplete = Certaines lignes du résultat manquent.

arena-bar-tournament = { $name }, #{ $rank }
arena-bar-tournament-nopos = { $name }
arena-reauth-help = Copie le lien qui crée un jeton avec la portée des tournois. Déconnectez-vous, créez le jeton et reconnectez-vous.

# Creating and editing a tournament (phase d)
arena-create-title = Créer un tournoi Arena
arena-edit-title = Modifier le tournoi
arena-create-name = Nom
arena-create-name-hint = Vide : Lichess choisit un nom
arena-create-clock = Temps par joueur
arena-create-increment = Incrément
arena-create-preset = Préréglages
arena-create-minutes = Durée
arena-create-minutes-value = { $minutes } min
arena-clock-none = Sans pendule
arena-clock-secs = { $secs } s
arena-clock-mins = { $mins } min
arena-increment-value = { $secs } s
arena-create-start = Début
arena-create-start-in = Dans quelques minutes
arena-create-start-at = À une date et une heure (UTC)
arena-create-start-field = AAAA-MM-JJ HH:MM
arena-create-preview = Commence à { $start } UTC ; se termine à { $end } UTC. Chaque joueur peut jouer environ { $games } parties.
arena-create-preview-approx = Les heures viennent de l'horloge de cet ordinateur et sont approximatives : le serveur utilise la sienne.
arena-create-playable = Vous pourrez jouer ce tournoi dans MyChess.
arena-create-not-playable = MyChess ne joue pas à ce rythme (moins de 8 minutes de durée estimée). D'autres pourront y jouer ; vous ne ferez que le suivre.
arena-create-rated = Classé
arena-create-variant = Variante
arena-create-variant-standard = Standard
arena-create-variant-chess960 = Chess960
arena-create-berserkable = Berserk autorisé
arena-create-berserk-off = L'incrément vaut plus du double de la pendule : Lichess laisse le berserk désactivé.
arena-create-streakable = Les séries valent 4 points
arena-create-chat = Discussion
arena-create-description = Description
arena-create-password = Mot de passe (rend le tournoi privé)
arena-create-password-note = Communiquez le mot de passe séparément du lien.
arena-create-advanced = Conditions d'entrée
arena-create-min-rating = Élo minimum
arena-create-max-rating = Élo maximum
arena-create-min-rated-games = Parties classées minimum
arena-create-account-age = Ancienneté minimale du compte
arena-create-age-value = { $days } jours
arena-create-games-value = { $games } parties
arena-create-any = Indifférent
arena-create-allow-list = Joueurs autorisés
arena-create-allow-hint = Un nom par ligne ; vide laisse entrer tout le monde.
arena-create-join = Rejoindre le tournoi une fois créé
arena-create-button = Créer le tournoi
arena-create-working = Création...
arena-create-save = Enregistrer
arena-create-saving = Enregistrement...
arena-create-locked = Lichess n'autorise pas cette modification maintenant.
arena-create-needs-connection = Connectez-vous à Lichess pour créer un tournoi.
arena-create-needs-scope = Ce jeton ne peut pas créer de tournois. Utilisez d'abord « Autoriser les tournois... ».
arena-create-rate-limited = Vous avez atteint la limite de tournois créés aujourd'hui ; réessayez dans { $hours } h.
arena-edit-button = Modifier le tournoi

# Problems of the form
arena-issue-name-length = Le nom doit comporter de 2 à 30 caractères.
arena-issue-name-lichess = Le nom ne peut pas contenir « lichess ».
arena-issue-clock-zero = Indiquez un temps ou un incrément.
arena-issue-duration-short = Trop court pour cette pendule : augmentez la durée ou réduisez la pendule.
arena-issue-duration-long = Trop long pour cette pendule : réduisez la durée ou augmentez la pendule.
arena-issue-rated-clock = Cette pendule ne peut pas être classée : choisissez-en une plus lente.
arena-issue-start-past = Le début doit se situer dans le futur.
arena-issue-start-far = Le début est trop éloigné.
arena-issue-rating-range = L'Élo minimum doit être inférieur au maximum.
arena-issue-allow-name = Le joueur autorisé { $line } n'est pas un nom d'utilisateur.
arena-issue-description-long = La description est trop longue (1000 caractères).
arena-issue-password-long = Le mot de passe est trop long (100 caractères).
arena-issue-value = Cette valeur n'est pas autorisée.

# "Tournament created"
arena-created-title = Tournoi créé
arena-created-starts = Commence à { $time } UTC.
arena-created-open = Ouvrir dans le panneau
arena-created-close = Fermer
