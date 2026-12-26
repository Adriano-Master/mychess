# Engine management (spec M4-3): the Engines dialog, the editor, the UCI
# options, the remarks of the status bar and the Tools menu.

menu-tools = Outils
menu-tools-engines = Moteurs...
menu-tools-start-engine = Démarrer le moteur { $number }
menu-tools-toggle-analysis = Activer ou désactiver l'analyse

action-start-engine = Démarrer le moteur
action-manage-engines = Moteurs
action-toggle-engine-analysis = Activer ou désactiver l'analyse du moteur

# ---- the Engines dialog ----
engines-title = Moteurs
engines-col-name = Nom
engines-col-key = Touche
engines-col-type = Type
engines-col-elo = Elo
engines-col-last-used = Dernière utilisation
engines-empty = Aucun moteur pour l'instant. Ajoutez-en un, ou cherchez les moteurs installés sur cet ordinateur.
engines-btn-new = Nouveau
engines-btn-edit = Modifier
engines-btn-copy = Copier
engines-btn-delete = Supprimer
engines-btn-up = Monter
engines-btn-down = Descendre
engines-btn-options = Options UCI...
engines-btn-start = Démarrer
engines-btn-stop = Arrêter
engines-btn-restart = Redémarrer
engines-btn-close = Fermer
engines-btn-find = Chercher les moteurs installés
engines-btn-import = Importer engines.dat de Scid...
engines-btn-dismiss = Ignorer
engines-btn-add = Ajouter
engines-btn-analysis-options = Options d'analyse
engines-status-starting = démarrage...
engines-status-running = en marche
engines-status-stopping = arrêt...
engines-status-failed = échec
engines-finding = Recherche des moteurs...
engines-found-title = Moteurs trouvés (cliquez pour ajouter)
engines-found-note = Ajouter un moteur exécute son programme une fois pour l'identifier.
engines-found-none = Aucun moteur connu n'a été trouvé.
engines-probing = Vérification de { $count ->
    [one] un moteur
   *[other] { $count } moteurs
}...
engines-many-running = { $count } moteurs sont en marche ; cela consomme beaucoup de processeur.
engines-delete-title = Confirmer la suppression
engines-delete-message = Supprimer le moteur { $name } ({ $command }) ?
engines-issues-title = Remarques sur la liste des moteurs
engines-issue-field-reset = Entrée { $entry } : le champ { $field } a été réinitialisé.
engines-issue-entry-dropped = L'entrée { $entry } a été écartée.
engines-issue-not-a-table = L'élément { $entry } du fichier n'est pas un moteur et a été ignoré.
engines-issue-duplicate-hotkey = L'entrée { $entry } a perdu sa touche : un autre moteur l'avait.
engines-issue-too-many = Seuls les { $limit } premiers moteurs ont été lus.
engines-import-summary = { $added } importés ; { $duplicates } déjà dans la liste et { $invalid } inutilisables ont été ignorés.
engines-import-incomplete = Le fichier est tronqué ou contient une partie qui n'a pas pu être lue.
engines-import-relative = { $engine } : la commande ou le dossier est relatif au dossier de Scid ; vérifiez-le.
engines-import-args = { $engine } : les arguments n'ont pas pu être découpés exactement ; vérifiez-les.

# ---- analysis preferences ----
analysis-pref-title = Options d'analyse
analysis-pref-log-size = Taille du journal (lignes, 0 = désactivé)
analysis-pref-max-ply = Demi-coups maximum (0 = illimité)
analysis-pref-add-name = Ajouter le nom du moteur aux commentaires
analysis-pref-low-priority = Priorité processeur basse
analysis-pref-wrap-pv = Replier les longues lignes
analysis-pref-show-info = Afficher les informations supplémentaires

# ---- the editor ----
engines-edit-title-new = Nouveau moteur
engines-edit-title = Modifier le moteur
engines-field-name = Nom
engines-field-command = Commande
engines-field-args = Paramètres
engines-field-dir = Dossier
engines-field-url = Page web
engines-field-elo = Elo
engines-field-protocol = Protocole
engines-field-key = Touche
engines-required = Les champs en gras sont obligatoires ; les autres sont facultatifs.
engines-browse = Parcourir...
engines-protocol-uci = UCI
engines-protocol-xboard = XBoard
engines-key-none = Aucune
engines-btn-test = Tester le moteur
engines-btn-test-tip = Exécute le programme pour lire son nom et ses options.
engines-btn-detect-tip = Exécute le programme pour savoir quel protocole il parle.
engines-btn-detect = Détecter le protocole
engines-btn-use-detected = L'utiliser
engines-btn-save = Enregistrer
engines-test-running = Test en cours...
engines-test-ok = OK : { $name } ({ $protocol }, { $options } options)
engines-test-failed = Échec du test : { $reason }
engines-detect-running = Détection en cours...
engines-detect-found = Le moteur parle { $protocol }.
engines-detect-failed = Échec de la détection : { $reason }
engines-warning-command-not-found = La commande est introuvable sur cet ordinateur.
engines-warning-not-executable = Le fichier ne peut pas être exécuté.
engines-warning-working-dir-missing = Le dossier n'existe pas.
engines-pick-command-title = Choisir le programme du moteur
engines-pick-dat-title = Choisir le fichier engines.dat de Scid
engines-filter-exe = Programmes
engines-filter-dat = Listes de moteurs (engines.dat)

