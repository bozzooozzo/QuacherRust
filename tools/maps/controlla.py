"""Controlli e piante delle mappe: facce sovrapposte, spawn incastrati, percorribilita', linee di vista, PNG dall'alto."""
import math
import re
from collections import deque
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
from kit import SOLIDI

ALTO, MEZZO, GRADINO, SALTO, OCCHI = 1.75, .5, .5626, 1.36, 1.47
PASSO = .5


def _ingombri():
    """Scatole di collisione degli arredi, lette dalla tabella BOXES di src/props.rs (li' in unita' di gioco)."""
    rust = (Path(__file__).resolve().parents[2] / 'src/props.rs').read_text()
    tabella = re.sub(r'//.*', '', rust[rust.index('const BOXES'):rust.index('pub fn boxes')])
    out = {}
    for nome, corpo in re.findall(r'\("(\w+)", &\[(.*?)\]\)', tabella.replace('\n', ' ')):
        out[nome] = [tuple(float(v) / 32 for v in b.split(',')) for b in re.findall(r'\[([^\[\]]+)\]', corpo + ']')]
    return out


ARREDI = _ingombri()

COLORI = [0xb0b0b0, 0x9a9a96, 0x7d7a72, 0xd6c29a, 0xe6e2d8, 0x8fb0c4, 0x9db592, 0x9a4f3c, 0xc9a873, 0x8d8a82, 0x3d3e41, 0x86827a, 0xc9d0cf,
          0xe4e0da, 0x9c7a52, 0xb08a58, 0x2f5d8c, 0x9c3a2c, 0x80503a, 0x9aa3a8, 0x6f7678, 0x4a4f55, 0xd9b230, 0x6e5238, 0xd8bf8a, 0x8c867c,
          0x5c7d3a, 0xeef2f6, 0xb4d8e6, 0x6a655e, 0xa85a3a, 0x5a6478, 0xdcd8d0, 0xeeeeea, 0x9fc6d2, 0x5b3e28, 0x2b2b2b]


def scatole(m):
    """(x0, y0, z0, x1, y1, z1, tipo, materiale) di tutti gli elementi; gli arredi come tipo 'p'."""
    out = []
    for tipo, nome, n in m.el:
        if tipo in SOLIDI + 'cd':
            x, y, z, w, h, d = n[:6]
            out.append((x, y, z, x + w, y + h, z + d, tipo, int(n[6]) if len(n) > 6 else 0))
        elif tipo == 'p' and nome in ARREDI:
            for (ax, ay, az, bx, by, bz) in ARREDI[nome]:
                a = -math.radians(n[3])
                q = [(x * math.cos(a) + z * math.sin(a), -x * math.sin(a) + z * math.cos(a)) for x in (ax, bx) for z in (az, bz)]
                out.append((n[0] + min(i[0] for i in q), n[1] + ay, n[2] + min(i[1] for i in q),
                            n[0] + max(i[0] for i in q), n[1] + by, n[2] + max(i[1] for i in q), 'p', 0))
    return out


def quota(b, x, z):
    """Altezza della cima di b sotto la sagoma del giocatore centrata in (x, z)."""
    x0, y0, z0, x1, y1, z1, t, _ = b
    f = {'r': (z1 - z + MEZZO) / (z1 - z0), 'R': (z + MEZZO - z0) / (z1 - z0), 'q': (x1 - x + MEZZO) / (x1 - x0), 'Q': (x + MEZZO - x0) / (x1 - x0)}.get(t, 1)
    return y0 + (y1 - y0) * min(1, max(0, f))


def colonne(m, lato):
    """Per ogni cella della griglia: lista di (quota calpestabile, soffitto libero sopra)."""
    n = int(2 * lato / PASSO)
    celle = [[] for _ in range(n * n)]
    for b in scatole(m):
        if b[6] == 'd':
            continue
        i0, i1 = [max(0, min(n, math.ceil((v + lato) / PASSO - .5))) for v in (b[0] - MEZZO + .01, b[3] + MEZZO - .01)]
        j0, j1 = [max(0, min(n, math.ceil((v + lato) / PASSO - .5))) for v in (b[2] - MEZZO + .01, b[5] + MEZZO - .01)]
        ripida = b[6] in 'rqRQ' and (b[4] - b[1]) / ((b[5] - b[2]) if b[6] in 'rR' else (b[3] - b[0])) > .88
        for j in range(j0, j1):
            for i in range(i0, i1):
                top = quota(b, (i + .5) * PASSO - lato, (j + .5) * PASSO - lato) if b[6] in 'rqRQ' else b[4]
                celle[j * n + i].append((b[1] - ALTO, top, ripida))
    out = []
    for l in celle:
        l.sort()
        nodi = set()
        for (_, top, ripida) in l:
            if not ripida and not any(a + .005 < top < b - .005 for a, b, _ in l):
                nodi.add((round(top, 3), min((a for a, b, _ in l if b > top + .005 and a >= top - .006), default=999)))
        out.append(sorted(nodi))
    return n, out


