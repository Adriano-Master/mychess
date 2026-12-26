# Export of documents and board images (spec M7-4, slice b).
# The application layer names these keys; the labels of the dialog belong to
# slice c.

export-options = Options d'exportation
export-format-label = Format
export-format-pgn = PGN
export-format-html = HTML
export-format-viewer = HTML avec visionneuse
export-format-latex = LaTeX
export-format-epd = Positions (EPD)
export-format-list = Liste des parties (texte)
export-format-csv = Liste des parties (CSV)

export-html-comments = Commentaires
export-html-variations = Variantes
export-html-symbols = Symboles pour les annotations (! ?) au lieu des numéros (NAG)
export-html-diagram-size = Taille des diagrammes (pixels, 0 pour aucun)
export-viewer-per-file = Parties par fichier
export-viewer-include-pgn = Écrire aussi le fichier PGN
export-viewer-open-after = Ouvrir dans le navigateur à la fin
export-latex-comments = Commentaires
export-latex-variations = Variantes
export-latex-flip = Échiquier vu des Noirs
export-latex-null-moves = Écrire les coups nuls en commentaires
export-epd-dedupe = N'écrire chaque position qu'une seule fois
export-epd-final-position = Utiliser la position finale de chaque partie
export-epd-counters = Inclure les compteurs de coups (hmvc, fmvn)
export-epd-id = Inclure un identifiant avec les joueurs et l'événement
export-epd-game-number = Inclure le numéro de la partie (c0)
export-list-format = Format
export-list-legend = w Blancs, b Noirs, W Elo des Blancs, B Elo des Noirs, m Coups, r Résultat, g Numéro, d Date, c Pays, e Événement, s Lieu, f Numéro dans le filtre, C Commentaires, y Année, n Ronde, F Matériel final, S Part d'une position, D Supprimée, o ECO, O Ouverture, V Variantes
export-list-default = Par défaut
export-list-preview = Aperçu
export-csv-header = Ligne d'en-tête
export-csv-separator = Séparateur
export-csv-separator-comma = Virgule
export-csv-separator-semicolon = Point-virgule
export-csv-bom = Marque d'ordre des octets (pour les tableurs)
export-template-title = Modèle de document
export-template-start = Texte au début du fichier
export-template-end = Texte à la fin du fichier
export-template-reset = Rétablir les valeurs par défaut
export-template-close = Fermer
export-template-title-html = Texte du document HTML
export-template-title-latex = Texte du document LaTeX
export-template-too-long = Le texte peut faire au plus { $kib } Kio ; la dernière modification a été refusée.

export-confirm-replace = { $count ->
    [one] Le fichier { $files } existe déjà. Le remplacer ?
   *[other] Ces fichiers existent déjà : { $files }. Les remplacer ?
}
export-confirm-and-more = et { $count } de plus
export-confirm-append = Les parties seront ajoutées à { $files }. Les lignes de fin du fichier sont remplacées par les nouvelles parties et le texte de fin. Continuer ?

export-image-title = Exporter la position en image
export-image-format = Format
export-image-size = Taille (pixels)
export-image-coordinates = Coordonnées
export-image-flip = Retourné
export-image-last-move = Mettre en évidence le dernier coup
export-image-marks = Flèches et marques
export-image-transparent = Fond transparent
export-image-margin = Marge (pixels)
export-image-preview = Aperçu
export-image-save = Enregistrer...

export-notice-viewer = { $volumes ->
    [one] { $count } parties exportées vers { $name }
   *[other] { $count } parties exportées vers { $volumes } fichiers, à commencer par { $name }
}
export-notice-epd = { $repeated ->
    [0] { $count } positions exportées vers { $name }
   *[other] { $count } positions exportées vers { $name } ({ $repeated } répétitions écartées)
}
export-notice-image-saved = Image enregistrée dans { $name }
export-notice-open-failed = Le système n'a pas pu ouvrir le fichier exporté

export-err-no-marker = Le fichier n'a pas de ligne de fin avant laquelle ajouter les parties (</body> ou \end{"{"}document{"}"}) : il n'a pas été modifié
export-err-not-utf8 = Le fichier n'est pas du texte UTF-8 : des parties ne peuvent pas y être ajoutées et il n'a pas été modifié
export-err-empty-format = Le format de la liste des parties ne contient aucun champ connu
export-err-options = Une option est hors de sa plage
export-err-assets = Les dessins des pièces ne sont pas disponibles
export-err-image-size = La taille ou la marge de l'image est hors de la plage autorisée
export-err-image-piece = Un dessin de pièce est manquant ou n'est pas un SVG utilisable
export-err-image-font = La police des coordonnées est manquante ou n'est pas valide
export-err-image-render = L'image n'a pas pu être dessinée
export-err-image-protected = Ce fichier est l'une des bases ouvertes et ne peut pas être écrasé
export-err-internal = L'exportation a échoué de façon inattendue

export-csv-col-number = Numéro
export-csv-col-filter-number = Numéro dans le filtre
export-csv-col-white = Blancs
export-csv-col-black = Noirs
export-csv-col-white-elo = Elo des Blancs
export-csv-col-black-elo = Elo des Noirs
export-csv-col-result = Résultat
export-csv-col-date = Date
export-csv-col-year = Année
export-csv-col-event = Événement
export-csv-col-site = Lieu
export-csv-col-round = Ronde
export-csv-col-eco = ECO
export-csv-col-moves = Coups
export-csv-col-flags = Drapeaux

# The dialogs (slice c, M7-4c).
menu-file-export-image = Exporter la position en image...
menu-file-export-template-html = Texte du document HTML...
menu-file-export-template-latex = Texte du document LaTeX...
file-dialog-export-doc = Exporter les parties
file-dialog-export-append = Ajouter les parties à un fichier
file-dialog-export-image = Enregistrer l'image de l'échiquier
export-image-format-png = Image PNG
export-image-format-svg = Image SVG
export-ui-format-title = Format du fichier
export-ui-diagram-none = aucun
export-ui-per-file-hint = Parties dans chaque fichier de la visionneuse
export-ui-list-hint = Lettres qui représentent les champs de chaque ligne
export-ui-confirm-title = Le fichier existe déjà
export-ui-replace = Remplacer
export-ui-add = Ajouter les parties
export-ui-needs-assets = Les dessins des pièces ne sont pas encore prêts ; les diagrammes et la visionneuse peuvent échouer
export-ui-sep-hint = Séparateur de champs
export-report-repeated = Positions répétées écartées : { $count }
export-report-not-selected = Parties sans position à fournir : { $count }
export-report-volumes = Fichiers écrits : { $count }
export-image-close = Fermer
export-image-picking = En attente du nom de fichier...
export-image-saving = Écriture de l'image...
export-image-no-preview = L'aperçu n'a pas pu être créé
export-image-margin-none = aucune
export-image-confirm = Remplacer le fichier { $name } ?
