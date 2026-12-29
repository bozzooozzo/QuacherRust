"""Forme di base degli arredi, in unita' di gioco (31 = 1 m), Y in alto, fronte +Z.

Ogni forma e' una `Parte` gia' srotolata (uv in unita' di gioco, divise in isole). Aggiungere piu'
volte la stessa parte spostata o specchiata riusa la stessa zona di texture.
"""
import itertools
import random
from math import acos, atan2, ceil, cos, degrees, floor, hypot, pi, radians, sin, sqrt, tan  # usati dai modelli

from mathutils import Matrix, Vector

_id = itertools.count(1)


class Faccia:
    __slots__ = ("v", "mat", "uv", "isola", "uid", "inv", "loc", "rnd", "fisso", "tinta", "normale", "primo", "campione")

    def __init__(self, v, mat):
        self.v, self.mat = list(v), mat
        self.uv = self.loc = self.tinta = self.normale = None
        self.isola = self.uid = 0
        self.inv = self.fisso = self.campione = False
        self.rnd = 0.0

    def copia(self):
        f = Faccia(self.v, self.mat)
        for k in ("uv", "isola", "uid", "inv", "loc", "rnd", "fisso", "tinta", "normale", "campione"):
            setattr(f, k, getattr(self, k))
        return f


class Parte:
    def __init__(self, V, F):
        self.V, self.F = [Vector(v) for v in V], F

    def _finita(self):
        """Isole automatiche per le facce senza uv, coordinate locali con la X lungo il lato maggiore."""
        lo = [min(v[i] for v in self.V) for i in range(3)]
        dim = [max(v[i] for v in self.V) - lo[i] for i in range(3)]
        asse = sorted(range(3), key=lambda i: -dim[i])
        rnd = random.random()
        for f in self.F:
            f.uid, f.rnd = next(_id), rnd
            f.loc = [tuple(self.V[i][a] for a in asse) for i in f.v]
        liberi = {i for i, f in enumerate(self.F) if f.uv is None}
        lati = {}
        for i in liberi:
            v = self.F[i].v
            for a, b in zip(v, v[1:] + v[:1]):
                lati.setdefault((min(a, b), max(a, b)), []).append(i)
        N = {i: self.normale(self.F[i]) for i in liberi}
        for seme in sorted(liberi, key=lambda i: -N[i][1]):
            if seme not in liberi: continue
            n0 = N[seme][0]
            isola, coda = next(_id), [seme]
            liberi.discard(seme)
            su = Vector((0, 1, 0)) if abs(n0.y) < 0.8 else Vector((0, 0, -1))
            u = su.cross(n0).normalized()
            w = n0.cross(u)
            while coda:
                i = coda.pop()
                f = self.F[i]
                f.isola, f.uv = isola, [(self.V[k].dot(u), self.V[k].dot(w)) for k in f.v]
                for a, b in zip(f.v, f.v[1:] + f.v[:1]):
                    for j in lati[(min(a, b), max(a, b))]:
                        if j in liberi and N[j][0].dot(n0) > 0.6:
                            liberi.discard(j); coda.append(j)
        return self

    def normale(self, f):
        n = Vector((0, 0, 0))
        p = [self.V[i] for i in f.v]
        for a, b in zip(p[1:], p[2:]): n += (a - p[0]).cross(b - p[0])
        l = n.length
        return (n / l if l > 1e-9 else Vector((0, 1, 0))), l / 2

    def tr(self, m):
        p = Parte([m @ v for v in self.V], [f.copia() for f in self.F])
        if m.to_3x3().determinant() < 0:
            for f in p.F:
                f.v.reverse(); f.inv = not f.inv
                f.uv = f.uv[::-1]; f.loc = f.loc[::-1]
                if f.tinta: f.tinta = f.tinta[::-1]
        for f in p.F:
            if f.normale: f.normale = [(m.to_3x3() @ Vector(n)).normalized() for n in (f.normale[::-1] if f.inv else f.normale)]
        return p

    def a(self, x=0, y=0, z=0): return self.tr(Matrix.Translation((x, y, z)))
    def rx(self, g): return self.tr(Matrix.Rotation(radians(g), 4, "X"))
    def ry(self, g): return self.tr(Matrix.Rotation(radians(g), 4, "Y"))
    def rz(self, g): return self.tr(Matrix.Rotation(radians(g), 4, "Z"))
    def sx(self): return self.tr(Matrix.Diagonal((-1, 1, 1, 1)))
    def sz(self): return self.tr(Matrix.Diagonal((1, 1, -1, 1)))

    def senza(self, *dirs):
        """Toglie le facce rivolte verso le direzioni date ('-y', '+z', ...): non si vedono mai."""
        assi = [Vector([(1 if d[0] == "+" else -1) * (k == d[1]) for k in "xyz"]) for d in dirs]
        return Parte(self.V, [f.copia() for f in self.F if all(self.normale(f)[0].dot(a) < 0.95 for a in assi)])

    def nuova(self):
        """Stessa forma ma con una zona di texture propria."""
        p, isole = Parte(self.V, [f.copia() for f in self.F]), {}
        r = random.random()
        for f in p.F: f.uid, f.isola, f.rnd = next(_id), isole.setdefault(f.isola, next(_id)), r
        return p

    def densita(self, k):
        """Piu' (o meno) texture per questa parte: tetti, fondi e pezzi in ombra ne vogliono poca."""
        p = Parte(self.V, [f.copia() for f in self.F])
        for f in p.F: f.uv = [(u * k, v * k) for u, v in f.uv]
        return p

    def deforma(self, fn):
        return Parte([fn(v.copy()) for v in self.V], [f.copia() for f in self.F])

    def __add__(self, o):
        k, p = len(self.V), Parte(self.V, [f.copia() for f in self.F])
        p.V += [v.copy() for v in o.V]
        for f in o.F:
            f = f.copia(); f.v = [i + k for i in f.v]; p.F.append(f)
        return p


