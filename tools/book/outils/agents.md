# Le tableau des agents

**À quoi il sert.** Voir ce que fait chaque agent de l'IA : son état (actif,
attend, terminé), son étape (« étape 3/7 : … »), le temps écoulé, estimé et
restant, ses commits, sa pull request, sa dernière action, ce qu'il a dit en
dernier, et la charge de la machine. Le pourcentage et le temps restant sont
des estimations, jamais des mesures. Les agents finis depuis plus de 12 h
réelles sont cachés.

**Comment l'ouvrir.** Dans l'atelier, carte « Le tableau des agents » : la
page se rafraîchit toute seule toutes les trois secondes.

**D'où il lit.** Le registre `~/.local/share/soul-agents/agents.json` (écrit
au lancement de chaque agent), les étapes que chaque agent écrit, son journal,
son dossier de travail et GitHub.

**La commande.** `soul-agents`, `soul-agents --watch`, `soul-agents --all`.
C'est le seul tableau : l'ancien `soul-tableau` est retiré.

**Plus tard.** Rien de prévu.