engines-error-empty-name = Le nom ne doit pas être vide.
engines-error-empty-command = La commande ne doit pas être vide.
engines-error-elo-range = L'Elo doit être compris entre 0 et 4000.
engines-error-elo-number = L'Elo doit être un nombre.
engines-error-path-not-utf8 = Le chemin contient des caractères qui ne peuvent pas être enregistrés.
engines-error-too-long = Un champ est trop long.
engines-error-args-quote = Les paramètres contiennent un guillemet qui n'est pas fermé.

# ---- the UCI options ----
engines-options-title = Options UCI : { $name }
engines-options-probing = Démarrage du moteur pour lire ses options...
engines-options-failed = Le moteur n'a pas pu être démarré : { $reason }
engines-options-not-uci = Seuls les moteurs UCI ont des options.
engines-options-none = Le moteur n'a aucune option.
engines-options-default = par défaut : { $default }
engines-options-reset = Rétablir les valeurs par défaut
engines-options-save = Enregistrer
engines-options-button-hint = Les boutons n'agissent que pendant que le moteur est en marche.
engines-option-multipv = Nombre de lignes (MultiPV)
engines-option-hash = Mémoire Hash (Mo)
engines-option-ownbook = Utiliser la bibliothèque propre du moteur
engines-option-bookfile = Fichier de bibliothèque
engines-option-limitstrength = Limiter la force
engines-option-error-range = La valeur doit être comprise entre { $min } et { $max }.
engines-option-error-not-in-list = La valeur n'est pas l'un des choix proposés.
engines-option-error-wrong-type = La valeur n'est pas du bon type.
engines-option-error-control = Le texte ne doit pas contenir de saut de ligne.
engines-option-error-other = La valeur n'est pas acceptée.

# ---- failures and remarks (the keys come from the application) ----
engines-failure-exit-code = code de sortie { $code }
engines-failure-stderr = Le moteur a dit : { $text }
engines-failure-cannot-start = Le programme n'a pas pu être démarré{ $detail }.
engines-failure-exited-early = Le moteur s'est terminé avant d'être prêt{ $detail }.
engines-failure-crashed = Le moteur s'est terminé de lui-même{ $detail }.
engines-failure-timeout = Le moteur n'a pas répondu à temps{ $detail }.
engines-failure-stop-timeout = Le moteur a ignoré la demande d'arrêt et a été terminé{ $detail }.
engines-failure-not-an-engine = Le fichier n'est pas un moteur, ou il ne parle ni UCI ni XBoard{ $detail }.
engines-failure-io = La communication avec le moteur a échoué{ $detail }.
engines-failure-closed = Le moteur était déjà fermé{ $detail }.
engines-failure-other = Le moteur a échoué{ $detail }.
engines-notice-with-name = { $name } : { $text }
engines-notice-file-unreadable = La liste des moteurs n'a pas pu être lue ; une copie du fichier a été conservée.
engines-notice-newer-version = La liste des moteurs a été écrite par une version plus récente de MyChess.
engines-notice-file-fixed = La liste des moteurs avait { $count ->
    [one] un problème
   *[other] { $count } problèmes
} qui { $count ->
    [one] a été corrigé
   *[other] ont été corrigés
}.
engines-notice-save-failed = La liste des moteurs n'a pas pu être enregistrée.
engines-notice-no-engine-on-key = Aucun moteur n'a la touche { $key }.
engines-notice-no-engine-running = Aucun moteur n'est en marche.
engines-notice-list-full = La liste des moteurs est pleine.
engines-notice-not-found = Le moteur n'est pas dans la liste.
engines-notice-entry-invalid = Le moteur ne peut pas être enregistré tel quel.
engines-notice-restart-to-apply = Redémarrez le moteur pour appliquer le changement.
engines-notice-many-running = { $count } moteurs sont en marche.
engines-notice-command-refused = Le moteur a refusé la commande.
engines-notice-imported = { $added ->
    [one] Un moteur importé
   *[other] { $added } moteurs importés
} ; { $duplicates ->
    [one] un doublon
   *[other] { $duplicates } doublons
} et { $invalid ->
    [one] un moteur inutilisable
   *[other] { $invalid } inutilisables
} ignorés.
engines-notice-nothing-to-import = Le fichier n'a aucun moteur à importer.
