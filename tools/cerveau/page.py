#!/usr/bin/env python3
"""« Le cerveau d'un PNJ »: the page that shows the brain of a person of the
vivarium as families of pieces, their links, their state, the doubts.

    python3 -I tools/cerveau/page.py [DATA.json] [OUT.html]

DATA defaults to `inventaire.json` beside this file, OUT to
`~/.cache/soul-sim/cerveau/cerveau.html`. The lab serves the same page from
its « atelier » (`/atelier/cerveau`), built from the data on each visit.
The data was written by hand from the code on 28 November 2026 (README.md).
"""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
DATA = HERE / "inventaire.json"
OUT = pathlib.Path.home() / ".cache" / "soul-sim" / "cerveau" / "cerveau.html"

HTML = r'''<!doctype html>
<html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Le cerveau d'un PNJ, état au 28 novembre 2026</title>
<style>
:root{--fond:#16181c;--carte:#1f2228;--carte2:#262a32;--bord:#353a44;--texte:#e8e5de;--pale:#a3a7af;--accent:#e04fc0;
 --ok:#5fbf7a;--cours:#f0b445;--part:#6fb1e8;--non:#8a8f99;--rouge:#e8695f;}
*{box-sizing:border-box}
html,body{margin:0;background:var(--fond);color:var(--texte);font:15px/1.5 system-ui,"DejaVu Sans",sans-serif}
main{max-width:1180px;margin:0 auto;padding:24px 22px 80px}
h1{font-size:26px;margin:0 0 4px} .sous{color:var(--pale);margin-bottom:18px}
h2{font-size:19px;margin:44px 0 4px} .h2s{color:var(--pale);margin:0 0 14px;font-size:14px}
nav{position:sticky;top:0;z-index:5;background:#16181cf2;border-bottom:1px solid var(--bord);padding:8px 22px;display:flex;gap:6px;flex-wrap:wrap;justify-content:center}
nav a{color:var(--texte);text-decoration:none;padding:5px 12px;border:1px solid var(--bord);border-radius:16px;font-size:13.5px;background:var(--carte)}
nav a:hover{border-color:var(--accent)}
.tuiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px;margin:14px 0}
.tuile{background:var(--carte);border:1px solid var(--bord);border-radius:10px;padding:12px 14px}
.tuile b{display:block;font-size:26px;line-height:1.1} .tuile span{color:var(--pale);font-size:13px}
.moment{background:var(--carte);border-left:4px solid var(--accent);border-radius:0 10px 10px 0;padding:12px 16px;font-size:15.5px}
.pas{display:grid;grid-template-columns:repeat(auto-fit,minmax(215px,1fr));gap:10px;counter-reset:pas}
.pas div{background:var(--carte);border:1px solid var(--bord);border-radius:10px;padding:12px 14px 12px 50px;position:relative;font-size:14px;color:var(--pale)}
.pas div::before{counter-increment:pas;content:counter(pas);position:absolute;left:12px;top:12px;width:27px;height:27px;border-radius:50%;background:var(--accent);color:#fff;font-weight:700;display:grid;place-items:center}
.pas b{display:block;color:var(--texte);font-size:15px;margin-bottom:2px}
.schema{display:grid;grid-template-columns:repeat(auto-fit,minmax(255px,1fr));gap:10px}
.fam{background:var(--carte);border:2px solid var(--bord);border-radius:12px;padding:12px 14px;cursor:pointer;text-align:left;color:inherit;font:inherit;display:flex;flex-direction:column;gap:6px;min-height:150px}
.fam:hover{border-color:#5a6070} .fam.choisie{border-color:var(--accent);background:#2a2430}
.fam.recoit{border-color:var(--ok)} .fam.envoie{border-color:var(--part)} .fam.loin{opacity:.6}
.fam h3{margin:0;font-size:16px} .fam p{margin:0;color:var(--pale);font-size:13.5px;flex:1}
.points{display:flex;gap:3px;flex-wrap:wrap} .points i{width:11px;height:11px;border-radius:50%;display:inline-block}
.fleche{font-size:12.5px;border-radius:6px;padding:3px 7px;display:none} .recoit .fleche.r{display:block;background:#1d3526;color:#9fe0b3} .envoie .fleche.e{display:block;background:#1c2e40;color:#a9d2f3}
.construit{background:var(--ok)} .en-cours{background:var(--cours)} .partiel{background:var(--part)} .pas-encore{background:var(--non)}
.legende{display:flex;gap:16px;flex-wrap:wrap;color:var(--pale);font-size:13px;margin:10px 0}
.legende span{display:inline-flex;align-items:center;gap:6px} .legende i{width:11px;height:11px;border-radius:50%}
#detail{margin-top:16px;background:var(--carte2);border:1px solid var(--bord);border-radius:12px;padding:16px 18px}
#detail h3{margin:0 0 2px;font-size:19px} #detail .role{color:var(--pale);margin-bottom:12px}
.liens{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:6px 18px;margin:0 0 14px;font-size:13.5px}
.liens div{padding:5px 9px;border-radius:6px;background:#0003} .liens b{color:#fff}
.pieces{display:grid;grid-template-columns:repeat(auto-fit,minmax(330px,1fr));gap:10px}
.piece{background:var(--carte);border:1px solid var(--bord);border-left:5px solid var(--non);border-radius:8px;padding:11px 13px}
.piece.construit{border-left-color:var(--ok);background:var(--carte)} .piece.en-cours{border-left-color:var(--cours);background:var(--carte)}
.piece.partiel{border-left-color:var(--part);background:var(--carte)} .piece.pas-encore{border-left-color:var(--non);background:#1b1d22}
.piece h4{margin:0 0 3px;font-size:15px;display:flex;gap:8px;align-items:baseline;justify-content:space-between}
.piece h4 small{font-weight:400;font-size:11.5px;padding:1px 7px;border-radius:9px;color:#111;white-space:nowrap}
.piece p{margin:0;font-size:14px}
.es{display:flex;gap:6px;flex-wrap:wrap;margin-top:7px;font-size:12px}
.es span{padding:1px 7px;border-radius:9px;background:#0004;color:var(--pale)} .es span.s{background:#2a2430;color:#f0b8e2}
.regl{margin-top:7px;font-size:12.5px;color:var(--pale)} .regl b{color:var(--texte)}
.doute{margin-top:7px;font-size:13px;background:#3a2a1c;border-radius:6px;padding:5px 8px;color:#f3cf9a}
details.code{margin-top:6px;font-size:11.5px;color:var(--pale)} details.code summary{cursor:pointer} code{font-size:11.5px;color:#b9bec8}
.filtres{display:flex;gap:6px;flex-wrap:wrap;margin:0 0 12px} .filtres button{font:inherit;font-size:13px;background:var(--carte);color:var(--texte);border:1px solid var(--bord);border-radius:16px;padding:4px 12px;cursor:pointer}
.filtres button.actif{border-color:var(--accent);background:#4a2f47}
.princ{display:grid;gap:8px} .princ div{background:var(--carte);border:1px solid var(--bord);border-radius:10px;padding:10px 14px;display:grid;grid-template-columns:230px 96px 1fr;gap:12px;align-items:start;font-size:14px}
.princ b{font-size:15px} .bad{font-size:12.5px;font-weight:700;padding:2px 9px;border-radius:10px;color:#111;text-align:center}
.oui{background:var(--ok)} .en-partie{background:var(--cours)} .non{background:var(--rouge)}
.abs{display:grid;grid-template-columns:repeat(auto-fit,minmax(330px,1fr));gap:10px} .abs div{background:#1b1d22;border:1px dashed #4a4f5a;border-radius:10px;padding:10px 14px;font-size:14px;color:var(--pale)} .abs b{display:block;color:var(--texte)}
ol.audit{padding-left:22px} ol.audit li{margin:0 0 9px;background:var(--carte);border:1px solid var(--bord);border-radius:8px;padding:9px 13px}
@media(max-width:760px){.princ div{grid-template-columns:1fr}}
</style></head><body>
<nav><a href="#pensee">Une pensée</a><a href="#schema">Les familles</a><a href="#doutes">Les points fragiles</a><a href="#principes">Tes principes</a><a href="#absents">Ce qui n'existe pas</a><a href="#audit">À auditer</a></nav>
<main>
<h1>Le cerveau d'un PNJ</h1>
<div class="sous">État au 28 novembre 2026, lu dans le code de la branche des actes (PR #393). Toutes les valeurs sont provisoires.</div>
<div class="tuiles" id="tuiles"></div>
<div class="legende" id="legende"></div>

<h2 id="pensee">Une pensée, pas à pas</h2>
<p class="h2s">Ce que le cerveau fait, dans l'ordre, chaque fois que le monde avance.</p>
<div class="moment" id="moment"></div>
<div class="pas" id="pas" style="margin-top:12px"></div>

<h2 id="schema">Les familles</h2>
<p class="h2s">Clique sur une famille : ses pièces s'ouvrent en dessous. En <span style="color:#9fe0b3">vert</span>, les familles qui reçoivent quelque chose d'elle ; en <span style="color:#a9d2f3">bleu</span>, celles qui lui envoient quelque chose.</p>
<div class="schema" id="schema-grille"></div>
<div id="detail"></div>

<h2 id="doutes">Les points fragiles</h2>
<p class="h2s">Les pièces où l'inventaire a noté un doute : quelque chose de fragile, de contradictoire ou de coûteux.</p>
<div class="pieces" id="liste-doutes"></div>

<h2 id="principes">Tes principes, et s'ils sont tenus</h2>
<p class="h2s">Ce que tu as posé comme règles du projet, avec ce que le code en fait aujourd'hui.</p>
<div class="princ" id="princ"></div>

<h2 id="absents">Ce qui n'existe pas</h2>
<p class="h2s">Ce qu'on pourrait croire présent et qui ne l'est pas.</p>
<div class="abs" id="abs"></div>

<h2 id="audit">Les questions pour un audit</h2>
<p class="h2s">Ce qu'un audit complet du cerveau devrait demander, le plus important d'abord.</p>
<ol class="audit" id="audit-liste"></ol>
</main>
<script>
"use strict";
const D = /*DATA*/null;
const cls = e => e.replace(/ /g, "-");
const esc = s => String(s).replace(/[&<>]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[c]));
const NOMS = { "construit": "construit", "en cours": "en cours", "partiel": "partiel", "pas encore": "pas encore" };
const familleDe = {};
D.familles.forEach(f => { familleDe[f.nom] = f.nom; f.pieces.forEach(p => { familleDe[p.nom] = f.nom; }); });
const toutes = D.familles.flatMap(f => f.pieces.map(p => ({ ...p, famille: f.nom })));
const compte = e => toutes.filter(p => p.etat === e).length;

document.getElementById("tuiles").innerHTML = [
  [D.familles.length, "familles"], [toutes.length, "pièces en tout"], [compte("construit"), "construites"],
  [compte("en cours"), "en cours de construction"], [compte("partiel"), "partielles"], [compte("pas encore"), "décidées, pas encore construites"],
  [toutes.filter(p => p.doute).length, "avec un doute noté"], [(String(D.chiffres.reglages).match(/dont (\d+)/) || [])[1] || "", "réglages lus par le cerveau"],
].filter(t => t[0] !== "").map(([n, t]) => `<div class="tuile"><b>${n}</b><span>${t}</span></div>`).join("");
document.getElementById("legende").innerHTML = Object.keys(NOMS).map(e => `<span><i class="${cls(e)}"></i>${e}</span>`).join("");
document.getElementById("moment").textContent = D.moment;
document.getElementById("pas").innerHTML = D.boucle.map(b => `<div><b>${esc(b.etape)}</b>${esc(b.dit)}</div>`).join("");

function piece(p, avecFamille) {
  const r = (p.reglages || []).map(x => `${esc(x.nom)} : <b>${esc(x.valeur)}</b>`).join(" · ");
  return `<div class="piece ${cls(p.etat)}" data-etat="${p.etat}">
    <h4><span>${esc(p.nom)}</span><small class="${cls(p.etat)}">${p.etat}</small></h4>
    ${avecFamille ? `<div style="font-size:12px;color:var(--pale);margin-bottom:3px">${esc(p.famille)}</div>` : ""}
    <p>${esc(p.dit)}</p>
    <div class="es">${(p.entre || []).map(x => `<span>lit : ${esc(x)}</span>`).join("")}${(p.sort || []).map(x => `<span class="s">donne : ${esc(x)}</span>`).join("")}</div>
    ${r ? `<div class="regl">${r}</div>` : ""}
    ${p.doute ? `<div class="doute">⚠ ${esc(p.doute)}</div>` : ""}
    <details class="code"><summary>détails</summary>${p.depuis ? esc(p.depuis) + " · " : ""}<code>${esc(p.code || "")}</code>${(p.reglages || []).map(x => ` · <code>${esc(x.code || "")}</code>`).join("")}</details>
  </div>`;
}

let choisie = null, filtre = null;
const grille = document.getElementById("schema-grille");
function liensDe(nom) {
  const sort = [], entre = [];
  for (const l of D.liens) {
    const a = familleDe[l.de], b = familleDe[l.vers];
    if (a === nom && b !== nom) sort.push({ ...l, autre: b });
    else if (b === nom && a !== nom) entre.push({ ...l, autre: a });
    else if (a === nom && b === nom) sort.push({ ...l, autre: null });
  }
  return { sort, entre };
}
function dessiner() {
  const L = choisie ? liensDe(choisie) : { sort: [], entre: [] };
  grille.innerHTML = D.familles.map(f => {
    const r = L.sort.filter(l => l.autre === f.nom), e = L.entre.filter(l => l.autre === f.nom);
    const c = f.nom === choisie ? "choisie" : r.length ? "recoit" : e.length ? "envoie" : choisie ? "loin" : "";
    return `<button class="fam ${c}" data-nom="${esc(f.nom)}"><h3>${esc(f.nom)}</h3><p>${esc(f.role)}</p>
      <div class="fleche r">reçoit : ${r.map(l => esc(l.dit)).join(" ; ")}</div>
      <div class="fleche e">envoie : ${e.map(l => esc(l.dit)).join(" ; ")}</div>
      <div class="points">${f.pieces.map(p => `<i class="${cls(p.etat)}" title="${esc(p.nom)} (${p.etat})"></i>`).join("")}</div></button>`;
  }).join("");
  grille.querySelectorAll(".fam").forEach(b => b.addEventListener("click", () => {
    choisie = choisie === b.dataset.nom ? null : b.dataset.nom; filtre = null; dessiner();
    if (choisie) document.getElementById("detail").scrollIntoView({ behavior: "smooth", block: "nearest" });
  }));
  const d = document.getElementById("detail");
  if (!choisie) { d.hidden = true; return; }
  d.hidden = false;
  const f = D.familles.find(x => x.nom === choisie);
  const etats = [...new Set(f.pieces.map(p => p.etat))];
  const ligne = (l, sens) => `<div>${sens === "s" ? `<b>${esc(l.de)}</b> → ${esc(l.vers)}` : `${esc(l.de)} → <b>${esc(l.vers)}</b>`}<br><span style="color:var(--pale)">${esc(l.dit)}</span></div>`;
  d.innerHTML = `<h3>${esc(f.nom)}</h3><div class="role">${esc(f.role)}</div>
    ${L.sort.length + L.entre.length ? `<div class="liens">${L.entre.map(l => ligne(l, "e")).join("")}${L.sort.map(l => ligne(l, "s")).join("")}</div>` : ""}
    ${etats.length > 1 ? `<div class="filtres"><button data-e="" class="${filtre ? "" : "actif"}">tout (${f.pieces.length})</button>${etats.map(e => `<button data-e="${e}" class="${filtre === e ? "actif" : ""}">${e} (${f.pieces.filter(p => p.etat === e).length})</button>`).join("")}</div>` : ""}
    <div class="pieces">${f.pieces.filter(p => !filtre || p.etat === filtre).map(p => piece(p, false)).join("")}</div>`;
  d.querySelectorAll(".filtres button").forEach(b => b.addEventListener("click", () => { filtre = b.dataset.e || null; dessiner(); }));
}
choisie = null;
dessiner();
document.getElementById("liste-doutes").innerHTML = toutes.filter(p => p.doute).map(p => piece(p, true)).join("");
document.getElementById("princ").innerHTML = D.principes.map(p => `<div><b>${esc(p.principe)}</b><span class="bad ${cls(p.tenu)}">${p.tenu === "oui" ? "tenu" : p.tenu === "non" ? "pas tenu" : "en partie"}</span><span>${esc(p.dit)}</span></div>`).join("");
document.getElementById("abs").innerHTML = D.absents.map(a => `<div><b>${esc(a.nom)}</b>${esc(a.dit)}</div>`).join("");
document.getElementById("audit-liste").innerHTML = D.a_auditer.map(q => `<li>${esc(q)}</li>`).join("");
</script></body></html>'''


def build(data):
    """The page, the data inlined in it."""
    return HTML.replace("/*DATA*/null", json.dumps(data, ensure_ascii=False).replace("</", "<\\/"))


def main(argv):
    src = pathlib.Path(argv[0]) if argv else DATA
    out = pathlib.Path(argv[1]) if len(argv) > 1 else OUT
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(build(json.loads(src.read_text())))
    print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
