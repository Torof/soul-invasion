# cerveau — « Le cerveau d'un PNJ », the brain of a person as one page

`page.py` builds one self-contained HTML page (in French, no external
resource) that shows the brain of a person of the vivarium: the loop of a
day, the families of pieces (what each does, what it receives and sends),
the state of each piece (built, under way, partial, not yet), the doubts,
the principles held or not, what is missing, what to audit.

```sh
python3 -I tools/cerveau/page.py                  # → ~/.cache/soul-sim/cerveau/cerveau.html
python3 -I tools/cerveau/page.py DATA.json OUT.html
```

The lab serves it too, from its first page « L'atelier »
(`/atelier/cerveau`, built from the data on each visit). The HTML is not
committed: it is rebuilt from the data.

## The data: written by hand, to rebuild from the code

`inventaire.json` was **written by hand from the code on 28 November 2026**
(the review page `content/ai-reserve/review/lot-5/etat-cerveau-2026-11-28/`):
an AI session read `server/sim` and noted each piece of the brain. It is a
snapshot: the brain has changed since (K6 to K12, fire, the dark, D62…),
and the page does not follow. **It must later be rebuilt from the code**
(a reader that walks the brain's modules, or annotations in the code that
the generator collects), so that the page says the brain as it is.

Its keys: `moment` (one sentence), `boucle` (the steps of a day),
`familles` (families of pieces, each with its `pieces` and their `etat`,
`doute`), `liens` (what goes from a family to another), `principes`
(held, not held, in part), `absents`, `chiffres`, `a_auditer`.
