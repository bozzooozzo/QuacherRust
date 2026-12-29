#!/bin/sh
# Icone e scritta del gioco: da tools/ui/icone/*.svg e dal carattere dei titoli ad assets/gfx/ui/*.png.
cd "$(dirname "$0")" && out=../../assets/gfx/ui && mkdir -p $out
python3 scritta.py > icone/scritta.svg
for f in icone/*.svg; do
    n=$(basename "$f" .svg); h=128; [ "$n" = scritta ] && h=256
    rsvg-convert -h $h "$f" -o "$out/$n.png"
done
