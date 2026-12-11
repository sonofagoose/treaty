#!/bin/bash
# Treaty: the game on Accord (EmulationStation "Ports" launcher), beside Gameguy, the Zig game.
# Session logs go to treaty/results/ next to this script, each with a take of the hands (take-*.txt,
# the newest 20 kept) that ./dev.sh take brings home and plays back. Anything after the script's
# name is passed to the game, e.g. --frames 600 to stop by itself for a measurement.
# His play keeps the story in treaty/keep/save.toml and begins from it; a session begun from it has
# a copy beside its take (save-*.toml), to play the take back from. The bot's runs and a take
# played back never touch it.

if [ -r /opt/inttools/gamecontrollerdb.txt ]; then
  export SDL_GAMECONTROLLERCONFIG_FILE="${SDL_GAMECONTROLLERCONFIG_FILE:-/opt/inttools/gamecontrollerdb.txt}"
else
  XDG_DATA_HOME=${XDG_DATA_HOME:-$HOME/.local/share}
  if [ -d "/opt/system/Tools/PortMaster/" ]; then controlfolder="/opt/system/Tools/PortMaster"
  elif [ -d "/opt/tools/PortMaster/" ]; then controlfolder="/opt/tools/PortMaster"
  elif [ -d "$XDG_DATA_HOME/PortMaster/" ]; then controlfolder="$XDG_DATA_HOME/PortMaster"
  else controlfolder="/roms/ports/PortMaster"; fi
  if [ -f "$controlfolder/control.txt" ]; then
    source "$controlfolder/control.txt"
    get_controls 2>/dev/null
    [ -n "$sdl_controllerconfig" ] && export SDL_GAMECONTROLLERCONFIG="$sdl_controllerconfig"
  fi
fi

HERE="$(dirname "$(readlink -f "$0")")"
if [ -d "$HERE/treaty" ]; then
  GAMEDIR="$HERE/treaty"
elif [ -d "/roms2/ports/treaty" ]; then
  GAMEDIR="/roms2/ports/treaty"
else
  GAMEDIR="/roms/ports/treaty"
fi
cd "$GAMEDIR" || exit 1
mkdir -p results keep
STAMP=$(date +%Y%m%d-%H%M%S)
chmod +x ./treaty-aarch64 2>/dev/null

# What Gameguy's launchers learned (docs/hardware-target.md):
# 1. The storage controllers' interrupts get the last core to themselves, and the game keeps to
#    the other three.
PIN=""
SDIRQS=$(grep -a dw-mci /proc/interrupts | cut -d: -f1 | tr -d ' ')
for i in $SDIRQS; do
  echo 3 | sudo -n tee "/proc/irq/$i/smp_affinity_list" > /dev/null 2>&1 && PIN="taskset -c 0-2"
done
command -v taskset > /dev/null || PIN=""

# 2. The CPU, GPU and memory clocks are pinned at full speed; whatever started this puts them back.
G_CPU=/sys/devices/system/cpu/cpufreq/policy0/scaling_governor
G_GPU=/sys/devices/platform/ff400000.gpu/devfreq/ff400000.gpu/governor
G_MEM=/sys/devices/platform/dmc/devfreq/dmc/governor
WERE="cpu $(cat $G_CPU 2>/dev/null), gpu $(cat $G_GPU 2>/dev/null), memory $(cat $G_MEM 2>/dev/null)"
for g in $G_CPU $G_GPU $G_MEM; do echo performance | sudo -n tee "$g" > /dev/null 2>&1; done

# 3. The sound thread may ask for real-time priority.
sudo -n prlimit --pid $$ --rtprio=40:40 > /dev/null 2>&1

{ echo "clocks as started: $WERE"
  echo "clocks now: cpu $(cat $G_CPU 2>/dev/null), gpu $(cat $G_GPU 2>/dev/null), memory $(cat $G_MEM 2>/dev/null)"
  echo "priority: nice $(nice), real-time limit $(ulimit -r); storage interrupts on core(s) $(for i in $SDIRQS; do cat /proc/irq/$i/smp_affinity_list; done | sort -u | tr '\n' ' '); run with: ${PIN:-no pinning}"
  echo "build: $(cat build.txt 2>/dev/null)"
} > "results/console-$STAMP.log"
# the newest 19 takes stay, and this session's makes 20; a save copied beside a take goes with it
ls -1t results/take-*.txt 2>/dev/null | tail -n +20 | xargs -r rm -f
for s in results/save-*.toml; do
  [ -e "$s" ] || continue
  t="results/take-${s#results/save-}"
  [ -f "${t%.toml}.txt" ] || rm -f "$s"
done
# the save is his play's: never the bot's, nor a take's played back
SAVE=(--save keep/save.toml)
for a in "$@"; do case "$a" in --bot|--hands) SAVE=();; esac; done
if [ ${#SAVE[@]} -gt 0 ] && [ -f keep/save.toml ]; then cp keep/save.toml "results/save-$STAMP.toml"; fi
$PIN ./treaty-aarch64 --log "results/treaty-$STAMP.txt" --record "results/take-$STAMP.txt" "${SAVE[@]}" "$@" >> "results/console-$STAMP.log" 2>&1
echo "exit code $?" >> "results/console-$STAMP.log"

for i in $SDIRQS; do echo 0-3 | sudo -n tee "/proc/irq/$i/smp_affinity_list" > /dev/null 2>&1; done
sync
