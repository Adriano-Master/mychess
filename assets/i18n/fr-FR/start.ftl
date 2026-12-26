# Start-up (spec M9-4): the welcome, the tip of the day and the start-up notices.

menu-help-tip = Astuce du jour

start-welcome-title = Bienvenue dans MyChess
start-welcome-intro = MyChess garde vos fichiers dans un seul dossier que vous pouvez voir et utiliser. Choisissez ci-dessous la langue de l'interface ; vous pourrez la changer plus tard dans le menu Affichage.
start-welcome-language = Langue
start-welcome-folder = Votre dossier MyChess : { $path }
start-welcome-subfolders = Engine contient les moteurs d'échecs, Databases vos collections de parties et Books les bibliothèques d'ouvertures. Le programme n'y supprime ni n'y écrase jamais rien.
start-welcome-preparing = Préparation du dossier...
start-welcome-no-folder = Le programme n'a pas trouvé votre dossier personnel, le dossier MyChess n'a donc pas été créé. Tout le reste fonctionne.
start-welcome-problem-file = Un fichier gêne, ce dossier n'a donc pas été créé : { $path }
start-welcome-problem-create = Ce dossier n'a pas pu être créé : { $path }
start-welcome-engine-found = Moteur trouvé dans le dossier Engine : { $name }. Il sera ajouté à votre liste de moteurs.
start-welcome-engine-none = Aucun moteur dans le dossier Engine pour l'instant. Placez-y un programme de moteur, ou ajoutez-en un dans Outils > Moteurs.
start-welcome-portable = Mode portable : les préférences et les données restent à côté du programme.
start-welcome-go = Commencer

start-show-tip = Afficher une astuce au démarrage de MyChess
start-tip-title = Astuce du jour
start-tip-number = Astuce { $number } sur { $total }
start-tip-previous = Précédente
start-tip-next = Suivante
start-tip-close = Fermer

start-notice-portable-not-writable = Le mode portable est désactivé : le dossier à côté du programme n'est pas accessible en écriture ({ $path }).
start-notice-portable-unavailable = Le mode portable est désactivé : le dossier du programme est inconnu.
start-notice-no-home = Le dossier personnel est inconnu : le dossier MyChess n'a pas été créé.
start-notice-folder-problem = Le dossier MyChess n'a pas pu être préparé : { $path }
start-notice-seed-problem = Les fichiers d'exemple n'ont pas pu être copiés ({ $path }). Le programme fonctionne sans eux.

tip-1 = Appuyez sur F1 à tout moment pour ouvrir le manuel au chapitre qui correspond à ce que vous faites.
tip-2 = Faites glisser une partie de la liste des parties sur l'onglet d'une autre base pour l'y copier.
tip-3 = Ctrl+Tab (Cmd+Tab sur macOS) passe à la base ouverte suivante. Jusqu'à huit bases et la Clipbase peuvent être ouvertes en même temps.
tip-4 = La Clipbase est une base de travail toujours ouverte. Utilisez Édition > Copier la partie dans la Clipbase pour rassembler en un seul endroit des parties venant de plusieurs bases.
tip-5 = La barre d'espace active et désactive l'analyse du moteur principal, et F2, F3 et F4 démarrent les moteurs affectés à ces touches.
tip-6 = Outils > Moteurs ajoute des moteurs UCI et XBoard, cherche ceux qui sont installés sur votre ordinateur et importe le fichier engines.dat du Scid.
tip-7 = Ouvrez le panneau Arbre d'ouvertures depuis Affichage > Panneaux pour voir comment les parties de votre base se poursuivent à partir de la position actuelle, et le panneau Bibliothèques d'ouvertures pour les bibliothèques Polyglot.
tip-8 = Jouer > Nouvelle partie de Chess960 commence à partir de l'une des 960 positions de départ, numérotées de 0 à 959. Le numéro 518 est la position habituelle.
tip-9 = Affichage > Thème ouvre une fenêtre où vous choisissez le thème, l'échiquier, les pièces et la couleur d'accentuation, avec un aperçu en direct.
tip-10 = Ctrl+F (Cmd+F sur macOS) retourne l'échiquier.

start-download-offer = { $name } { $version } n'est pas installé. Vous pouvez le télécharger maintenant : { $archive } Mio à télécharger ({ $disk } Mio sur le disque) depuis { $host }. { $name } est un logiciel libre ({ $license }) de { $authors }. Rien n'est téléchargé tant que vous n'appuyez pas sur le bouton, et le fichier est vérifié avec un SHA-256 fixe avant d'être utilisé. MyChess fonctionne sans lui et vous pouvez utiliser un autre moteur.
start-download-button = Télécharger { $name }
start-download-progress = Téléchargement de { $name } : { $done } sur { $total } Mio
start-download-progress-unknown = Téléchargement de { $name } : { $done } Mio
start-download-verifying = Vérification et installation de { $name }...
start-download-cancel = Annuler
start-download-done = { $name } a été installé et est ajouté à vos moteurs.
start-download-failed = Le téléchargement a échoué : { $reason } Vous pouvez réessayer ou ajouter un moteur dans Outils > Moteurs.

engine-download-error-unsupported = Aucun moteur n'est proposé pour ce système.
engine-download-error-network = La connexion a échoué ou a été interrompue.
engine-download-error-status = Le serveur a refusé la demande.
engine-download-error-cancelled = Le téléchargement a été annulé.
engine-download-error-mismatch = Le fichier ne correspondait pas à la somme de contrôle attendue ; il a été supprimé et n'a pas été utilisé.
engine-download-error-corrupt = Le fichier téléchargé est endommagé.
engine-download-error-io = Le fichier n'a pas pu être enregistré dans votre dossier MyChess.

start-notice-engine-installed = Moteur installé : { $path }
start-notice-engine-download-failed = Le moteur n'a pas pu être téléchargé. Le programme fonctionne sans lui.