def percorsi(m, spawn, lato=56):
    n, col = colonne(m, lato)
    def nodo(x, z, y):
        i, j = int((x + lato) / PASSO), int((z + lato) / PASSO)
        l = [(abs(h - y), (j * n + i, k)) for k, (h, _) in enumerate(col[j * n + i])]
        return min(l)[1] if l and min(l)[0] < 1.0 else None
    archi = {}
    for f in [e[2] for e in m.el if e[0] == 'j']:
        a, b = nodo(f[0], f[2], f[1]), nodo(f[3], f[5], f[4])
        if a and b:
            archi.setdefault(a, []).append(b)
    def vicini(c, k):
        h, tetto = col[c][k]
        for d in ((1, -1, n, -n)):
            if (d == 1 and c % n == n - 1) or (d == -1 and c % n == 0):
                continue
            v = c + d
            if 0 <= v < n * n:
                for q, (h2, t2) in enumerate(col[v]):
                    if h2 <= h + SALTO and h2 <= tetto + .01 and h <= t2 + .01:
                        yield (v, q)
        yield from archi.get((c, k), ())
    def visita(inizio, vic):
        visti, coda = {inizio}, deque([inizio])
        while coda:
            for v in vic(*coda.popleft()):
                if v not in visti:
                    visti.add(v)
                    coda.append(v)
        return visti
    nodi = [nodo(x, z, y) for x, y, z in spawn]
    if nodi[0] is None:
        return n, col, nodi, set(), set()
    avanti = visita(nodi[0], vicini)
    inverso = {}
    for a in avanti:
        for b in vicini(*a):
            inverso.setdefault(b, []).append(a)
    indietro = visita(nodi[0], lambda c, k: inverso.get((c, k), ()))
    return n, col, nodi, avanti, indietro


def vede(a, b, box):
    """Vero se nessuna scatola taglia il segmento a-b."""
    a, d = np.array(a), np.array(b) - np.array(a)
    d = np.where(abs(d) < 1e-9, 1e-9, d)
    t0, t1 = (box[:, :3] - a) / d, (box[:, 3:] - a) / d
    return not ((np.minimum(t0, t1).max(1) < np.minimum(np.maximum(t0, t1).min(1), 1)) & (np.maximum(t0, t1).min(1) > 0)).any()


def visti_da(a, punti, box):
    """Per ogni punto: vero se il segmento da a e' libero."""
    d = punti - a
    d = np.where(abs(d) < 1e-9, 1e-9, d)
    t0, t1 = (box[None, :, :3] - a) / d[:, None], (box[None, :, 3:] - a) / d[:, None]
    dentro, fuori = np.minimum(t0, t1).max(2), np.maximum(t0, t1).min(2)
    return ~((dentro < np.minimum(fuori, 1)) & (fuori > 0)).any(1)


