#!/usr/bin/env python3
"""Build the project book: an mdBook source tree made from the repository's
documents, in the reading order of plan.txt.

    python3 -I tools/book/build.py [--root REPO] [--out DIR] [--check] [--quiet]

The source tree goes to DIR/src (default ~/.cache/soul-book/src), with
book.toml beside it; `mdbook build DIR` or `mdbook serve DIR` makes the book.
Pages keep the path of their source file under the repository root, so the
links and images between documents keep working; the images and other files
a page references are symbolic links to the originals. Only files that
changed are written and files no longer produced are removed, so a second
run is quick and an `mdbook serve` running beside it rebuilds only on a real
change.

--check builds the book with mdbook and checks that every chapter of the
summary has its page and that every image a page shows exists.

Standard library only.
"""

from __future__ import annotations

import argparse
import glob
import html
import os
import re
import shutil
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
URL = re.compile(r"^[a-zA-Z][a-zA-Z0-9+.-]*:")
MD_LINK = re.compile(r"(!?\[[^\]\n]*\]\()(<[^>\n]+>|[^)\s]+)((?:\s+\"[^\"\n]*\")?\))")
HTML_REF = re.compile(r"""((?:src|href)\s*=\s*)(["'])([^"'\n]+)\2""", re.I)
CSS_URL = re.compile(r"""url\(\s*(["']?)([^"')\n]+)\1\s*\)""", re.I)
ASSET_EXT = {
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".svg", ".avif", ".bmp",
    ".css", ".js", ".json", ".mp4", ".webm", ".ogg", ".mp3", ".wav", ".pdf",
    ".ttf", ".woff", ".woff2", ".csv", ".txt",
    # source and data files a document links to, served as they are
    "", ".rs", ".gd", ".ron", ".py", ".toml", ".sh", ".tscn", ".yml", ".yaml",
}


@dataclass
class Node:
    title: str
    path: str | None = None
    option: str = ""
    level: int = 0
    children: list[Node] = field(default_factory=list)
    groups: list[tuple[str, list[int]]] = field(default_factory=list)
    page: str | None = None  # page path in src, set when built


@dataclass
class Part:
    title: str
    chapters: list[Node] = field(default_factory=list)


