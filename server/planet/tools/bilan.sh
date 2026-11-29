#!/bin/sh
# The bilan of a version on thirty seeds, once, at the end of a round:
#
#     tools/bilan.sh v12 OUT_DIR [settings.ron]
#
# writes OUT_DIR/bilan-v12.json (release build, every core).
#
# The shape of the plates' edges, on the six seeds of the study of 29
# November (44, 31, 32, 36, 6, 14), with the bilan of those six:
#
#     tools/bilan.sh --shapes v24 OUT_DIR [settings.ron]
#
# writes OUT_DIR/formes-v24.json and OUT_DIR/bilan-v24.json (whose last
# section is the census of the plates' lives, of their edges' jumps and of
# the trenches' hinges through the history), and prints
# the table that compares them with the baseline kept in tools/repere/
# (version 21, the last before the edges became objects).
set -eu
shapes=
if [ "$1" = --shapes ]; then
    shapes=1
    shift
fi
version=$1
out=$(realpath "$2")
settings=${3:+--settings $(realpath "$3")}
tools=$(realpath "$(dirname "$0")")
cd "$tools/../.."
cage=$(command -v soul-cap || true)
if [ -n "$shapes" ]; then
    seeds=44,31,32,36,6,14
    # shellcheck disable=SC2086
    $cage cargo run --release -q -p planet --example bilan -- \
        $settings --seeds $seeds --shapes "$out/formes-$version.json"
    # shellcheck disable=SC2086
    $cage cargo run --release -q -p planet --example bilan -- \
        $settings --seeds $seeds --version "$version" --out "$out/bilan-$version.json"
    exec python3 "$tools/formes.py" --resume "$tools/repere/formes-v21.json" "$out/formes-$version.json"
fi
# shellcheck disable=SC2086
exec $cage cargo run --release -q -p planet --example bilan -- \
    $settings --seeds 1-30 --version "$version" --out "$out/bilan-$version.json"
