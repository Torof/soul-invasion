# Les outils

Les outils du projet sont rangés par usage dans `tools/` :

- `tools/lab/` : le laboratoire, et sa première page, **l'atelier** ;
- `tools/book/` : ce livre ;
- `tools/cerveau/` : la page « Le cerveau d'un PNJ » ;
- `tools/bin/` : les commandes `soul-*` (jouer, essayer, arrêter, le livre,
  le tableau des agents…), reliées dans `~/.local/bin` par
  `tools/bin/install.sh` ;
- `tools/sandboxes/` : la fenêtre des sandboxes, reliée dans
  `~/.local/share/soul-launcher` par le même `install.sh` ;
- `tools/slope-turf/` : l'outil du gazon des pentes (une page du monde).

## L'atelier : un bouton par outil

On n'a jamais à taper de commande. L'atelier est la première page du
laboratoire, **http://127.0.0.1:8765/** : une carte par outil, rangées par
usage (regarder une partie, comprendre le cerveau, jouer et essayer, suivre
le travail, lire), chacune avec une phrase et un bouton. Un bouton ouvre une
page, ou lance l'outil sur l'ordinateur.

Les boutons qui lancent passent par le laboratoire, qui ne lance que cinq
commandes fixées d'avance (jouer, essayer, tout arrêter, les sandboxes, le
livre), et seulement si la demande vient de sa propre page : une page d'un
autre site ne peut rien lancer. Chaque outil lancé tourne seul, détaché ; ce
qu'il écrit va dans `~/.cache/soul-sim/atelier/<outil>.log`.

## Plus tard

- Que le laboratoire démarre tout seul à l'ouverture de la session, pour que
  l'atelier soit toujours là (à décider).
- Une vraie fenêtre pour jouer et essayer, mêlée à celle des sandboxes (ton
  souhait du 2 décembre 2026 : « en faire un outil un peu plus poussé, peut-être
  un GUI »).

Une page par outil suit.
