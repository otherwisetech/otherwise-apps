# catalogue
core.catalog.json = Impossible de lire le catalogue : {detail}
core.catalog.schema = Le catalogue utilise le format {n}, que cette version ne comprend pas. Mettez à jour Otherwise Hub.
core.catalog.invalid = L’entrée « {id} » du catalogue n’est pas valide ({why}).
# archives
core.archive.io = Impossible de décompresser le téléchargement : {detail}
core.archive.format = Le téléchargement n’est pas une archive valide : {detail}
core.archive.unsafe = Téléchargement refusé : « {path} » serait écrit hors du dossier de l’app.
core.archive.unsupported = Type de fichier inconnu : {name}
# installation
core.install.io = Impossible d’écrire {path} : {detail}
core.install.no_payload = Le téléchargement ne contient pas l’app à l’endroit attendu.
core.install.wrong_bundle = Le téléchargement contient une autre app ({found} au lieu de {expected}) ; rien n’a été installé.
core.install.not_writable = Pas l’autorisation d’installer dans {path}.
core.install.not_ours = {path} n’est pas un emplacement où Otherwise Hub installe cette app ; il n’a pas été touché.
core.install.occupied = {path} appartient à une autre app ({other}). macOS considère comme identiques les noms qui ne diffèrent que par les majuscules : installer ici l’écraserait. Rien n’a été installé et cette app n’a pas été touchée : mettez-la à jour ou déplacez-la d’abord, puis réessayez.
core.install.occupied_unknown = Quelque chose qui n’est pas cette app se trouve déjà à {path} (macOS considère comme identiques les noms qui ne diffèrent que par les majuscules). Rien n’a été installé et il n’a pas été touché : déplacez-le ou renommez-le, puis réessayez.
core.install.trash = Impossible de mettre {path} à la corbeille : {detail}
# réseau
core.net.rate_limited = GitHub limite les requêtes en ce moment ; réessayez dans quelques minutes.
core.net.status = Le serveur a répondu avec l’erreur {code}.
core.net.transport = Erreur réseau : {detail}
core.net.io = Impossible d’enregistrer le téléchargement : {detail}
core.net.too_large = Le téléchargement est plus gros que prévu.
core.net.cancelled = Annulé.
core.net.size = Le téléchargement est incomplet ({got} sur {want} octets).
# vérification
core.verify.missing = GitHub n’a pas publié de somme SHA-256 pour ce fichier : il ne peut pas être vérifié et n’a pas été installé.
core.verify.mismatch = Le téléchargement ne correspond pas à la somme SHA-256 de GitHub (attendu {expected}…, reçu {actual}…). Il a été supprimé et rien n’a été installé.
core.net.not_http = Seules les adresses http(s) sont acceptées.

# tâches en arrière-plan (Otherwise Helper)
core.background.sync = Actualiser les abonnements de calendrier
core.background.upcoming = Événements à venir
core.background.synced.one = {n} abonnement à jour
core.background.synced.other = {n} abonnements à jour
core.background.sync_failed = Impossible d’actualiser {n} abonnement(s)
core.background.starts_at = Commence à {time}
core.background.next = Prochain : {title} · {when}
core.background.no_events = Aucun événement dans les 7 prochains jours
