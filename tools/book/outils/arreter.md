# Tout arrêter

**À quoi il sert.** Arrêter proprement ce que « Jouer » et « Essayer » ont
démarré : d'abord les fenêtres du jeu (seulement celles-là, jamais un éditeur
Godot), puis ce qui rebâtit le serveur, puis le serveur lui-même, qui
enregistre le monde et s'arrête. Ce qui ne s'est pas arrêté après quelques
secondes est tué. Utile quand un terminal a été fermé alors que des choses
tournaient encore.

**Comment l'ouvrir.** Dans l'atelier, carte « Tout arrêter » : ton jeu et
toutes les sandboxes. La fenêtre des sandboxes arrête aussi une sandbox seule.

**La commande.** `soul-stop` (tout), `soul-stop NOM` (une sandbox),
`soul-stop game` (ton jeu), `soul-stop --running` (ce qui tourne).

**Plus tard.** Rien de prévu.