class Book:
    def __init__(self, root: Path) -> None:
        self.root = root
        self.files: dict[str, str | Path] = {}  # src-relative path -> text or symlink target
        self.missing: list[str] = []
        self.placed: set[str] = set()

    # -- output -------------------------------------------------------
    def put(self, rel: str, text: str) -> None:
        self.files[rel] = text

    def link_asset(self, target: Path) -> str | None:
        """Mirror a file referenced by a page at its path under the root."""
        try:
            rel = target.resolve().relative_to(self.root.resolve())
        except ValueError:
            return None
        if not target.is_file():
            return None
        self.files.setdefault(rel.as_posix(), target.resolve())
        return rel.as_posix()

    # -- references ---------------------------------------------------
    def fix_refs(self, text: str, source: Path, depth_extra: int, is_html: bool) -> str:
        """Link the assets a document references; re-root its relative links
        when its page sits deeper than the source (a split file)."""
        base = source.parent
        prefix = "../" * depth_extra

        def one(ref: str) -> str:
            raw = ref.strip("<>")
            if not raw or raw.startswith(("#", "//")) or URL.match(raw):
                return ref
            path, _, frag = raw.partition("#")
            path_only = path.split("?")[0]
            if path_only.startswith("/"):
                target = Path(path_only)
                rel = self.link_asset(target) if target.suffix.lower() in ASSET_EXT else None
                if rel is None:
                    return ref
                here = (Path(self.page_rel(source)).parent / ("x/" * depth_extra)).as_posix()
                new = os.path.relpath(rel, here)
                return new + ("#" + frag if frag else "")
            target = base / path_only
            if target.suffix.lower() in ASSET_EXT:
                self.link_asset(target)
            if depth_extra and path_only:
                return f"<{prefix}{raw}>" if ref.startswith("<") else prefix + raw
            return ref

        def md_sub(m: re.Match) -> str:
            return m.group(1) + one(m.group(2)) + m.group(3)

        def html_sub(m: re.Match) -> str:
            return m.group(1) + m.group(2) + one(m.group(3)) + m.group(2)

        def css_sub(m: re.Match) -> str:
            return "url(" + m.group(1) + one(m.group(2)) + m.group(1) + ")"

        if not is_html:
            text = self.outside_code(text, lambda t: MD_LINK.sub(md_sub, t))
        text = HTML_REF.sub(html_sub, text) if is_html else self.outside_code(text, lambda t: HTML_REF.sub(html_sub, t))
        if is_html:
            text = CSS_URL.sub(css_sub, text)
        return text

    @staticmethod
    def outside_code(text: str, fn) -> str:
        out, buf, fence = [], [], None
        for line in text.split("\n"):
            m = re.match(r"^\s*(```+|~~~+)", line)
            if fence is None and m:
                if buf:
                    out.append(fn("\n".join(buf)))
                buf, fence = [], m.group(1)[:3]
                out.append(line)
                continue
            if fence is not None:
                out.append(line)
                if line.strip().startswith(fence):
                    fence = None
                continue
            buf.append(line)
        if buf:
            out.append(fn("\n".join(buf)))
        return "\n".join(out)

    def page_rel(self, source: Path) -> str:
        return source.resolve().relative_to(self.root.resolve()).as_posix()

    # -- pages --------------------------------------------------------
    def read(self, rel: str) -> str | None:
        p = self.root / rel
        if not p.is_file():
            self.missing.append(rel)
            return None
        return p.read_text(encoding="utf-8", errors="replace")

    def build_node(self, node: Node, trail: str) -> None:
        if node.page is not None:
            return  # a page made by its parent (a section of a split file, a decision)
        if node.path and node.path in self.placed:
            print(f"warning: {node.path} placed twice; kept the first", file=sys.stderr)
            node.path = None
        if node.path:
            self.placed.add(node.path)
        if node.option == "decisions":
            self.decisions(node)
        elif node.path is None:
            node.page = f"_pages/{trail}.md"
        elif node.path.lower().endswith((".html", ".htm")):
            self.html_page(node)
        elif node.path.lower().endswith(".md"):
            self.md_page(node)
        else:
            self.text_page(node)
        for i, child in enumerate(node.children):
            self.build_node(child, f"{trail}-{i + 1:02}")
        if node.path is None and node.page and node.option != "decisions":
            lines = [f"# {node.title}", ""]
            for child in node.children:
                if child.page:
                    lines.append(f"- [{esc(child.title)}]({rel_link(node.page, child.page)})")
            self.put(node.page, "\n".join(lines) + "\n")

    def md_page(self, node: Node) -> None:
        text = self.read(node.path)
        if text is None:
            return
        source = self.root / node.path
        m = re.match(r"split=(#+)$", node.option)
        if not m:
            node.page = node.path
            self.put(node.page, self.fix_refs(text, source, 0, False))
            return
        level = len(m.group(1))
        head, sections = split_sections(text, level)
        stem = node.path[:-3]
        node.page = node.path
        index = [self.fix_refs(head.rstrip(), source, 0, False), ""]
        for i, (title, body) in enumerate(sections):
            page = f"{stem}/{i + 1:02}-{slug(title)}.md"
            body = re.sub(r"^#{%d} " % level, "# ", body, count=1)
            self.put(page, self.fix_refs(body, source, 1, False))
            index.append(f"- [{esc(title)}]({rel_link(node.page, page)})")
            node.children.insert(i, Node(title=title, level=node.level + 1, page=page))
        self.put(node.page, "\n".join(index) + "\n")

    def decisions(self, node: Node) -> None:
        text = self.read(node.path)
        if text is None:
            return
        source = self.root / node.path
        head, sections = split_sections(text, 3)
        stem = node.path[:-3]
        node.page = node.path
        by_num: dict[int, tuple[str, str]] = {}
        for title, body in sections:
            m = re.match(r"D(\d+)\b", title)
            if not m:
                continue
            num = int(m.group(1))
            page = f"{stem}/D{num:02}.md"
            body = re.sub(r"^### ", "# ", body, count=1).rstrip().rstrip("-").rstrip() + "\n"
            self.put(page, self.fix_refs(body, source, 1, False))
            by_num[num] = (title, page)
        groups = list(node.groups)
        grouped = {n for _, nums in groups for n in nums}
        rest = sorted(n for n in by_num if n not in grouped)
        if rest:
            groups.append(("Autres décisions", rest))
        index = [head.rstrip().replace("\n---", ""), "",
                 "Each decision has its own page; here they are by subject.", ""]
        for gi, (gtitle, nums) in enumerate(groups):
            gpage = f"{stem}/groupe-{gi + 1:02}.md"
            gnode = Node(title=gtitle, level=node.level + 1, page=gpage)
            glines = [f"# {gtitle}", ""]
            index += [f"## [{esc(gtitle)}]({rel_link(node.page, gpage)})", ""]
            for n in sorted(nums):
                if n not in by_num:
                    continue
                title, page = by_num[n]
                gnode.children.append(Node(title=title, level=node.level + 2, page=page))
                glines.append(f"- [{esc(title)}]({rel_link(gpage, page)})")
                index.append(f"- [{esc(title)}]({rel_link(node.page, page)})")
            index.append("")
            self.put(gpage, "\n".join(glines) + "\n")
            node.children.append(gnode)
        self.put(node.page, "\n".join(index) + "\n")

    def html_page(self, node: Node) -> None:
        source = self.root / node.path
        if not source.is_file():
            self.missing.append(node.path)
            return
        text = source.read_text(encoding="utf-8", errors="replace")
        self.fix_refs(text, source, 0, True)  # links the assets it uses
        self.link_asset(source)
        node.page = node.path + ".md"
        name = Path(node.path).name
        self.put(node.page, (
            f"# {node.title}\n\n"
            f"*Page HTML d'origine: `{node.path}`. "
            f"[L'ouvrir seule dans un onglet]({name}).*\n\n"
            f'<iframe src="{html.escape(name)}" title="{html.escape(node.title)}" '
            f'style="width:100%;height:85vh;border:1px solid #8884;border-radius:4px" '
            f'loading="lazy"></iframe>\n'
        ))

    def text_page(self, node: Node) -> None:
        text = self.read(node.path)
        if text is None:
            return
        node.page = node.path + ".md"
        self.put(node.page, f"# {node.title}\n\n```text\n{text.rstrip()}\n```\n")


