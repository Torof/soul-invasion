# Essayer la branche en cours

**À quoi il sert.** Essayer en vrai une branche sur laquelle l'IA travaille.
Chaque sandbox (un dossier `soul-invasion-NOM` à côté du tien) a son propre
serveur de test, rebâti et relancé quand le code ou le contenu change, sur son
propre port, et sa propre fenêtre du jeu, qui se relance d'elle-même. Ton jeu
(ton dossier, le port 7777) n'est pas touché ; deux sandboxes peuvent tourner
côte à côte pour comparer.

**Comment l'ouvrir.** Dans l'atelier, carte « Essayer la branche en cours » :
le bouton lance la sandbox modifiée en dernier. Pour en choisir une autre, la
fenêtre des sandboxes (carte « Les sandboxes ») a un bouton « Lancer » par
sandbox, et ses options : petite carte (768 cases, démarre en quelques
secondes), vraies nuits.

**La commande.** `soul-try NOM`, ou `soul-try --latest` (le bouton) ; options
`--small`, `--night`, `--wayland`, `--list`.

**Plus tard.** La même fenêtre que pour jouer (voir « Jouer »).
