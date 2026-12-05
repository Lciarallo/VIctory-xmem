#!/usr/bin/env bash
# Tuned launch script for VIctory-xmem (AMD RADV + unified VRAM).
# Applies the settings measured to give clean character faces, stability,
# and best frame rates (~30-37 fps avg on RX 9070 XT, 1440p FSR4 performance):
#   - VICTORY_PORT_HEAP=0        (avoids mimalloc/title allocator corruption crash)
#   - VICTORY_TEXTURE_ROOM_PERCENT=85  (avoids VRAM spill and face corruption at 90)
#   - VICTORY_RECORDS=0          (clean character faces)
#   - VICTORY_TEXTURE_NO_WAIT=0  (avoids stale remapped textures on faces)
#   - VICTORY_FSR_4K=performance + VICTORY_OUTPUT=2560x1440 (720p render -> 1440p FSR4)
#   - VICTORY_FRAME_INTERVAL_MS=16.667 (60 fps; since upstream #400 an unset value
#     keeps the title's 30 fps cap, and 10 runs past 60 and drifts from the audio)
#   - VICTORY_TEXTURE_BARRIERS=1 (texture barriers of PR #408)
#
# Optional overrides:
#   RT=1           Enable ray tracing (VICTORY_BVH_BUILDER=1)
#   CONSOLE=series-s  Use Series S profile instead of series-x
#   OUT=3840x2160  4K FSR output (1080p render)
#   FSR=0          Disable FSR 4 upscaler
#   ROOM=75        Lower texture VRAM budget further if needed
#   GAMESCOPE=0    Launch without gamescope
#   FRAME_MS=33.333  30 fps cap (title's interval)
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"

args=(
  "CONSOLE=${CONSOLE:-series-x}"
  "VICTORY_PORT_HEAP=${PORT_HEAP:-0}"
  "VICTORY_TEXTURE_ROOM_PERCENT=${ROOM:-85}"
  "VICTORY_RECORDS=${RECORDS:-0}"
  "VICTORY_TEXTURE_NO_WAIT=${NOWAIT:-0}"
  "VICTORY_FSR_4K=${FSR:-performance}"
  "VICTORY_OUTPUT=${OUT:-2560x1440}"
  "VICTORY_RECORDS_SNAPSHOT=${SNAP:-1}"
  "VICTORY_BVH_BUILDER=${RT:-0}"
  "VICTORY_FRAME_INTERVAL_MS=${FRAME_MS:-16.667}"
  "VICTORY_TEXTURE_BARRIERS=${TEXTURE_BARRIERS:-1}"
)

if [ -n "${EXTRA_ARGS:-}" ]; then
  # shellcheck disable=SC2206
  args+=($EXTRA_ARGS)
fi

if [ "${GAMESCOPE:-1}" != 0 ] && command -v gamescope >/dev/null 2>&1; then
  exec gamescope -w "${GW:-1920}" -h "${GH:-1080}" -W "${GWW:-1920}" -H "${GWH:-1080}" -- \
    "$ROOT/run.sh" play "${args[@]}"
fi

exec "$ROOT/run.sh" play "${args[@]}"