def metti_spawn(m, lato=56):
    """Sceglie m.auto spawn lontani, su pavimento aperto e mai a vista tra loro."""
    seme = next(n for t, _, n in m.el if t in 'ham')
    n, col, _, avanti, indietro = percorsi(m, [tuple(seme[:3])])
    buone = avanti & indietro
    alt = {}
    for c, k in buone:
        alt.setdefault(c, []).append((col[c][k][0], col[c][k][1]))
    cand = []
    for c, k in sorted(buone):
        i, j, (h, tetto) = c % n, c // n, col[c][k]
        if i % 3 or j % 3 or h > m.spawn_alto or tetto - h < .3:
            continue
        if all(any(abs(h2 - h) < .02 for h2, _ in alt.get(c + di + dj * n, ())) for di in (-2, 0, 2) for dj in (-2, 0, 2)):
            cand.append(((i + .5) * PASSO - lato, h, (j + .5) * PASSO - lato))
    cand = np.array(cand)
    occhi = cand + [0, OCCHI, 0]
    box = np.array([b[:6] for b in scatole(m) if b[6] in 'bc'])  # gli arredi non contano come riparo
    memo, meglio = {}, None
    ordine = np.argsort(-np.abs(cand[:, [0, 2]]).sum(1))
    for primo in ordine[np.linspace(0, len(ordine) // 2, 12).astype(int)]:
        scelti, libero, dist = [], np.ones(len(cand), bool), np.full(len(cand), 200.)
        k = primo
        while True:
            scelti.append(k)
            if k not in memo:
                memo[k] = visti_da(occhi[k], occhi, box)
            libero &= ~memo[k]
            dist = np.minimum(dist, np.hypot(*(cand[:, [0, 2]] - cand[k, [0, 2]]).T))
            if len(scelti) == m.auto or not (libero & (dist > 6)).any():
                break
            k = np.where(libero, dist, -1).argmax()
        voto = (len(scelti), min(np.hypot(*(cand[a, [0, 2]] - cand[b, [0, 2]])) for a in scelti for b in scelti if a != b) if len(scelti) > 1 else 0)
        if meglio is None or voto > meglio[0]:
            meglio = (voto, scelti)
    for k in meglio[1]:
        m.s((cand[k][0], cand[k][2], cand[k][1]))
    return meglio[0]


def complanari(m):
    """Coppie di facce visibili sovrapposte sullo stesso piano e rivolte dalla stessa parte."""
    vis = [b for b in scatole(m) if b[6] in SOLIDI + 'd']
    a = np.array([b[:6] for b in vis])
    out = []
    # facce verticali inesistenti o oblique delle rampe: (asse, massimo?)
    assenti = {'r': {(1, 1), (2, 1)}, 'R': {(1, 1), (2, 0)}, 'q': {(1, 1), (0, 1)}, 'Q': {(1, 1), (0, 0)}}
    for asse in range(3):
        u, v = [k for k in range(3) if k != asse]
        for mx in (0, 1):
            f = a[:, asse + 3 * mx]
            ordine = np.argsort(f)
            for p, i in enumerate(ordine):
                for j in ordine[p + 1:]:
                    if f[j] - f[i] > .008:
                        break
                    if (asse == 1 and mx == 0 and f[i] <= 0) or (asse != 1 and abs(f[i]) >= 55):
                        continue
                    if any((asse, mx) in assenti.get(vis[k][6], ()) for k in (i, j)):
                        continue
                    o = [min(a[i, k + 3], a[j, k + 3]) - max(a[i, k], a[j, k]) for k in (u, v)]
                    if vis[i][7] == vis[j][7] and o[0] * o[1] < .3:
                        continue  # stesso materiale: la trama segue le coordinate del mondo, non si vede
                    if min(o) > .011 and o[0] * o[1] > .003:
                        lo = [max(a[i, k], a[j, k]) for k in (u, v)]
                        hi = [min(a[i, k + 3], a[j, k + 3]) for k in (u, v)]
                        # nascosta se un terzo blocco copre tutta la zona davanti alla faccia
                        fuori = f[i] + (.004 if mx else -.004)
                        coperta = any(k not in (i, j) and vis[k][6] in 'bd' and a[k, asse] <= fuori <= a[k, asse + 3]
                                      and all(a[k, w] <= lo[q] + .01 and a[k, w + 3] >= hi[q] - .01 for q, w in enumerate((u, v))) for k in range(len(vis)))
                        if not coperta:
                            out.append(('xyz'[asse] + '-+'[mx], round(float(f[i]), 2), vis[i], vis[j]))
    return out


def verifica(m, cartella=None, dettagli=True):
    testo_problemi = []
    if m.auto:
        voto = metti_spawn(m)
        if voto[0] < 8: testo_problemi.append(f'solo {voto[0]} spawn')
    spawn = [(n[0], n[1] if len(n) == 3 else 0, n[2] if len(n) == 3 else n[1]) for t, _, n in m.el if t in 'sTD']
    ogg = [(t, n) for t, _, n in m.el if t in 'ham']
    n, col, nodi, avanti, indietro = percorsi(m, spawn or [(0, 0, -20)])
    if m.speciale:
        testo_problemi = [f'complanari {c}' for c in complanari(m)]
        if cartella: pianta(m, cartella, n, col, avanti, spawn, ogg)
        return testo_problemi, len(avanti)
    for q, k in zip(spawn, nodi):
        if k is None: testo_problemi.append(f'spawn incastrato o nel vuoto {q}')
        elif k not in avanti or k not in indietro: testo_problemi.append(f'spawn scollegato {q}')
    for t, q in ogg:
        i, j = int((q[0] + 56) / PASSO), int((q[2] + 56) / PASSO)
        if not any((j * n + i, k) in avanti and abs(h - q[1]) < .7 for k, (h, _) in enumerate(col[j * n + i])):
            testo_problemi.append(f'oggetto {t} irraggiungibile {q}')
    box = np.array([b[:6] for b in scatole(m) if b[6] in 'bc'])
    soli = [(n[0], n[1] if len(n) == 3 else 0, n[2] if len(n) == 3 else n[1]) for t, _, n in m.el if t == 's']
    for i, a in enumerate(soli if not m.squadre else ()):  # le squadre partono insieme
        for b in soli[i + 1:]:
            if vede((a[0], a[1] + OCCHI, a[2]), (b[0], b[1] + OCCHI, b[2]), box):
                testo_problemi.append(f'spawn a vista {a} {b}')
    trappole = avanti - indietro
    for c in complanari(m):
        testo_problemi.append(f'complanari {c}')
    if trappole:
        c, k = min(trappole)
        testo_problemi.append(f'{len(trappole)} celle senza ritorno, es. x {(c % n + .5) * PASSO - 56} z {(c // n + .5) * PASSO - 56} y {col[c][k][0]}')
    if cartella:
        pianta(m, cartella, n, col, avanti, spawn, ogg)
    return testo_problemi, len(avanti)


def pianta(m, cartella, n, col, avanti, spawn, ogg, scala=8, lato=56):
    w = int(2 * lato * scala)
    img = Image.new('RGB', (w * 2, w), (20, 24, 30))
    d = ImageDraw.Draw(img)
    def r(x0, z0, x1, z1, dx=0):
        return [dx + (x0 + lato) * scala, (z0 + lato) * scala, dx + max(x0 + .13, x1) * scala + lato * scala - 1, max(z0 + .13, z1) * scala + lato * scala - 1]
    for b in sorted((b for b in scatole(m) if b[6] != 'c'), key=lambda b: b[4]):
        k = .55 + .45 * min(1, max(0, b[4]) / 9)
        c = COLORI[b[7]] if b[6] != 'p' else 0x40c060
        c = tuple(int((c >> s & 255) * k) for s in (16, 8, 0))
        if b[3] - b[0] > 0 and b[5] - b[2] > 0:
            q = r(b[0], b[2], b[3], b[5])
            if q[2] >= q[0] and q[3] >= q[1]:
                d.rectangle(q, fill=c, outline=tuple(int(v * .6) for v in c) if min(q[2] - q[0], q[3] - q[1]) > 4 else None)
    for t, nome, q in m.el:
        if t == 'p' and nome not in ARREDI:
            x, z = (q[0] + lato) * scala, (q[2] + lato) * scala
            a = math.radians(q[3])
            d.ellipse([x - 3, z - 3, x + 3, z + 3], fill=(64, 200, 100))
            d.line([x, z, x - math.sin(a) * 9, z + math.cos(a) * 9], fill=(64, 255, 120))
    # a destra: pareti tagliate a 1,3 dal terreno e celle raggiungibili, colorate per quota
    for (c, k) in sorted(avanti, key=lambda q: col[q[0]][q[1]][0]):
        x, z, h = c % n, c // n, col[c][k][0]
        t = min(1, max(0, h) / 8)
        d.rectangle([w + x * 4, z * 4, w + x * 4 + 3, z * 4 + 3], fill=(int(50 + 200 * t), int(90 + 60 * math.sin(t * 6)), int(170 - 130 * t)))
    for b in scatole(m):
        if b[6] in 'bp' and b[1] < 1.3 < b[4]:
            d.rectangle(r(b[0], b[2], b[3], b[5], w), fill=(10, 10, 12) if b[6] == 'b' else (30, 110, 50))
    for ox in (0, w):
        for k in range(-50, 51, 10):
            d.text((ox + (k + lato) * scala, 2), str(k), fill=(255, 255, 0)); d.text((ox + 2, (k + lato) * scala), str(k), fill=(255, 255, 0))
        for x, y, z in spawn:
            q = [ox + (x + lato) * scala, (z + lato) * scala]
            d.ellipse([q[0] - 6, q[1] - 6, q[0] + 6, q[1] + 6], fill=(255, 40, 40), outline=(255, 255, 255))
        for t, q in ogg:
            x, z = ox + (q[0] + lato) * scala, (q[2] + lato) * scala
            d.rectangle([x - 4, z - 4, x + 4, z + 4], fill={'h': (60, 255, 60), 'a': (60, 160, 255), 'm': (255, 170, 0)}[t], outline=(0, 0, 0))
    for k, q in enumerate(q for t, _, q in m.el if t == 'S'):
        for ox in (0, w):
            d.rectangle([ox + (q[0] + lato) * scala, (q[2] + lato) * scala, ox + (q[0] + q[3] + lato) * scala, (q[2] + q[5] + lato) * scala], outline=(255, 220, 0), width=3)
            d.text((ox + (q[0] + lato) * scala + 6, (q[2] + lato) * scala + 6), f'{chr(65 + k)} y{q[1]}', fill=(255, 220, 0))
    for t, x, z in m.zone:
        d.text(((x + lato) * scala, (z + lato) * scala), t, fill=(255, 255, 255), stroke_width=2, stroke_fill=(0, 0, 0))
    img.save(f'{cartella}/{m.nome}.png')
