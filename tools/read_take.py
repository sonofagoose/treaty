#!/usr/bin/env python3
"""Reads a take of his hands and its session's log, and says in a few lines what happened.

    python3 tools/read_take.py results/take-STAMP.txt [results/treaty-STAMP.txt]

A take (treaty/src/record.rs) holds the hands by the world's step, 60 a second. The session's log
holds what the play said happened, in the world's seconds. This puts the two side by side: when each
beat of the opening came, how long the Garden waited for its first chord, each fight with the
presses made inside it, each landmark, every long stretch with nothing happening, and what the
unit measured. A reader, with no tests: run it and look.
"""
import re
import sys
from pathlib import Path

STEPS = 60.0       # the world's steps a second
STILL = 20.0       # a stretch this long with nothing said is worth a line
FIGHT_GAP = 12.0   # fight lines further apart than this are two fights

NAMES = {
    "bottom": "B (jump)", "right": "A (sprint, dodge)", "left": "strike", "top": "top face",
    "L1": "L1", "L2": "L2", "R1": "R1 (call)", "R2": "R2 (hum)", "R3": "R3", "L3": "L3 (mark)",
    "up": "D-pad up", "down": "D-pad down", "dpad-left": "D-pad left", "dpad-right": "D-pad right",
    "start": "Start", "select": "Select",
}


def read_take(path):
    """The take's header, and its presses: (seconds, button) for each press, with how long held."""
    head, downs, holds, moving, marks = [], [], [], [], []
    open_at = {}
    last = 0
    stick = (0.0, 0.0)
    for line in Path(path).read_text().splitlines():
        if line.startswith("#"):
            head.append(line[1:].strip())
            continue
        part = line.split()
        if len(part) < 2 or not part[0].isdigit():
            continue
        step, what = int(part[0]), part[1]
        last = max(last, step)
        t = step / STEPS
        if what == "mark":
            marks.append(t)
        elif what == "stick" and len(part) >= 4:
            stick = (float(part[2]), float(part[3]))
            moving.append((t, abs(stick[0]) > 0.2 or abs(stick[1]) > 0.2))
        elif len(part) >= 3 and part[2] == "down":
            # a press read by the sound thread is written twice, once with its sample: count one
            if open_at.get(what) != step:
                downs.append((t, what))
                open_at[what] = step
        elif len(part) >= 3 and part[2] == "up":
            began = open_at.pop(what, None)
            if began is not None:
                holds.append((what, (step - began) / STEPS))
    return head, downs, holds, moving, marks, last / STEPS


def read_log(path):
    """The log's lines that carry a time, as (seconds, text), and the unit's measures."""
    said, frames, buffers = [], [], []
    for line in Path(path).read_text().splitlines():
        m = re.search(r"work in a frame ([\d.]+) ms on average, ([\d.]+) ms at most", line)
        if m:
            frames.append((float(m.group(1)), float(m.group(2))))
            continue
        m = re.search(r"slowest buffer so far took (\d+) us", line)
        if m:
            buffers.append(int(m.group(1)))
            continue
        m = re.search(r"^(.*?),? at ([\d.]+) s", line)
        if m:
            said.append((float(m.group(2)), m.group(1).strip()))
    return said, frames, buffers


def between(downs, a, b, button):
    return sum(1 for t, w in downs if w == button and a <= t <= b)


