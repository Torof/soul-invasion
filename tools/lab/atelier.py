"""L'atelier: the lab's first section, one card per tool of the project, grouped by use.

Each card has a name, one plain sentence and a button. A button either opens
a page (of the lab, or one the lab builds: the brain, the agents' board, the
progress, the synthesis pages) or launches a local command. The lead never
types a command: what he would have typed is behind a button.

Launching goes through `POST /atelier/lancer`, which takes **one key** of a
fixed whitelist (`COMMANDS`) and never an argument from the client. The
request must come from the lab's own page: its `Host` is the lab's address
(127.0.0.1 or localhost, the lab's port: no DNS rebinding), its `Origin` is
that address too (no cross-site form), and it carries the token of this run
of the server (`Atelier.token`, random at start, written in the page: a page
of another site cannot read it). The command runs detached in its own
session (`setsid`), its output in `~/.cache/soul-sim/atelier/<key>.log`.
`dry_run` (the lab's `--atelier-dry-run`, and the tests) records what would
run and starts nothing.

Commands are the repository's own `tools/bin/soul-*` (the checkout holding
this file), with `tools/bin` first on the PATH so that they call each other
in the same version.
"""

import hmac
import html
import importlib.machinery
import importlib.util
import json
import os
import re
import secrets
import subprocess
import threading
import time
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
BIN = os.path.join(REPO, "tools", "bin")
CERVEAU = os.path.join(REPO, "tools", "cerveau")
HOME = os.path.expanduser("~")
LOG_DIR = os.path.join(HOME, ".cache", "soul-sim", "atelier")
PROGRESS = os.path.join(HOME, ".soul-progress")

# The whitelist: a key → the command it runs. Nothing else can be launched,
# and nothing from the request reaches the command line.
COMMANDS = {
    "jouer": ["soul-play"],
    "essayer": ["soul-try", "--latest"],
    "arreter": ["soul-stop"],
    "bacs": ["soul-sandboxes"],
    "livre": ["soul-livre", "--no-open"],
}

# The cards, grouped by use: (group, [(name, sentence, kind, target)]), kind
# "page" (target: a URL of the lab) or "lancer" (target: a key of COMMANDS).
GROUPS = [
    ("Regarder une partie", [
        ("Les séries", "Les séries de runs du vivarium, en cours et finies : leur but, leur réponse, leurs chiffres.", "page", "#les-series"),
        ("Lire et comparer", "Un run, une série, ou deux versions face à face.", "page", "/lire"),
        ("Les synthèses", "Le tableau de fin de chaque série, run par run (l'ancienne page de soul-runs).", "page", "/atelier/syntheses"),
    ]),
    ("Comprendre le cerveau", [
        ("Le cerveau d'un PNJ", "Les pièces du cerveau d'une personne, leurs liens, leur état et les doutes (écrit à la main le 28 novembre 2026).", "page", "/atelier/cerveau"),
    ]),
    ("Jouer et essayer", [
        ("Jouer", "Ton jeu, depuis ton dossier : le serveur sur le port 7777 et une fenêtre du jeu.", "lancer", "jouer"),
        ("Essayer la branche en cours", "La sandbox modifiée en dernier, dans sa propre fenêtre, sur son propre port.", "lancer", "essayer"),
        ("Tout arrêter", "Arrête ton jeu et toutes les sandboxes qui tournent.", "lancer", "arreter"),
        ("Les sandboxes", "La fenêtre des sandboxes : les lancer, les décrire, en créer, les supprimer.", "lancer", "bacs"),
    ]),
    ("Suivre le travail", [
        ("Le tableau des agents", "Ce que fait chaque agent de l'IA : son étape, son temps, sa PR.", "page", "/atelier/agents"),
        ("L'avancement", "Où en est la tâche en cours de l'IA, rafraîchi toutes les deux secondes.", "page", "/atelier/avancement"),
    ]),
    ("Lire", [
        ("Le livre", "Tous les documents du projet dans l'ordre de lecture, à jour quand un document change.", "lancer", "livre"),
    ]),
]

LABELS = {"jouer": "Lancer le jeu", "essayer": "Essayer", "arreter": "Tout arrêter", "bacs": "Ouvrir la fenêtre", "livre": "Ouvrir le livre"}
BOOK_URL_RE = re.compile(r"http://127\.0\.0\.1:(\d{2,5})/")
BOOK_WAIT_S = 120.0

