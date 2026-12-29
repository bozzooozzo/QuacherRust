"""Stacca il caricatore dai modelli delle armi CQB, per poterlo muovere nella ricarica.
Uso: python3 tools/weapons/caricatori.py   (dopo cuoci.py; rifarlo due volte non fa danni)
Scrive <arma>.obj senza caricatore e <arma>_caricatore.obj, con la stessa texture."""
import collections, pathlib
CARTELLA = pathlib.Path(__file__).resolve().parents[2] / 'assets/gfx/weapons'
CM = .31
# pezzi staccati che fanno parte del caricatore: (y minimo sotto, z minimo sopra), in cm
SCELTA = {'m4': (-3, 7), 'mp5k': (-12, 7), 'cecchino': (-2.4, 4.5)}

for nome, (sotto, avanti) in SCELTA.items():
    f = CARTELLA / f'{nome}.obj'
    righe = f.read_text().splitlines()
    dati = {k: [r for r in righe if r.split(' ')[0] == k] for k in ('v', 'vt', 'vn')}
    pos = [tuple(round(float(c), 3) for c in r.split()[1:4]) for r in dati['v']]
    facce, mat = [], None
    for r in righe:
        if r.startswith('usemtl'): mat = r
        elif r.startswith('f '): facce.append((mat, [tuple(int(i) if i else 0 for i in p.split('/')) for p in r.split()[1:]]))
    padre = {p: p for p in pos}
    def trova(a):
        while padre[a] != a: padre[a] = padre[padre[a]]; a = padre[a]
        return a
    for _, c in facce:
        for q in c[1:]: padre[trova(pos[q[0] - 1])] = trova(pos[c[0][0] - 1])
    pezzi = collections.defaultdict(list)
    for i, (_, c) in enumerate(facce): pezzi[trova(pos[c[0][0] - 1])].append(i)
    presi = set()
    for l in pezzi.values():
        ps = [pos[q[0] - 1] for i in l for q in facce[i][1]]
        if min(p[1] for p in ps) / CM < sotto and min(p[2] for p in ps) / CM > avanti: presi |= set(l)
    if not presi: print(nome, 'gia\' separato'); continue
    def scrivi(dest, scelte):
        out, mappe, ultimo, corpo = [], {'v': {}, 'vt': {}, 'vn': {}}, None, []
        for i in scelte:
            m, c = facce[i]
            if m != ultimo: corpo.append(m); ultimo = m
            corpo.append('f ' + ' '.join('/'.join(str(mappe[k].setdefault(q, len(mappe[k]) + 1)) if q else '' for k, q in zip(('v', 'vt', 'vn'), p)) for p in c))
        for k in ('v', 'vt', 'vn'): out += [dati[k][j - 1] for j in mappe[k]]
        dest.write_text('\n'.join(out + corpo) + '\n')
    scrivi(CARTELLA / f'{nome}_caricatore.obj', sorted(presi))
    scrivi(f, [i for i in range(len(facce)) if i not in presi])
    print(nome, len(presi), 'triangoli nel caricatore,', len(facce) - len(presi), 'nel resto')