def somma(*parti):
    p = parti[0]
    for q in parti[1:]: p = p + q
    return p


def box(w, h, d, mat, b=0.0):
    """Scatola centrata in x/z con la base a y=0; b = smusso."""
    x, z = w / 2, d / 2
    if b <= 0:
        V = [(sx * x, h * sy, sz * z) for sx in (-1, 1) for sy in (0, 1) for sz in (-1, 1)]
        F = [(1, 5, 7, 3), (4, 0, 2, 6), (5, 4, 6, 7), (0, 1, 3, 2), (3, 7, 6, 2), (0, 4, 5, 1)]
        return Parte(V, [Faccia(f, mat) for f in F])._finita()
    b = min(b, x * .49, z * .49, h * .24)
    V, idx = [], {}
    for sx, sy, sz in itertools.product((-1, 1), repeat=3):
        c = Vector((sx * x, h / 2 + sy * h / 2, sz * z))
        for k in range(3):
            q = Vector((c.x - sx * b, c.y - sy * b, c.z - sz * b)); q[k] = c[k]
            idx[(sx, sy, sz, k)] = len(V); V.append(q)
    F = []
    mid = Vector((0, h / 2, 0))
    def faccia(ids):
        p = [V[i] for i in ids]
        c = sum(p, Vector()) / len(p) - mid
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(c) < 0: ids = ids[::-1]
        F.append(Faccia(ids, mat))
    for k in range(3):
        i, j = [a for a in range(3) if a != k]
        for s in (-1, 1):
            ids = []
            for a, c in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                g = [0, 0, 0]; g[k], g[i], g[j] = s, a, c
                ids.append(idx[(*g, k)])
            faccia(ids)
        for a, c in itertools.product((-1, 1), repeat=2):  # spigoli lungo k
            g0, g1 = [0, 0, 0], [0, 0, 0]
            g0[i] = g1[i] = a; g0[j] = g1[j] = c; g0[k], g1[k] = -1, 1
            faccia([idx[(*g0, i)], idx[(*g1, i)], idx[(*g1, j)], idx[(*g0, j)]])
    for g in itertools.product((-1, 1), repeat=3): faccia([idx[(*g, 0)], idx[(*g, 1)], idx[(*g, 2)]])
    return Parte(V, F)._finita()


