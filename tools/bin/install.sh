#!/usr/bin/env bash
# Links the project's local commands and the sandbox window to this checkout.
#
#   tools/bin/install.sh            link (again: idempotent)
#   tools/bin/install.sh --dry-run  say what it would link, change nothing
#   tools/bin/install.sh --force    also from a checkout that is not the main
#                                   worktree (a git worktree under ~/.cache, say)
#
# Every tools/bin/soul-* becomes ~/.local/bin/soul-* (a symbolic link), and the
# code of the sandbox window, tools/sandboxes/, is linked file by file into
# ~/.local/share/soul-launcher, where its saved data (sandboxes.json) and its
# logs stay. A file already there is replaced by the link; nothing else is
# touched. Run it from the checkout the lead plays from: the links follow
# that checkout, so a `git pull` there updates every command at once.
set -eu
REPO=$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)
DRY=
FORCE=
for a in "$@"; do
    case "$a" in
        --dry-run) DRY=1 ;;
        --force) FORCE=1 ;;
        *) echo "install.sh: unknown option $a" >&2; exit 2 ;;
    esac
done

# A linked worktree is a passing copy: linking the commands to it would break
# them when it is removed.
common=$(git -C "$REPO" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)
own=$(git -C "$REPO" rev-parse --path-format=absolute --git-dir 2>/dev/null || true)
if [ -z "$FORCE" ] && [ -n "$common" ] && [ "$common" != "$own" ]; then
    echo "install.sh: $REPO is a linked git worktree, not the main checkout." >&2
    echo "Run it from the checkout the lead plays from, or pass --force." >&2
    exit 1
fi

link() { # link TARGET LINK
    if [ "$(readlink "$2" 2>/dev/null)" = "$1" ]; then
        return
    fi
    echo "$2 -> $1"
    [ -n "$DRY" ] || ln -sfn "$1" "$2"
}

BIN="$HOME/.local/bin"
LAUNCHER="$HOME/.local/share/soul-launcher"
[ -n "$DRY" ] || mkdir -p "$BIN" "$LAUNCHER/logs"
for f in "$REPO"/tools/bin/soul-*; do
    case "$f" in *.html) continue ;; esac  # soul-cr's style sheet, read beside it
    link "$f" "$BIN/$(basename "$f")"
done
for f in main.gd main.gd.uid main.tscn project.godot prs.sh; do
    link "$REPO/tools/sandboxes/$f" "$LAUNCHER/$f"
done
echo "install.sh: linked to $REPO"
