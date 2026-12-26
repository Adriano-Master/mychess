# Player strips above and below the board (spec M2-5, D230 to D239).

# The name of a player the game does not name; the tooltip explains it.
player-name-unknown = ?
player-unknown = Joueur inconnu
# $title is the title (GM, IM...), $rating the rating with its kind, both
# optional ($has_title and $has_rating are "yes" or "no").
player-tooltip = { $has_title ->
    [yes] { $title }{" "}
    *[no] {""}
}{ $name }{ $has_rating ->
    [yes] , { $rating }
    *[no] {""}
}
# The points ahead next to the captured pieces.
player-advantage-short = +{ $points }
player-advantage = { $points ->
    [one] 1 point d'avance
    *[other] { $points } points d'avance
}
player-clock = Pendule : { $time }
# Shown when the game has clocks but this side has none yet.
player-clock-none = --:--

# Short names of the rating kinds that are not the plain Elo.
player-rating-kind-rapid = Rapide
player-rating-kind-uscf = USCF
player-rating-kind-dwz = DWZ
player-rating-kind-ecf = ECF
player-rating-kind-iccf = ICCF

# View menu.
menu-view-player-strips = Bandeaux des joueurs
menu-view-player-strips-show = Afficher les bandeaux
menu-view-player-strips-compact = Bandeaux compacts
menu-view-player-avatars = Avatars
menu-view-player-photos = Photos des joueurs
menu-view-player-ratings = Classements Elo
menu-view-player-clocks = Pendules