ATELIER_CSS = """
.atelier{margin:.2em 0 2.4em}.atelier>p{margin:.1em 0 .8em}
.agroups{display:grid;grid-template-columns:repeat(auto-fit,minmax(16em,1fr));gap:1em}
.agroup h2{font-size:1.05em;margin:.2em 0 .5em;color:var(--ink2)}
.acard{background:var(--surface);border:1px solid var(--edge);border-radius:12px;padding:.8em 1em;margin:0 0 .7em;box-shadow:var(--shadow)}
.acard b{display:block;font-size:1.05em}.acard p{margin:.2em 0 .6em;color:var(--ink2);font-size:.92em}
.acard form{margin:0}
a.btn{display:inline-block;font:inherit;padding:.35em 1em;border:1px solid var(--line);border-radius:8px;background:var(--surface);color:var(--ink);text-decoration:none}
a.btn:hover{background:var(--zebra)}
.notice{background:var(--good-bg);color:var(--good-ink);padding:.6em 1em;border-radius:8px;margin:.4em 0 1em}
pre.board{background:var(--surface);border:1px solid var(--edge);border-radius:10px;padding:1em;overflow-x:auto;font-size:.85em;line-height:1.4;white-space:pre}
"""


class Refused(Exception):
    """A launch request that is not the lab's own page, with its HTTP status."""

    def __init__(self, code, why):
        super().__init__(why)
        self.code = code


class Atelier:
    def __init__(self, dry_run=False, bin_dir=BIN, log_dir=LOG_DIR):
        self.token = secrets.token_urlsafe(32)
        self.dry_run = dry_run
        self.bin_dir = bin_dir
        self.log_dir = log_dir
        self.launched = []  # (key, argv), in order: what was started (or would have been)
        self._lock = threading.Lock()

    # --- the checks -------------------------------------------------------

    def check(self, headers, fields, port):
        """The key to launch, or `Refused`: Host, Origin, token, whitelist, in that order."""
        allowed = {f"127.0.0.1:{port}", f"localhost:{port}"}
        if (headers.get("Host") or "") not in allowed:
            raise Refused(403, "adresse inattendue")
        origin = headers.get("Origin") or ""
        if not origin or urllib.parse.urlsplit(origin).netloc not in allowed or not origin.startswith("http://"):
            raise Refused(403, "requête d'une autre origine")
        token = fields.get("jeton") or ""
        if not hmac.compare_digest(token.encode(), self.token.encode()):
            raise Refused(403, "jeton manquant ou périmé : rechargez la page")
        key = fields.get("outil") or ""
        if key not in COMMANDS:
            raise Refused(400, "outil inconnu")
        return key

    # --- launching --------------------------------------------------------

    def log_path(self, key):
        return os.path.join(self.log_dir, key + ".log")

    def launch(self, key):
        """Starts the whitelisted command `key`, detached; returns its log's path."""
        argv = [os.path.join(self.bin_dir, COMMANDS[key][0])] + COMMANDS[key][1:]
        os.makedirs(self.log_dir, exist_ok=True)
        log = self.log_path(key)
        with self._lock:
            self.launched.append((key, argv))
        if self.dry_run:
            with open(log, "w") as f:
                f.write("essai à blanc (--atelier-dry-run) : " + " ".join(argv) + "\n")
            return log
        env = dict(os.environ)
        env["PATH"] = os.pathsep.join([self.bin_dir, os.path.join(HOME, ".local", "bin"),
                                       os.path.join(HOME, ".cargo", "bin"), env.get("PATH", "/usr/bin:/bin")])
        with open(log, "w") as f:
            subprocess.Popen(argv, stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                             cwd=HOME, env=env, start_new_session=True)
        return log

    def book_url(self, wait_s=BOOK_WAIT_S):
        """The book's address, read from soul-livre's log once it prints it; None after `wait_s`."""
        end = time.time() + wait_s
        while True:
            try:
                with open(self.log_path("livre"), errors="replace") as f:
                    m = BOOK_URL_RE.search(f.read())
            except OSError:
                m = None
            if m and 1024 <= int(m.group(1)) <= 65535:
                return f"http://127.0.0.1:{int(m.group(1))}/"
            if time.time() >= end:
                return None
            time.sleep(0.5)

    def log_tail(self, key, lines=30):
        try:
            with open(self.log_path(key), errors="replace") as f:
                return "".join(f.readlines()[-lines:])
        except OSError:
            return ""


# --- the pages ----------------------------------------------------------------

def name_of(key):
    for _group, cards in GROUPS:
        for name, _s, kind, target in cards:
            if kind == "lancer" and target == key:
                return name
    return key