# -- plan -----------------------------------------------------------------
def parse_plan(path: Path, root: Path) -> list[Part]:
    parts: list[Part] = []
    stack: list[Node] = []
    for n, raw in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        line = raw.rstrip()
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if line.startswith("= "):
            parts.append(Part(line[2:].strip()))
            stack = []
            continue
        indent = len(line) - len(line.lstrip(" "))
        body = line.strip()
        if body.startswith(": "):
            gtitle, _, nums = body[2:].rpartition("=")
            stack[-1].groups.append((gtitle.strip(), parse_nums(nums)))
            continue
        if not body.startswith("- ") or not parts:
            sys.exit(f"plan.txt:{n}: cannot read {line!r}")
        level = indent // 2
        fields = [f.strip() for f in body[2:].split("|")]
        title, src, option = fields[0], (fields[1] if len(fields) > 1 else None), (fields[2] if len(fields) > 2 else "")
        nodes = expand(Node(title, src, option, level), root)
        while stack and stack[-1].level >= level:
            stack.pop()
        siblings = stack[-1].children if stack else parts[-1].chapters
        siblings.extend(nodes)
        stack.append(nodes[-1])
    return parts


def parse_nums(text: str) -> list[int]:
    out: list[int] = []
    for piece in text.split(","):
        a, _, b = piece.strip().partition("-")
        out += list(range(int(a), int(b or a) + 1))
    return out


def expand(node: Node, root: Path) -> list[Node]:
    if not node.path or not any(c in node.path for c in "*?["):
        if node.title == "*" and node.path:
            node.title = first_heading(root / node.path)
        return [node]
    found = sorted(glob.glob(glob.escape(str(root)) + "/" + node.path))
    out = []
    for f in found:
        rel = Path(f).relative_to(root).as_posix()
        title = first_heading(Path(f)) if node.title == "*" else node.title
        out.append(Node(title, rel, node.option, node.level))
    return out or [Node(node.title if node.title != "*" else node.path, node.path, node.option, node.level)]


def first_heading(path: Path) -> str:
    try:
        for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
            if line.startswith("#"):
                return line.lstrip("#").strip()
    except OSError:
        pass
    return path.stem


def split_sections(text: str, level: int) -> tuple[str, list[tuple[str, str]]]:
    marker = "#" * level + " "
    head: list[str] = []
    sections: list[tuple[str, list[str]]] = []
    fence = None
    for line in text.split("\n"):
        m = re.match(r"^\s*(```+|~~~+)", line)
        if m:
            fence = None if fence and line.strip().startswith(fence) else (fence or m.group(1)[:3])
        if fence is None and line.startswith(marker):
            sections.append((line[len(marker):].strip(), [line]))
            continue
        (sections[-1][1] if sections else head).append(line)
    return "\n".join(head), [(t, "\n".join(b)) for t, b in sections]


def slug(text: str) -> str:
    import unicodedata
    s = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode().lower()
    s = re.sub(r"[^a-z0-9]+", "-", s).strip("-")
    return s[:48].rstrip("-") or "section"


def esc(title: str) -> str:
    return title.replace("[", "\\[").replace("]", "\\]")


def rel_link(from_page: str, to_page: str) -> str:
    rel = os.path.relpath(to_page, os.path.dirname(from_page) or ".")
    return rel.replace(" ", "%20")


# -- summary ----------------------------------------------------------------
def summary(parts: list[Part], counts: dict[str, int]) -> str:
    lines = ["# Summary", "", "[Comment lire ce livre](lire.md)", ""]

    def walk(node: Node, depth: int, part: str) -> None:
        if node.page is None:
            for c in node.children:
                walk(c, depth, part)
            return
        counts[part] = counts.get(part, 0) + 1
        lines.append("    " * depth + f"- [{esc(node.title)}]({node.page.replace(' ', '%20')})")
        for c in node.children:
            walk(c, depth + 1, part)

    for part in parts:
        lines += [f"# {part.title}", ""]
        for ch in part.chapters:
            walk(ch, 0, part.title)
        lines.append("")
    return "\n".join(lines)


