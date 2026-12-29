#!/usr/bin/env python3
"""Genera le mappe di assets/maps. Uso: genera.py [--piante cartella] [nome...]"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import controlla, kit

DEST = Path(__file__).resolve().parents[2] / 'assets/maps'


def main():
    arg, cartella = sys.argv[1:], None
    if '--piante' in arg:
        i = arg.index('--piante')
        cartella = arg[i + 1]
        Path(cartella).mkdir(parents=True, exist_ok=True)
        del arg[i:i + 2]
    mappe = {}
    for f in sorted(Path(__file__).parent.glob('mappe_*.py')):
        mappe.update(__import__(f.stem).MAPPE)
    male = 0
    for nome, funzione in mappe.items():
        if arg and nome not in arg:
            continue
        if (Path(__file__).parent / 'originali' / f'{nome}.map').exists():
            print(f'{nome:24} modificata con l\'editor: non la tocco')
            continue
        m = funzione()
        problemi, celle = controlla.verifica(m, cartella)
        t = kit.testo(m)
        solidi = sum(e[0] in kit.SOLIDI for e in m.el)
        righe = t.count(';') + 1
        print(f'{nome:24} {len(t):6} byte {righe:4} righe {len(m.el):4} elementi {solidi:4} solidi {celle:6} celle')
        if len(t) > 40000 or righe > 1500 or len(m.el) > 1500:
            problemi.insert(0, 'TROPPO GRANDE')
        for p in problemi[:12]:
            print('   -', p)
        male += bool(problemi)
        (DEST / f'{nome}.map').write_text(t + '\n')
    sys.exit(male > 0)


main()