def section(atelier, notice=""):
    """The « L'atelier » section, at the top of the lab's first page."""
    h = html.escape
    groups = []
    for group, cards in GROUPS:
        items = []
        for name, sentence, kind, target in cards:
            if kind == "page":
                button = f'<a class="btn" href="{h(target)}">Ouvrir</a>'
            else:
                button = (f'<form method="post" action="/atelier/lancer"><input type="hidden" name="outil" value="{h(target)}">'
                          f'<input type="hidden" name="jeton" value="{h(atelier.token)}"><button class="main">{h(LABELS[target])}</button></form>')
            items.append(f'<div class="acard"><b>{h(name)}</b><p>{h(sentence)}</p>{button}</div>')
        groups.append(f'<div class="agroup"><h2>{h(group)}</h2>{"".join(items)}</div>')
    note = f'<p class="notice">{h(notice)}</p>' if notice else ""
    return (f'<section class="atelier" id="atelier"><h1>L’atelier</h1>'
            f'<p class="muted">Les outils du projet, un bouton chacun.</p>{note}'
            f'<div class="agroups">{"".join(groups)}</div></section><a id="les-series"></a>')


def notice_for(key, atelier):
    if key not in COMMANDS:
        return ""
    return f"« {name_of(key)} » est lancé. Son journal : {atelier.log_path(key)}"


def syntheses_body(runs_dir):
    """Every synthesis page of a series under the runs directory, newest first."""
    h = html.escape
    found = []
    try:
        names = os.listdir(runs_dir)
    except OSError:
        names = []
    for name in names:
        path = os.path.join(runs_dir, name, "synthese.html")
        if os.path.isfile(path):
            found.append((os.path.getmtime(path), name))
    found.sort(reverse=True)
    rows = "".join(f'<tr><td><a href="/runs/{urllib.parse.quote(n)}/synthese.html">{h(n)}</a></td>'
                   f'<td>{time.strftime("%d/%m/%Y %H:%M", time.localtime(t))}</td></tr>' for t, n in found)
    table = (f'<table class="clean"><tr><th>série</th><th>écrite le</th></tr>{rows}</table>' if found
             else '<p class="muted">Aucune synthèse pour l’instant : une série en écrit une quand elle finit.</p>')
    return (f'<h1>Les synthèses des séries</h1><p class="caption">Le tableau de fin de chaque série de <code>{h(runs_dir)}</code>, '
            f'run par run. Pour lire une série en mots : <a href="/lire">Lire / Comparer</a>.</p>{table}')


def live_body(title, caption, source, every_ms):
    """A page whose text block is fetched again from `source` every `every_ms`."""
    h = html.escape
    script = (f"const pre=document.getElementById('board');async function tick(){{try{{const r=await fetch({source!r},{{cache:'no-store'}});"
              f"pre.textContent=await r.text();}}catch(e){{pre.textContent='(le laboratoire ne répond plus)';}}}}tick();setInterval(tick,{int(every_ms)});")
    return (f'<h1>{h(title)}</h1><p class="caption">{h(caption)}</p><pre class="board" id="board">Chargement…</pre>'
            f'<script>{script}</script>')


def progress_text(path=PROGRESS):
    """What `soul-progress` prints: the file the AI session keeps, or a sentence."""
    try:
        with open(path, errors="replace") as f:
            return f.read() or "Aucune tâche en cours."
    except OSError:
        return "Aucune tâche en cours."


_agents = {}


def agents_text(bin_dir=BIN, width=110):
    """The board of `soul-agents`, rendered in this process (its caches last between refreshes)."""
    path = os.path.join(bin_dir, "soul-agents")
    try:
        mod = _agents.get(path)
        if mod is None:
            loader = importlib.machinery.SourceFileLoader("soul_agents", path)
            spec = importlib.util.spec_from_loader("soul_agents", loader)
            mod = importlib.util.module_from_spec(spec)
            loader.exec_module(mod)
            _agents[path] = mod
        return mod.render(width)
    except Exception as e:  # noqa: BLE001 — the board says what failed, the lab stays up
        return f"Le tableau des agents n’a pas pu être lu : {type(e).__name__}: {e}"


def cerveau_page(cerveau_dir=CERVEAU):
    """The brain page built from its data, or None when the generator or the data is missing."""
    path = os.path.join(cerveau_dir, "page.py")
    try:
        spec = importlib.util.spec_from_file_location("cerveau_page", path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        with open(os.path.join(cerveau_dir, "inventaire.json")) as f:
            return mod.build(json.load(f))
    except (OSError, ValueError, AttributeError):
        return None