def share_moving(moving, a, b):
    """The part of the time from a to b that the left stick was pushed."""
    pushed, was, at = 0.0, False, a
    for t, now in moving:
        if t <= a:
            was = now
            continue
        if t >= b:
            break
        if was:
            pushed += t - at
        was, at = now, t
    if was:
        pushed += b - at
    return pushed / (b - a) if b > a else 0.0


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    take = Path(sys.argv[1])
    log = Path(sys.argv[2]) if len(sys.argv) > 2 else take.with_name(
        take.name.replace("take-", "treaty-", 1))
    head, downs, holds, moving, marks, length = read_take(take)
    print(f"{take}: {'; '.join(head[1:2]) or 'no header'}; {length / 60:.1f} minutes of hands")
    if not log.exists():
        print(f"   no session log beside it ({log.name}): the hands only")
        said, frames, buffers = [], [], []
    else:
        said, frames, buffers = read_log(log)
        # where the story began: from a save, or from the dark
        for line in log.read_text().splitlines():
            if line.startswith("the save: ") and " read: " in line:
                print("began from the save: " + line.split(" read: ", 1)[1])
            elif line.startswith("the save does not read"):
                print(line)

    # the opening
    beats = [(t, s.split(":", 1)[1].strip()) for t, s in said if s.startswith("the opening:")]
    if beats:
        print("the opening: " + ", ".join(f"{name} {t:.0f} s" for t, name in beats))
    garden = next((t for t, name in beats if name == "Garden"), None)

    # the chords
    chords = [t for t, s in said if s.startswith("the chord:")]
    if garden is not None:
        after = [t for t in chords if t >= garden]
        if after:
            print(f"the Garden: its first chord change {after[0] - garden:.0f} s after the page stood "
                  f"(at {after[0]:.0f} s); {len(after)} changes in all")
        else:
            print("the Garden: the chord never changed")

    # the fights
    fight = [(t, s) for t, s in said if s.startswith("the fight:") or "landmark" in s]
    groups, now = [], []
    for t, s in fight:
        if now and t - now[-1][0] > FIGHT_GAP:
            groups.append(now)
            now = []
        now.append((t, s))
    if now:
        groups.append(now)
    for i, g in enumerate(groups, 1):
        a, b = g[0][0], g[-1][0]
        count = lambda word: sum(1 for _, s in g if word in s)
        print(f"fight {i}, {a:.0f} s to {b:.0f} s ({b - a:.0f} s): "
              f"wind-ups {count('winds up')}, landings {count('lands')}, blows {count('takes a blow')}, "
              f"pockets {count('pocket')}, knocked down {count('knocked down')}, "
              f"calmed {count('calm and listens')}, home {count('comes home')}")
        print(f"   his hands in it: A {between(downs, a - 2, b, 'right')}, "
              f"strike {between(downs, a - 2, b, 'left')}, jump {between(downs, a - 2, b, 'bottom')}, "
              f"R2 {between(downs, a - 2, b, 'R2')}, L1 {between(downs, a - 2, b, 'L1')}, "
              f"L2 {between(downs, a - 2, b, 'L2')}")

    # what was won, and the way on
    for t, s in said:
        if any(w in s for w in ("landmark", "the spigot", "fell into a gap")):
            print(f"{t:.0f} s: {s}")

    # stretches with nothing happening
    times = sorted({t for t, s in said if not s.startswith(("the songbook", "the bench", "closed"))})
    edges = times + [length]
    for a, b in zip(edges, edges[1:]):
        if b - a >= STILL:
            press = sum(1 for t, _ in downs if a <= t <= b)
            print(f"nothing happened from {a:.0f} s to {b:.0f} s ({b - a:.0f} s): Hum moving "
                  f"{share_moving(moving, a, b):.0%} of it, {press} presses")

    # the book and the bench
    for word in ("the songbook opened", "the bench opened"):
        n = sum(1 for _, s in said if s.startswith(word))
        if n:
            print(f"{word} {n} time{'s' if n > 1 else ''}")
    if marks:
        print("marks (L3) at " + ", ".join(f"{t:.0f} s" for t in marks))

    # the hands, in all
    tally = {}
    for _, w in downs:
        tally[w] = tally.get(w, 0) + 1
    if tally:
        print("presses: " + ", ".join(
            f"{NAMES.get(w, w)} {n}" for w, n in sorted(tally.items(), key=lambda kv: -kv[1])))
    long_a = [h for w, h in holds if w == "right" and h >= 0.3]
    if long_a:
        print(f"   A held as a sprint {len(long_a)} times, {sum(long_a):.0f} s in all")

    # the unit
    if frames:
        avg = sorted(a for a, _ in frames)[len(frames) // 2]
        print(f"the unit: the work in a frame {avg:.2f} ms at the middle, {max(m for _, m in frames):.2f} ms "
              f"at most; the slowest sound buffer {max(buffers) if buffers else 0} us")


if __name__ == "__main__":
    main()
