# Les commandes de l'IA, sans bouton

Cinq commandes servent aux sessions et aux agents de l'IA, pas à toi : elles
n'ont pas de carte dans l'atelier. Elles vivent dans `tools/bin/` comme les
autres.

- **`soul-cap`** : lance une commande lourde (tests, séries du vivarium) dans
  sa propre cage de mémoire (8 Go par défaut) : si elle s'emballe, elle est
  tuée seule au lieu d'emporter l'éditeur avec elle.
- **`soul-run`** : lance un run du vivarium quand une des places est libre
  (six à la fois au plus sur cette machine, chacun sur son propre cœur) ; les autres attendent leur
  tour. Chaque run passe par `soul-cap`.
- **`soul-offscreen`** : lance une fenêtre du jeu sur un écran invisible
  (captures, mesures), jamais sur tes écrans.
- **`soul-gpu-turn`** : attend que tu ne joues pas avant une capture ou une
  mesure, et fait passer les mesures de temps d'image une à une.
- **`soul-cr`** : transforme un compte rendu écrit en Markdown en page HTML
  à côté de lui.

**Plus tard.** Rien de prévu.
