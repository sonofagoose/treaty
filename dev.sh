#!/usr/bin/env bash
# Treaty's commands (CLAUDE.md, "Commands"):
#   ./dev.sh check  formatted, no lint warnings, every test passes: clean at every commit
#   ./dev.sh bot    build and play both evenings headless with the bot: log, frames and WAV in target/bot/
#   ./dev.sh run    build and run the wheel headless with scripted hands: frames and a WAV in target/run/
#   ./dev.sh ears F roughness, loudness and balance of a sound file (48 kHz WAV)
#   ./dev.sh push   cross-build for the handheld and send it, with content/, to the unit (UNIT=134)
#   ./dev.sh live   send content/ to the unit, where the running game takes it up without a restart
#   ./dev.sh pull   bring home what he set by hand on the bench (content/hand.toml), and say what changed
#   ./dev.sh take   bring home his newest take from the unit and play it back headless: log, frames and
#                   WAV in target/take/ (EVERY=K frames apart; the take's marks, L3, are in the log)
#   ./dev.sh read   say in a few lines what a take holds (the newest in results/, or the one named):
#                   the opening, the first chord, each fight and the presses in it, what was won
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
  # what content/ no longer has goes from the unit too; its hand.toml always stays
  local here
  here=$(cd "$from" && find . -type f ! -name hand.toml | sed 's|^\./||' | sort)
  "$HOST" ssh "$UNIT" "cd $ON/content && find . -type f ! -name hand.toml | sed 's|^\./||' | sort" < /dev/null \
    | comm -13 <(echo "$here") - | while read -r f; do
      "$HOST" ssh "$UNIT" "rm -f '$ON/content/$f'" < /dev/null
      echo "   removed from unit $UNIT: content/$f (no longer in content/)"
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
    cargo run --release -q -p ears -- target/run/shell.wav | grep -E 'peak|rough_share|speaker_share'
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
  take)
    F=$("$HOST" ssh "$UNIT" "ls -1t $ON/results/take-*.txt 2>/dev/null | head -1" | tr -d '\r')
    if [ -z "$F" ]; then echo "   no take on unit $UNIT yet"; exit 1; fi
    "$HOST" pull "$UNIT" "$F" results/
    T="results/$(basename "$F")"
    chmod 644 "$T"
    # its session's log comes home with it, for ./dev.sh read
    L="$(dirname "$F")/$(basename "$F" | sed 's/^take-/treaty-/')"
    "$HOST" pull "$UNIT" "$L" results/ 2>/dev/null && chmod 644 "results/$(basename "$L")" || true
    # a take begun from a save comes home with it, and plays back from it
    S="$(dirname "$F")/$(basename "$F" .txt | sed 's/^take-/save-/').toml"
    FROM=()
    if [ -n "$("$HOST" ssh "$UNIT" "test -f '$S' && echo yes" | tr -d '\r')" ]; then
      "$HOST" pull "$UNIT" "$S" results/ && chmod 644 "results/$(basename "$S")"
      FROM=(--from "results/$(basename "$S")")
    fi
    made=$(sed -n 's/^# build \([0-9a-f]*\).*/\1/p' "$T" | head -1)
    if [ -n "$made" ] && [ "$made" != "$(git rev-parse --short HEAD)" ]; then
      echo "   the take was made on build $made, and this is $(git rev-parse --short HEAD): its replay may part from his path"
    fi
    cargo build --release -q -p treaty
    rm -rf target/take && mkdir -p target/take && cp -r content target/take/content
    rm -f target/take/content/hand.toml
    SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy ./target/release/treaty --headless --hands "$T" "${FROM[@]}" \
      --content target/take/content --dump target/take/frames --dump-every "${EVERY:-6}" \
      --wav target/take/take.wav --log target/take/log.txt > /dev/null 2>&1 || true
    grep -E 'mark|the opening:|landmark|ran ' target/take/log.txt || true
    echo "   $T played back: target/take/ (log.txt, frames/, take.wav)"
    python3 tools/read_take.py "$T"
    ;;
  read)
    T=${2:-$(ls -1t results/take-*.txt 2>/dev/null | head -1)}
    if [ -z "$T" ]; then echo "   no take in results/ yet: ./dev.sh take brings his newest home"; exit 1; fi
    python3 tools/read_take.py "$T" "${@:3}"
    ;;
  test)
    cargo test --workspace
    ;;
  check)
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -q -- -D warnings
    cargo test --workspace -q
    # no file past 500 lines (docs/engine.md, "How the code is kept", 6)
    long=$(find accord treaty tools -name '*.rs' -not -path '*/target/*' -exec wc -l {} + | awk '$2 != "total" && $1 > 500')
    if [ -n "$long" ]; then echo "   past 500 lines, split by concern:"; echo "$long"; exit 1; fi
    # no branching on a name: what differs between kinds is data (rule 11)
    if grep -rn --include='*.rs' -e 'name\.as_str()' -e 'name == "' accord treaty; then
      echo "   branching on a name: make it a field in content"; exit 1
    fi
    echo "   clean: formatted, no warnings, every test passes, no file past 500 lines, no name matched"
    ;;
  bot)
    cargo build --release -p treaty
    rm -rf target/bot && mkdir -p target/bot && cp -r content target/bot/content && rm -f target/bot/content/hand.toml
    SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy ./target/release/treaty --headless --bot \
      --frames "${FRAMES:-10800}" --content target/bot/content --dump target/bot/frames \
      --dump-every "${EVERY:-30}" --wav target/bot/evening.wav 2>&1 | tee target/bot/log.txt
    cargo run --release -q -p ears -- target/bot/evening.wav | grep -E 'peak|rough_share|rough_longest|^rough'
    echo "   the log in target/bot/log.txt, frames in target/bot/frames, the sound in target/bot/evening.wav"
    ;;
  ears)
    cargo run --release -q -p ears -- "${@:2}"
    ;;
  *)
    sed -n '2,15p' "$0"
    exit 2
    ;;
esac
