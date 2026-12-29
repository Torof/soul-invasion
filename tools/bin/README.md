# bin — the project's local commands

The `soul-*` commands of the developer's machine, versioned here so that they
change by pull request like the rest. They are tools run on this machine by
hand, by the lab's atelier (`tools/lab/atelier.py`) or by the AI's sessions;
the game never runs them and depends on nothing here.

```sh
tools/bin/install.sh            # links each tools/bin/soul-* into ~/.local/bin
tools/bin/install.sh --dry-run  # says what it would link
```

`install.sh` is idempotent. Run it from the checkout the lead plays from (it
refuses a linked git worktree without `--force`): the links follow that
checkout, so updating it updates every command. It also links the code of the
sandbox window, `tools/sandboxes/` (a small Godot project), file by file into
`~/.local/share/soul-launcher`, where the window's data (`sandboxes.json`) and
logs stay, out of the repository.

| Command | What it does | Button in the atelier |
|---|---|---|
| `soul-play` | the lead's game from his checkout: server on 7777 under `cargo watch`, a self-restarting client | « Jouer » |
| `soul-try NAME` | a sandbox (`soul-invasion-NAME` beside the game's folder) live, on its own port; `--latest`, `--small`, `--night`, `--list` | « Essayer la branche en cours » (`--latest`) |
| `soul-stop [NAME]` | stops what `soul-play` and `soul-try` started; `--running` lists it | « Tout arrêter » |
| `soul-sandboxes` | the sandbox window (`tools/sandboxes/`) | « Les sandboxes » |
| `soul-livre` | the project book (`tools/book/`), built and served on a free port; `--no-open`, `--build` | « Le livre » |
| `soul-agents` | the agents' board (`~/.local/share/soul-agents/agents.json`); `--watch`, `--all` | « Le tableau des agents » (rendered by the lab) |
| `soul-progress` | prints `~/.soul-progress`, the AI session's current task | « L'avancement » (read by the lab) |
| `soul-runs PLAN` | the series launcher the lab absorbed (D52), and its `synthese.html` | « Les synthèses » (the pages) |
| `soul-cap CMD` | runs a heavy command in a memory cage (`SOUL_MEM`, default 8G) | — |
| `soul-run CMD` | runs a vivarium run when one of the run slots is free (`SOUL_RUN_SLOTS`, default 6), each slot on its own core (`SOUL_RUN_CORES`, default 8 to 13) | — |
| `soul-offscreen` | a Godot client on an invisible screen (headless Weston, else Xvfb) | — |
| `soul-gpu-turn` | waits until no game client is open, and serialises frame-time measures | — |
| `soul-cr FILE.md` | a markdown report as a styled HTML page beside it (`soul-cr-style.html`) | — |

## Paths

The game's folder is the checkout holding the script (`tools/bin/../..`,
symbolic links followed); `SOUL_GAME=DIR` overrides it. The sandboxes are the
folders `soul-invasion-*` beside it. Machine paths that remain: the sandbox
window's `BASE` (`tools/sandboxes/main.gd`, the folder holding the game's
checkout), and the caches under `~/.cache/soul-sim`, `~/.cache/soul-book` and
`~/.local/share/soul-agents`.