def tornio(prof, n, mat, giro=0.0):
    """Solido di rotazione attorno a Y. prof = [(raggio, y)...] dal basso (esterno) verso l'alto."""
    V, anelli = [], []
    for r, y in prof:
        if r <= 1e-6: anelli.append([len(V)]); V.append((0, y, 0)); continue
        anelli.append(list(range(len(V), len(V) + n)))
        V += [(r * sin(giro + 2 * pi * k / n), y, r * cos(giro + 2 * pi * k / n)) for k in range(n)]
    F, isola, prima, lungo = [], None, None, 0.0
    for s in range(len(prof) - 1):
        (r0, y0), (r1, y1) = prof[s], prof[s + 1]
        a, b, seg = anelli[s], anelli[s + 1], hypot(r1 - r0, y1 - y0)
        piatto = abs(y1 - y0) < abs(r1 - r0) * .45
        ang = atan2(y1 - y0, r1 - r0)
        m = mat[s] if isinstance(mat, list) else mat
        if piatto or prima is None or prima[1] or abs(ang - prima[0]) > radians(80):
            isola, lungo = next(_id), 0.0
        prima = (ang, piatto)
        rm = max(r0, r1)
        for k in range(n):
            j = (k + 1) % n
            g0, g1 = giro + 2 * pi * k / n, giro + 2 * pi * (k + 1) / n
            if piatto: q = [(a[k], r0, g0), (a[j], r0, g1), (b[j], r1, g1), (b[k], r1, g0)] if len(a) > 1 and len(b) > 1 else \
                [(a[0], 0, 0), (b[j], r1, g1), (b[k], r1, g0)] if len(a) == 1 else [(a[k], r0, g0), (a[j], r0, g1), (b[0], 0, 0)]
            else: q = [(a[k], 0, k), (a[j], 0, k + 1), (b[j], 1, k + 1), (b[k], 1, k)] if len(a) > 1 and len(b) > 1 else \
                [(a[0], 0, k + .5), (b[j], 1, k + 1), (b[k], 1, k)] if len(a) == 1 else [(a[k], 0, k), (a[j], 0, k + 1), (b[0], 1, k + .5)]
            f = Faccia([i for i, _, _ in q], m)
            f.isola = isola
            f.uv = [(r * sin(g), r * cos(g)) for _, r, g in q] if piatto else [(2 * pi * rm * g / n, lungo + t * seg) for _, t, g in q]
            F.append(f)
        lungo += seg
    p = Parte(V, F)._finita()
    alto = max(y for _, y in prof) - min(y for _, y in prof) > 2 * max(r for r, _ in prof)
    for f in p.F:  # coordinate locali: x lungo l'asse
        f.loc = [(p.V[i].y, p.V[i].x, p.V[i].z) if alto else (p.V[i].x, p.V[i].y, p.V[i].z) for i in f.v]
    return p


def cil(r, h, n, mat, b=0.0, sotto=False, sopra=True):
    prof = ([(0, 0)] if sotto else []) + ([(r - b, 0), (r, b)] if b and sotto else [(r, 0)])
    prof += ([(r, h - b), (r - b, h)] if b else [(r, h)]) + ([(0, h)] if sopra else [])
    return tornio(prof, n, mat)


def tubo(punti, r, n, mat, tappi=True, chiuso=False):
    """Tubo lungo una spezzata; r puo' essere una lista."""
    P = [Vector(p) for p in punti]
    m = len(P)
    R = r if isinstance(r, (list, tuple)) else [r] * m
    T = []
    for i in range(m):
        a = P[i - 1] if i or chiuso else None
        b = P[(i + 1) % m] if i < m - 1 or chiuso else None
        t = ((P[i] - a).normalized() if a is not None else Vector()) + ((b - P[i]).normalized() if b is not None else Vector())
        T.append(t.normalized())
    u = T[0].orthogonal().normalized() if abs(T[0].y) > .9 else Vector((0, 1, 0)).cross(T[0]).normalized()
    V, lung = [], [0.0]
    for i in range(m):
        if i:
            u = (u - T[i] * u.dot(T[i])).normalized(); lung.append(lung[-1] + (P[i] - P[i - 1]).length)
        w = T[i].cross(u)
        # agli angoli il raggio si allarga, per tenere costante la sezione
        allarga = 1.0
        if 0 < i < m - 1 or chiuso: allarga = 1 / max(.5, T[i].dot((P[i] - P[i - 1]).normalized()))
        V += [P[i] + (u * cos(2 * pi * k / n) + w * sin(2 * pi * k / n)) * R[i] * sqrt(allarga) for k in range(n)]
    F, isola, C = [], next(_id), 2 * pi * max(R)
    giri = m if chiuso else m - 1
    if chiuso: lung.append(lung[-1] + (P[0] - P[-1]).length)
    for i in range(giri):
        for k in range(n):
            j, o = (k + 1) % n, ((i + 1) % m) * n
            f = Faccia([i * n + k, i * n + j, o + j, o + k], mat)
            f.isola, f.uv = isola, [(lung[i], C * k / n), (lung[i], C * (k + 1) / n), (lung[i + 1], C * (k + 1) / n), (lung[i + 1], C * k / n)]
            F.append(f)
    if tappi and not chiuso:
        F += [Faccia(range(n - 1, -1, -1), mat), Faccia(range((m - 1) * n, m * n), mat)]
    p = Parte(V, F)._finita()
    for f in p.F[:giri * n]: f.loc = [(a, b, 0) for a, b in f.uv]
    return p


