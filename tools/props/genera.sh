#!/bin/sh
# Rifa' gli arredi: disegni (Python), modelli e cottura (Blender), compressione. Opzioni in genera.py.
set -e
qui=$(dirname "$0"); fuori=$qui/../../assets/gfx/props
export QUACHER_TMP="${QUACHER_TMP:-/tmp/quacher_props}"
mkdir -p "$QUACHER_TMP" "$fuori"; rm -f "$QUACHER_TMP"/*.png
python3 "$qui/disegni.py" "$QUACHER_TMP" "$fuori"
blender -b --python-exit-code 1 -P "$qui/genera.py" -- "$@"
python3 "$qui/disegni.py" "$QUACHER_TMP" "$fuori" comprimi
python3 "$qui/ripara_tende.py"
