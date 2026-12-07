#!/usr/bin/env bash
# Treaty's commands (CLAUDE.md, "Commands"):
#   ./dev.sh run    build for the laptop and run headless with scripted hands: frames and a WAV in target/run/
#   ./dev.sh push   cross-build for the handheld and send it, with content/, to the unit (UNIT=134)
#   ./dev.sh live   send content/ to the unit, where the running game takes it up without a restart
#   ./dev.sh pull   bring home what he set by hand on the bench (content/hand.toml), and say what changed
#   ./dev.sh test   the unit tests
# push, live and pull touch the handheld: only the session that orchestrates runs them.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
UNIT=${UNIT:-134}
HOST=${CRADLE_HOST:-../handy/tools/cradle-host}
ON=/roms/ports/treaty

send_content() {
  local from=$1
  "$HOST" ssh "$UNIT" "mkdir -p $ON/content"
  (cd "$from" && find . -type f ! -name hand.toml | sed 's|^\./||') | while read -r f; do
    "$HOST" ssh "$UNIT" "mkdir -p $ON/content/$(dirname "$f")" < /dev/null
    "$HOST" push "$UNIT" "$from/$f" "$ON/content/$f" < /dev/null
  done
  echo "   content sent to unit $UNIT (its hand.toml left as it is)"
}

case "${1:-}" in
  run)
    cargo build --release -p treaty
    rm -rf target/run && mkdir -p target/run && cp -r content target/run/content
    SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy ./target/release/treaty --headless \
      --frames "${FRAMES:-780}" --hands treaty/hands/shell.txt --content target/run/content \
      --dump target/run/frames --dump-every "${EVERY:-60}" --wav target/run/shell.wav
    if [ -x game/build/ears ]; then game/build/ears target/run/shell.wav | grep -E 'peak|rough_share|speaker_share'; fi
    echo "   frames in target/run/frames, the sound in target/run/shell.wav"
    ;;
  push)
    cargo build --release --target aarch64-unknown-linux-gnu -p treaty
    D=target/dist/ports/treaty
    rm -rf target/dist && mkdir -p "$D/results"
    cp target/aarch64-unknown-linux-gnu/release/treaty "$D/treaty-aarch64"
    cp treaty/port/Treaty.sh target/dist/ports/Treaty.sh
    git rev-parse --short HEAD > "$D/build.txt"
    "$HOST" ssh "$UNIT" "mkdir -p $ON/results"
    "$HOST" push "$UNIT" "$D/treaty-aarch64" "$ON/treaty-aarch64"
    "$HOST" push "$UNIT" "$D/build.txt" "$ON/build.txt"
    send_content content
    if "$HOST" ssh "$UNIT" '[ -d /opt/cradle/apps ]' 2>/dev/null; then
      "$HOST" push "$UNIT" target/dist/ports/Treaty.sh /tmp/Treaty.sh
      "$HOST" ssh "$UNIT" 'sudo install -m 755 /tmp/Treaty.sh /opt/cradle/apps/Treaty.sh && rm -f /tmp/Treaty.sh'
    else
      "$HOST" push "$UNIT" target/dist/ports/Treaty.sh /roms/ports/Treaty.sh
    fi
    echo "   Treaty is on unit $UNIT, beside Gameguy"
    ;;
  live)
    send_content content
    ;;
  pull)
    rm -rf target/pull && mkdir -p target/pull
    if "$HOST" pull "$UNIT" "$ON/content/hand.toml" target/pull/ 2>/dev/null && [ -f target/pull/hand.toml ]; then
      if [ -f content/hand.toml ]; then diff content/hand.toml target/pull/hand.toml || true; else cat target/pull/hand.toml; fi
      cp target/pull/hand.toml content/hand.toml
      echo "   content/hand.toml is what he set by hand: every value in it is held (HELD.md)"
    else
      echo "   nothing set by hand on unit $UNIT yet"
    fi
    ;;
  test)
    cargo test --workspace
    ;;
  *)
    sed -n '2,8p' "$0"
    exit 2
    ;;
esac