# -- write ------------------------------------------------------------------
def sync(src: Path, files: dict[str, str | Path]) -> tuple[int, int]:
    written = removed = 0
    for rel, content in files.items():
        dest = src / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(content, Path):
            if dest.is_symlink() and os.readlink(dest) == str(content):
                continue
            if dest.exists() or dest.is_symlink():
                dest.unlink()
            dest.symlink_to(content)
        else:
            data = content.encode("utf-8")
            if dest.is_file() and not dest.is_symlink() and dest.read_bytes() == data:
                continue
            if dest.is_symlink():
                dest.unlink()
            dest.write_bytes(data)
        written += 1
    keep = set(files)
    for dirpath, dirnames, filenames in os.walk(src, topdown=False):
        for name in filenames:
            p = Path(dirpath) / name
            if p.relative_to(src).as_posix() not in keep:
                p.unlink()
                removed += 1
        for name in dirnames:
            p = Path(dirpath) / name
            if p.is_symlink():
                if p.relative_to(src).as_posix() not in keep:
                    p.unlink()
                    removed += 1
            elif not any(p.iterdir()):
                p.rmdir()
    return written, removed


def check(out: Path, src: Path) -> int:
    mdbook = shutil.which("mdbook") or os.path.expanduser("~/.local/bin/mdbook")
    r = subprocess.run([mdbook, "build", str(out)], capture_output=True, text=True)
    if r.returncode:
        print(r.stderr[-2000:], file=sys.stderr)
        return 1
    book = out / "book"
    bad = 0
    pages = re.findall(r"\]\(([^)]+\.md)\)", (src / "SUMMARY.md").read_text(encoding="utf-8"))
    for p in pages:
        p = p.replace("%20", " ")
        html_name = Path(p).with_suffix(".html")
        if not (src / p).exists() or not (book / html_name).exists():
            print(f"broken chapter: {p}")
            bad += 1
    images = 0
    for page in book.rglob("*.html"):
        if page.name in ("print.html", "toc.html", "404.html"):
            continue
        for m in re.finditer(r"<img[^>]+src=\"([^\"]+)\"", page.read_text(encoding="utf-8", errors="replace")):
            ref = html.unescape(m.group(1))
            if URL.match(ref) or ref.startswith("data:"):
                continue
            images += 1
            target = (page.parent / ref.split("#")[0].split("?")[0].replace("%20", " "))
            if not target.exists():
                print(f"broken image: {page.relative_to(book)} -> {ref}")
                bad += 1
    print(f"check: {len(pages)} chapters, {images} images, {bad} broken")
    return 1 if bad else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", type=Path, default=HERE.parent.parent)
    ap.add_argument("--out", type=Path, default=Path.home() / ".cache" / "soul-book")
    ap.add_argument("--plan", type=Path, default=HERE / "plan.txt")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()
    t0 = time.monotonic()
    root, out = args.root.resolve(), args.out.expanduser()
    src = out / "src"
    book = Book(root)
    parts = parse_plan(args.plan, root)
    for pi, part in enumerate(parts):
        for ci, ch in enumerate(part.chapters):
            book.build_node(ch, f"{pi + 1}-{ci + 1:02}")
    counts: dict[str, int] = {}
    book.put("SUMMARY.md", summary(parts, counts))
    table = "\n".join(f"| {esc(p.title)} | {counts.get(p.title, 0)} |" for p in parts)
    lire = (HERE / "lire.md").read_text(encoding="utf-8").replace("@@PARTS@@", "| Partie | Pages |\n|---|---|\n" + table)
    book.put("lire.md", lire)
    out.mkdir(parents=True, exist_ok=True)
    toml = (HERE / "book.toml").read_bytes()
    if not (out / "book.toml").is_file() or (out / "book.toml").read_bytes() != toml:
        (out / "book.toml").write_bytes(toml)
    written, removed = sync(src, book.files)
    pages = sum(counts.values())
    if not args.quiet or written or removed:
        print(f"book: {pages} pages in {len(parts)} parts, {written} files written, "
              f"{removed} removed, {len(book.missing)} sources missing, {time.monotonic() - t0:.1f} s")
        for m in book.missing[:20]:
            print(f"  missing: {m}")
    if not args.quiet:
        for p in parts:
            print(f"  {counts.get(p.title, 0):4}  {p.title}")
    return check(out, src) if args.check else 0


if __name__ == "__main__":
    sys.exit(main())
