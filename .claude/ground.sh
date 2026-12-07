#!/usr/bin/env bash
# Printed into every new session, and again after a conversation is compacted, so that a session
# starts holding the whole game. The SessionStart hook in settings.json calls it. It only reads. It
# prints the one page and nothing else: the rest is a file away, and every session pays for what is
# printed here.
cd "$(dirname "$(readlink -f "$0")")/.." || exit 0
cat DESIGN.md