def prisma(poli, prof, mat, b=0.0, matb=None):
    """Poligono (x, y) antiorario estruso lungo Z, centrato; b = smusso dei due bordi."""
    n = len(poli)
    area = sum(poli[i][0] * poli[(i + 1) % n][1] - poli[(i + 1) % n][0] * poli[i][1] for i in range(n))
    if area < 0: poli = poli[::-1]
    P = [Vector((*p, 0)) for p in poli]
    dentro = []
    for i in range(n):
        e0, e1 = (P[i] - P[i - 1]).normalized(), (P[(i + 1) % n] - P[i]).normalized()
        n0, n1 = Vector((-e0.y, e0.x, 0)), Vector((-e1.y, e1.x, 0))
        m = (n0 + n1).normalized()
        dentro.append(P[i] + m * (b / max(.4, m.dot(n0))))
    z = prof / 2
    livelli = [[(p.x, p.y, -z) for p in dentro], [(p.x, p.y, -z + b) for p in P], [(p.x, p.y, z - b) for p in P], [(p.x, p.y, z) for p in dentro]] if b else \
        [[(p.x, p.y, -z) for p in P], [(p.x, p.y, z) for p in P]]
    V = [v for l in livelli for v in l]
    F = []
    for l in range(len(livelli) - 1):
        for i in range(n): F.append(Faccia([l * n + i, l * n + (i + 1) % n, (l + 1) * n + (i + 1) % n, (l + 1) * n + i], matb or mat))
    k = (len(livelli) - 1) * n
    F += [Faccia(range(n - 1, -1, -1), mat), Faccia(range(k, k + n), mat)]
    return Parte(V, F)._finita()


def superficie(punti, mat, doppia=False, spess=0.0):
    """Griglia di punti [riga][colonna]; la faccia vista ha righe verso l'alto e colonne verso destra."""
    R, C = len(punti), len(punti[0])
    V = [p for r in punti for p in r]
    m = (lambda i, j: mat(i, j)) if callable(mat) else (lambda i, j: mat)
    lu = [0.0]
    for j in range(1, C): lu.append(lu[-1] + max((Vector(punti[i][j]) - Vector(punti[i][j - 1])).length for i in range(R)))
    lv = [0.0]
    for i in range(1, R): lv.append(lv[-1] + max((Vector(punti[i][j]) - Vector(punti[i - 1][j])).length for j in range(C)))
    F, isola = [], next(_id)
    for i in range(R - 1):
        for j in range(C - 1):
            q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            ids = [a * C + b for a, b in q]
            u = [Vector(V[x]) for x in ids]
            tieni = [k for k in range(4) if (u[k] - u[k - 1]).length > 1e-5]
            if len(tieni) < 3 or m(i, j) is None: continue
            f = Faccia([ids[k] for k in tieni], m(i, j))
            f.isola, f.uv = isola, [(lu[q[k][1]], lv[q[k][0]]) for k in tieni]
            F.append(f)
    p = Parte(V, F)._finita()
    if doppia:
        q = Parte([v - Vector((0, spess, 0)) for v in p.V], [f.copia() for f in p.F])
        for f in q.F: f.v.reverse(); f.uv = f.uv[::-1]; f.loc = f.loc[::-1]; f.inv = True
        p = p + q
    return p


def carta(punti, uv, mat, tinta=(1, 1, 1), centro=None, doppia=True):
    """Quadrilatero con uv fisse (fogliame, rete): non viene cotto. centro = normali sferiche da li'."""
    V = [Vector(p) for p in punti]
    f = Faccia(range(len(V)), mat)
    f.fisso, f.uv, f.uid, f.loc = True, list(uv), next(_id), [(0, 0, 0)] * len(V)
    f.tinta = [tinta] * len(V) if not isinstance(tinta, list) else tinta
    if centro is not None: f.normale = [(v - Vector(centro)).normalized() for v in V]
    p = Parte(V, [f])
    if doppia:
        g = f.copia(); g.v = f.v[::-1]; g.uv = f.uv[::-1]; g.tinta = f.tinta[::-1]
        g.normale = f.normale[::-1] if f.normale else None
        p.F.append(g)
    return p


def rettangolo(w, h, r=0.0, n=3, x=0.0, y=0.0):
    """Contorno (x, y) di un rettangolo con angoli arrotondati, centrato in x, base a y."""
    if r <= 0: return [(x - w / 2, y), (x + w / 2, y), (x + w / 2, y + h), (x - w / 2, y + h)]
    out = []
    for cx, cy, g in ((w / 2 - r, r, -90), (w / 2 - r, h - r, 0), (-w / 2 + r, h - r, 90), (-w / 2 + r, r, 180)):
        for k in range(n + 1): out.append((x + cx + r * cos(radians(g + 90 * k / n)), y + cy + r * sin(radians(g + 90 * k / n))))
    return out
