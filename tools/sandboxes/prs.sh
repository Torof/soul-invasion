#!/usr/bin/env bash
# One line per pull request of the game: "<branch> <number> <state>".
# Kept apart from main.gd: OS.execute goes through sh, which mangles jq.
# Run from the repository holding this file (linked from the launcher folder).
cd "$(dirname "$(readlink -f "$0")")" || exit 0
gh pr list --state all --limit 200 --json number,state,headRefName \
    --jq '.[] | "\(.headRefName) \(.number) \(.state)"' 2>/dev/null
