#!/usr/bin/env bash
# Printed into every new session, and again after a conversation is compacted, so that a session
# starts holding the whole game (ROADMAP.md, rule 11). The SessionStart hook in settings.json calls
# it. It only reads. Since 2026-12-06 it prints the one page and nothing else: the rest is a file
# away, and every session pays for what is printed here.
cd "$(dirname "$(readlink -f "$0")")/.." || exit 0
cat design/in-one-page.md
