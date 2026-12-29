"""Gli arredi, uno per funzione. Unita' di gioco, Y in alto, fronte +Z, base (o muro) nell'origine."""
import random

import forme
from forme import *

ARREDI = {}
ALFA, RETE = "verde_alfa", "rete_alfa"


def arredo(nome, atlante, dens=1.0, muro=False):
    """dens = quanta texture prende rispetto agli altri dell'atlante; muro = si appoggia al piano z=0."""
    def reg(fn): ARREDI[nome] = (atlante, dens, muro, fn); return fn
    return reg


def specchi(p): return [p, p.sx()]
def quattro(p): return [p, p.sx(), p.sz(), p.sx().sz()]


# ---------------------------------------------------------------- casse e contenitori

@arredo("cassa", "esterni", 1.25)
def cassa():
    A, B = "legno a67c4a usura=.5 sporco=.55 grigio=.3", "legno 8f683c sporco=.6 grigio=.3 decal=cassa"
    p = [box(41, 42, 41, B).a(0, 1).senza("-y")]
    for g, l in ((0, 44), (90, 40)):  # i due fianchi stanno tra le altre due facce
        k = l / 2 - 2.5
        lung, mont, diag = box(l, 5, 2, A, .5), box(5, 34, 2, A, .5), box(5, 47 * (l + 30) / 74, 1.4, A, .4).rz(45 * l / 44)
        for lato in (0, 180):
            r = lambda q: q.ry(g + lato)
            p += [r(lung.a(0, 0, 21)), r(lung.rz(180).a(0, 44, 21)), r(mont.a(-k, 5, 21)), r(mont.rz(180).a(k, 39, 21)), r(diag.a(k - 2.9, 5.4, 20.9))]
    return p


@arredo("cassa_militare", "esterni", 1.35)
def cassa_militare():
    V, F = "legno 8a6f48 vernice=59613c usura=.42 sporco=.6 decal=militare", "vernice 34382c usura=.6 ruggine=.7 sotto=6a675f"
    p = [box(44, 17, 22, V, .5).a(0, 1).senza("-y"), box(45, 5, 23, V, .6).a(0, 18.6)]
    list_ = box(3, 24, .9, V, .3)
    for x in (-15, 15): p += [list_.a(x, 0, 11.3), list_.ry(180).a(x, 0, -11.3)]
    p += [box(4, 1, 23.4, V, .2).a(x, 23.2) for x in (-15, 15)]
    ang = box(3.2, 3.2, 3.2, F, .5)
    p += quattro(ang.a(20.7, 20.7, 10)) + quattro(ang.a(20.6, .6, 9.6))
    chiu = box(3, 6.5, .8, F, .25) + box(4, 1.6, 1.1, F, .3).a(0, 2)
    p += [chiu.a(x, 14.5, 11.5) for x in (-8, 8)]
    p += specchi(tubo([(22.4, 13, -5), (23.6, 11.5, -3.5), (24, 10.6, 0), (23.6, 11.5, 3.5), (22.4, 13, 5)], .7, 6, "stoffa a08a5e trama=2 sporco=.6"))
    p += specchi(box(1.2, 3.5, 13, V, .3).a(22.4, 12.6))
    return p


def fusto(mat, coperchio):
    r = 9.7
    prof = [(r - .2, 0), (r + .4, .3), (r + .4, 1.2), (r, 1.7), (r, 9.3), (r + .55, 10.1), (r, 10.9), (r, 18.8), (r + .55, 19.6), (r, 20.4),
            (r, 28.4), (r + .4, 28.9), (r + .4, 29.8), (r - .1, 30), (r - .5, 29.6), (r - .6, 28.8), (0, 28.8)]
    p = [tornio(prof, 18, mat)]
    p += [cil(1.5, .9, 8, coperchio, .3).a(5.5, 28.8, 1.5), cil(.9, .7, 8, coperchio, .2).a(-6, 28.8, -1)]
    return p


@arredo("barile", "esterni", 1.3)
def barile(): return fusto("vernice 2f5673 usura=.42 ruggine=.55 sporco=.6 decal=barile", "vernice b0a890 usura=.5")


@arredo("barile_ruggine", "esterni", 1.3)
def barile_ruggine(): return fusto("ruggine 7d4727 resti=8a7a3c quanto=.42 sporco=.55", "ruggine 6a3c22")


@arredo("bancale", "strada", 1.5)
def bancale():
    A = "legno b0905f sporco=.7 grigio=.6"
    p = []
    assi = [box(37, .75, w, A, .12) for w in (4.6, 3.2)]
    for i, z in enumerate((-10.2, -5.1, 0, 5.1, 10.2)): p.append(assi[i % 2].ry(180 * (i % 3 == 0)).a(0, 3.75, z))
    trav, zocc = box(4.4, .7, 25, A, .1), box(4.4, 2.4, 3.6, A, .15)
    for x in (-16.3, 0, 16.3):
        p.append(trav.a(x, 3.05))
        p += [zocc.a(x, .7, z) for z in (-10.6, 0, 10.6)]
        p.append(box(4.0, .7, 25, A, .1).a(x) if x == 0 else trav.a(x))
    return p


@arredo("container", "veicoli", 1.0)
def container():
    V, T = "vernice 2e5a80 usura=.42 ruggine=.7 sporco=.6 decal=container", "vernice 274d6e usura=.6 ruggine=.8 sporco=.7"
    N = "gomma 1a1a1b"
    L, W, H = 188.0, 75.0, 80.0
    p = []
    def lamiera(l, h, pro, passo):
        """Lamiera grecata: larghezza l lungo X, altezza h, onda verso -Z."""
        n = int(l / passo); passo = l / n
        xs = [(-l / 2, 0)]
        for i in range(n):
            x = -l / 2 + i * passo
            xs += [(x + passo * .32, 0), (x + passo * .5, -pro), (x + passo * .82, -pro), (x + passo, 0)]
        return superficie([[(x, y, z) for x, z in xs] for y in (0, h)], V)
    fianco = lamiera(L - 9, H - 12, 1.5, 9.4).ry(90).a(W / 2 - .5, 6.5, 0)
    p += [fianco, fianco.ry(180)]  # girato, non specchiato: le scritte si leggono da entrambi i lati
    p.append(lamiera(W - 9, H - 12, 1.8, 11).ry(180).a(0, 6.5, -L / 2 + 1))
    tetto = superficie([[(x, H - 1.2 - .7 * (j % 2), z) for x in (-W / 2 + 2, W / 2 - 2)] for j, z in enumerate([L / 2 - 4 - i * (L - 8) / 16 for i in range(9)])], T).densita(.7)
    p += [tetto, tetto.sz()]
    mont, basso, alto = box(5, H - 10, 5, T, .5).senza("+y", "-y"), box(3.2, 5.5, L - 10, T, .4), box(3, 4, L - 10, T, .4)
    p += quattro(mont.a(W / 2 - 2.5, 5, L / 2 - 2.5)) + specchi(basso.a(W / 2 - 1.7, 1)) + specchi(alto.a(W / 2 - 1.6, H - 4.6))
    te = box(W - 10, 5.5, 3.2, T, .4)
    p += [te.a(0, 1, L / 2 - 1.8), te.sz().a(0, 1, -L / 2 + 1.8), te.a(0, H - 6, L / 2 - 1.8), te.sz().a(0, H - 6, -L / 2 + 1.8)]
    blocco = box(6, 5.4, 7, T, .6)
    p += quattro(blocco.a(W / 2 - 3, 0, L / 2 - 3.5)) + quattro(blocco.a(W / 2 - 3, H - 5.4, L / 2 - 3.5))
    # porte con barre, maniglie e cerniere
    anta = box((W - 11) / 2, H - 13, 1.6, V, .3).senza("-z")
    p += [anta.a(-(W - 11) / 4 - .1, 6.6, L / 2 - 2.4), anta.nuova().a((W - 11) / 4 + .1, 6.6, L / 2 - 2.4)]
    sbarra = tubo([(0, 3.5, 0), (0, H - 3.5, 0)], .75, 6, "acciaio 9a9b98 zinco=.5 sporco=.6", tappi=False)
    man = box(8, 1.1, .8, "acciaio 9a9b98 zinco=.4 sporco=.6").a(-4, 0, 0)
    staffa = box(3, 2, 1.4, T)
    for x in (-24, -8, 8, 24):
        p.append(sbarra.a(x, 0, L / 2 - .2))
        p.append((man if x > 0 else man.sx()).a(x, 30 if abs(x) > 10 else 33, L / 2 + .5))
        p += [staffa.a(x, y, L / 2 - 1) for y in (10, 38, 66)]
    cern = box(3.4, 3.4, 1.5, T)
    for y in (12, 30, 48, 66): p += specchi(cern.a(W / 2 - 5.6, y, L / 2 - .9))
    p.append(box(.9, H - 13, .7, N).a(0, 6.6, L / 2 - 1.4).senza("-z", "+y", "-y"))
    return p


@arredo("cassonetto", "esterni", 1.1)
def cassonetto():
    V, C, G = "vernice 3d5a41 usura=.45 ruggine=.7 sporco=.8 decal=cassonetto", "plastica 34523a sporco=.7 ruv=.55", "gomma 1d1d1e sporco=.8"
    F = "acciaio 7e7f7c sporco=.8 zinco=.6"
    def svasa(v): t = (v.y - 6) / 30; return Vector((v.x * (.82 + .18 * t), v.y, v.z * (.78 + .22 * t)))
    p = [box(43, 30, 32, V, 1.6).a(0, 6).deforma(svasa).senza("-y")]
    p += [box(45, 2.2, 34.5, V, .5).a(0, 34.6)]
    nerv = box(1.6, 25, 1.4, V, .3)
    for x in (-13, 0, 13): p.append(nerv.a(x, 8, 15.6).deforma(svasa))
    for x in (-13, 0, 13): p.append(nerv.ry(180).a(x, 8, -15.6).deforma(svasa))
    # coperchio bombato
    R = [[(x, 36.6 + 6.4 * (1 - (abs(z) / 17) ** 2.4) * (1 - .12 * (abs(x) / 22) ** 4), z) for x in (-22.3, -20.5, -7, 7, 20.5, 22.3)] for z in (17, 15, 9, 0, -9, -15, -17)]
    p.append(superficie(R, C))
    for x in (-1, 1): p.append(superficie([[(x * 22.3, 36.4, -x * z) for z in (-17, -9, 0, 9, 17)], [(x * 22.3, 36.6 + 6.4 * (1 - (abs(z) / 17) ** 2.4) * .88, -x * z) for z in (-17, -9, 0, 9, 17)]], C))
    p.append(box(16, 1.4, 1.6, C, .3).a(0, 37, 17.2))
    p += [tubo([(x * 21, 30, 3), (x * 25, 30, 3)], 1.5, 8, F) for x in (-1, 1)]
    p += [box(2, 5, 7, F, .4).a(x * 21, 27.5, 3) for x in (-1, 1)]
    ruota = cil(3.1, 2, 10, G, .5, sotto=True).rz(90).a(1, 3.1)
    forca = box(2.8, 3.5, 3.4, F, .3).a(0, 3.6)
    for x, z in ((14, 10), (-14, 10), (14, -10), (-14, -10)): p += [ruota.a(x, 0, z), forca.a(x, 0, z)]
    return p


@arredo("bidone", "esterni", 1.3)
def bidone():
    P, G = "plastica 343a40 sporco=.75 ruv=.52 decal=bidone", "gomma 1b1b1c sporco=.8"
    def svasa(v): t = (v.y - 3) / 27; return Vector((v.x * (.8 + .2 * t), v.y, v.z * (.76 + .24 * t) - (1 - t) * 1.2))
    p = [box(17.5, 27, 19, P, 1.3).a(0, 3).deforma(svasa).senza("-y"), box(18.8, 1.8, 20.6, P, .5).a(0, 28.6)]
    co = [[(x, 30.6 + (2.6 - .010 * (z + 1) ** 2) * (1 if abs(x) < 9 else .35), z) for x in (-9.7, -8.2, 8.2, 9.7)] for z in (11.5, 10.6, 3, -5, -10)]
    p.append(superficie(co, P))
    p.append(superficie([[(x, 30.2, 11.5) for x in (-9.7, 9.7)], [(x, 31, 11.5) for x in (-9.7, 9.7)]], P))
    for s in (-1, 1): p.append(superficie([[(s * 9.7, 30.2, -s * z) for z in (-11.5, 0, 10)], [(s * 9.7, 31.3, -s * z) for z in (-11.5, 0, 10)]], P))
    p += [tubo([(-7, 31, -10), (-7, 31.5, -13.4), (7, 31.5, -13.4), (7, 31, -10)], .75, 6, P)]
    ruota = tornio([(0, 0), (2, .3), (2.6, 0), (3.6, .4), (3.7, 1), (3.7, 2), (3.4, 2.5), (2.6, 2.5), (2, 2), (0, 2.2)], 12, G).rz(-90)
    p += specchi(ruota.a(7.6, 3.7, -9.5))
    p += [box(13, 1.2, 1.2, P, .2).a(0, 3.2, -9.5), box(1.4, 18, 1, P, .2).a(-5, 8, 8.9).deforma(svasa), box(1.4, 18, 1, P, .2).a(5, 8, 8.9).deforma(svasa)]
    return p


# ---------------------------------------------------------------- ripari

@arredo("sacchi_sabbia", "strada", 1.0)
def sacchi_sabbia():
    S = ["stoffa a3916a trama=1.3 pieghe=1.4 sporco=.75", "stoffa 978662 trama=1.3 pieghe=1.4 sporco=.8", "stoffa 8d8260 trama=1.3 pieghe=1.2 sporco=.75"]
    def sacco(l, h, d, mat, seme):
        r, xs, sez, g = random.Random(seme), (-1, -.9, -.45, .4, .88, 1), 8, []
        pot = lambda v, e: ((v > 0) - (v < 0)) * abs(v) ** e
        for j in range(sez + 1):
            a, riga = 2 * pi * j / sez, []
            for i, t in enumerate(xs):
                s = max(.16, 1 - abs(t) ** 4) ** .5 * (1 + .07 * sin(i * 2.3 + seme))
                riga.append((t * l / 2, h / 2 + h * .5 * s * pot(sin(a), .8), d / 2 * s ** .6 * pot(cos(a), .7)))
            g.append(riga)
        q = superficie(g, mat)
        for f in q.F: f.tinta = [(max(.16, min(1, .2 + max(0, q.V[i].y / h) ** 1.2 - .25 * (abs(q.V[i].x) * 2 / l) ** 3)),) * 3 for i in f.v]
        return q
    tipi = [sacco(22.5, 8.4, 13.5, S[i % 3], i) for i in range(4)] + [sacco(13, 8.4, 13.5, S[1], 9)]
    p, r = [campione(q.a(200 + 40 * i, 40)) for i, q in enumerate(tipi)], random.Random(4)
    for f in range(5):
        y = f * 7.1
        for i, (x, t) in enumerate([(-25.5, 4), (-10.5, 3), (10.5, 0), (25.5, 4)] if f % 2 else [(-21, 0), (0, 1), (21, 2)]):
            q = tipi[t if t == 4 else (t + f) % 4].ry(180 * r.randint(0, 1) + r.uniform(-4, 4)).rz(r.uniform(-1.5, 1.5))
            p.append(q.a(x + r.uniform(-.5, .5), y, r.uniform(-.7, .7)))
            if f == 0: p.append(q.ry(180).a(x * .96, y, -9.5))
    return p


def campione(p):
    """Parte che si cuoce ma non finisce nel modello: le copie prendono la sua texture."""
    p.campione = True
    return p


@arredo("new_jersey", "strada", .95)
def new_jersey():
    C = "pietra a7a39a grana=.8 sporco=.8 decal=jersey"
    m = [(-9.5, 0), (9.5, 0), (9.5, 2.6), (4.6, 10.5), (3.1, 31), (2.4, 32), (-2.4, 32), (-3.1, 31), (-4.6, 10.5), (-9.5, 2.6)]
    p = [prisma(m, 80, C, 1.0).ry(90).senza("-y")]
    F = "ruggine 7a4a2c"
    for x in (-24, 24): p.append(tubo([(x - 2, 31, 0), (x - 2, 33.2, 0), (x + 2, 33.2, 0), (x + 2, 31, 0)], .45, 5, F, tappi=False))
    for y in (9, 22): p.append(tubo([(39.8, y, -1.6), (42, y, -1.6), (42, y, 1.6), (39.8, y, 1.6)], .5, 5, F, tappi=False))
    return p


# ---------------------------------------------------------------- veicoli

def lineare(chiavi):
    def f(z):
        for (a, u), (b, v) in zip(chiavi, chiavi[1:]):
            if z <= b: return u + (v - u) * max(0, (z - a) / (b - a))
        return chiavi[-1][1]
    return f


def carrozzeria(mat, tetto, cintura, largh, ruote, alto, fondo=6.0, raggio=11.6, asse=9.6, extra=(), rientro=5.4, bordo=2.2, muso=0.0, coda=0.0):
    """Meta' destra (+x) di una carrozzeria: sezioni lungo z con passaruota ritagliati."""
    zs = {round(z, 2) for z, _ in tetto} | {round(z, 2) for z, _ in largh} | set(extra)
    for c in ruote:
        zs = {z for z in zs if abs(z - c) > raggio + .8}
        for o in (raggio * .95, raggio * .84, raggio * .6, raggio * .3, 0): zs |= {round(c - o, 2), round(c + o, 2)}
    T, C, W = lineare(tetto), lineare(cintura), lineare(largh)
    zs = sorted(zs)
    sez = []
    for z in zs:
        yb = fondo
        for c in ruote:
            if abs(z - c) < raggio: yb = max(yb, asse + sqrt(raggio ** 2 - (z - c) ** 2) if abs(z - c) < raggio * .94 else fondo)
        t, w, b = T(z), W(z), min(C(z), T(z) - 1.6)
        c = max(0, min(1, (t - b - 3) / (alto - 3)))
        medio = max(yb + 2.6, min(17, b - 6))
        r = [(w - 3.2 if yb == fondo else w - .8, yb), (w - .5, yb + (1.4 if yb == fondo else .9)), (w, medio), (w - .5, max(medio + 1.2, b - 3.6)), (w - 2.1, b),
             (w - 2.8 - rientro * c - 1.2 * (1 - c), t - bordo * c - .7 * (1 - c)), (w - 5.6 - rientro * c - 3 * (1 - c), t - .6), (0, t)]
        sez.append([Vector((x, y, z)) for x, y in r])
    # frontale e coda: bombati e chiusi sulla mezzeria
    def chiudi(s, verso, bomb):
        m = [Vector((v.x * .8, v.y, v.z + verso * bomb * .55)) for v in s]
        return [m, [Vector((0, v.y if i < 7 else s[6].y, v.z + verso * bomb)) for i, v in enumerate(s)]]
    for i, dz in enumerate((-2.6, -.6, 0, -.4, -1.6)):  # paraurti sporgente
        sez[-1][i].z += dz + 2; sez[0][i].z -= dz + 2
    a, b = chiudi(sez[-1], 1, muso), chiudi(sez[0], -1, coda)
    sez = b[::-1] + sez + a
    griglia = [[s[j] for s in sez[::-1]] for j in range(8)]  # visto da +x la destra e' -z
    return superficie(griglia, mat)


def ruota_auto(r, l, cerchio, decal):
    prof = [(r * .6, 0), (r * .92, 0), (r, l * .16), (r, l * .82), (r * .93, l * .98), (r * .70, l), (r * .66, l * .9), (0, l * .93)]
    G, C = f"gomma 1b1b1c sporco=.8 decal=pneumatico", f"{cerchio} decal={decal}"
    return tornio(prof, 16, [G] * 5 + [C] * 2).rz(-90).rx(11)


def passaruota(zc, w, raggio, asse, dentro):
    """Interno scuro sopra la ruota."""
    g = [(zc + raggio * cos(a), max(4, asse + raggio * sin(a))) for a in [radians(-20 + 220 * i / 8) for i in range(9)]]
    return superficie([[(x, y, z) for z, y in g] for x in (dentro, w)], "gomma 141414 sporco=.9").densita(.5)


@arredo("auto", "veicoli", 1.55)
def auto():
    V = "vernice 5c2422 usura=.03 ruggine=.3 sporco=.45 lucido=.24 liscio=1 decal=auto"
    ruote = (41, -40)
    tetto = [(-63, 31), (-60.5, 33), (-50, 42.2), (-42, 44.4), (-20, 45.6), (0, 44.9), (7, 43.2), (31, 28.6), (46, 27), (57, 24.8), (62, 22.6)]
    scocca = carrozzeria(V, tetto, [(-64, 30), (-20, 28.4), (31, 27), (62, 21)],
                         [(-63, 23), (-57, 25.4), (-30, 27), (20, 27), (48, 26.2), (57, 24.4), (62, 21.5)], ruote, 17, extra=(-32, -8, 20), muso=3.4, coda=1.6)
    p = specchi(scocca)
    N = "gomma 161617 sporco=.8"
    ruota = ruota_auto(9.6, 6.8, "acciaio a3a6a8 ruv=.34 sporco=.6", "cerchio").a(18.6, 9.6)
    for z in ruote:
        p += specchi(ruota.a(0, 0, z)) + specchi(passaruota(z, 26.0, 11.5, 9.6, 14))
    p.append(box(36, 14, 112, N).a(0, 5).senza("+y", "-y").densita(.35))
    P = "vernice 5c2422 usura=.05 sporco=.4 lucido=.24 liscio=1"
    sp = box(5, 3.8, 3, P, .9).a(28.2, 28.8, 20.5) + box(3, 1, 1.6, N, .2).a(25.2, 28.6, 20.8)
    p += specchi(sp)
    p += specchi(superficie([[(30.4, 29.4, 18.95), (26, 29.4, 18.95)], [(30.4, 32, 18.95), (26, 32, 18.95)]], "acciaio b8c4cc ruv=.08"))
    T = "plastica d8d8d2 sporco=.5 ruv=.45 decal=targa"
    p += [box(16.5, 3.6, .5, T, .1).a(0, 12.4, 67.3), box(16.5, 3.6, .5, T, .1).ry(180).a(0, 20.2, -66.6)]
    man = box(.9, 1, 4.6, P, .3)
    for z in (-4, -34): p += specchi(man.a(26.9, 24.6, z))
    p.append(tubo([(0, 45, -30), (0, 49, -37)], [.35, .15], 5, N))
    p.append(tubo([(-15, 7, -58), (-15, 7, -65.5)], 1.1, 8, "acciaio 77736c sporco=.8"))
    terg = box(.7, .7, 17, N, .1)
    p += [terg.ry(-82).rx(38).a(4, 31.2, 28.6), terg.ry(-82).rx(38).a(-12, 31.2, 28.6)]
    return p


@arredo("furgone", "veicoli", 1.15)
def furgone():
    V = "vernice c9c7bd usura=.13 ruggine=.55 sporco=.65 lucido=.34 liscio=1 decal=furgone"
    ruote = (54, -46)
    tetto = [(-80, 70.4), (-76, 71.6), (0, 72), (34, 71.4), (44, 68.6), (69, 41), (77, 36), (80, 32)]
    scocca = carrozzeria(V, tetto, [(-80, 38), (40, 38), (69, 37), (80, 29)], [(-80, 30), (-76, 31), (40, 31), (66, 29.6), (76, 27.4), (80, 25)], ruote, 34,
                         extra=(-14, 14, 20), rientro=2.6, bordo=3.0, muso=3.6, coda=.6, raggio=12.6, asse=10.6)
    p = specchi(scocca)
    N = "gomma 161617 sporco=.8"
    ruota = ruota_auto(10.6, 7.4, "vernice a9aaa6 usura=.4 ruggine=.7 sporco=.8", "cerchio2").a(21.6, 10.6)
    for z in ruote:
        p += specchi(ruota.a(0, 0, z)) + specchi(passaruota(z, 30, 12.5, 10.6, 16))
    p.append(box(42, 14, 140, N).a(0, 6).senza("+y", "-y").densita(.35))
    sp = box(4.6, 9, 3, N, .8).a(33, 38, 47) + box(3, 1.2, 1.6, N, .2).a(30, 40, 47)
    p += specchi(sp)
    p += specchi(superficie([[(35, 39, 45.4), (31, 39, 45.4)], [(35, 46, 45.4), (31, 46, 45.4)]], "acciaio b8c4cc ruv=.08"))
    T = "plastica d8d8d2 sporco=.5 ruv=.45 decal=targa"
    p += [box(16.5, 3.6, .5, T, .1).a(0, 13, 85.2), box(16.5, 3.6, .5, T, .1).ry(180).a(0, 22, -82.7)]
    p += specchi(box(.9, 1.2, 4.8, N, .3).a(31, 34, 22)) + specchi(box(1, 1, 62, N, .2).a(31, 44, -33))
    p += [box(56, 3.6, 3, N, .6).a(0, 8.5, -82.5), box(1.2, 5, 1, N, .3).a(2, 34, -81.8)]
    terg = box(.8, .8, 21, N, .1)
    p += [terg.ry(-82).rx(40).a(4, 44, 67.6), terg.ry(-82).rx(40).a(-15, 44, 67.6)]
    return p


@arredo("vagone", "veicoli", .8)
def vagone():
    V, T = "vernice 6b3a2c usura=.45 ruggine=.75 sporco=.75 decal=vagone", "vernice 57564f usura=.5 ruggine=.9 sporco=.85"
    F = "vernice 2b2a28 usura=.4 ruggine=.9 sporco=.9"
    L, W, B, H = 310.0, 86.0, 33.0, 102.0  # B = piano del carro, H = gronda
    p = []
    fianco = superficie([[(x, y, 0) for x in (-L / 2, -36, 36, L / 2)] for y in (B, H)], V).ry(90).a(W / 2 - 1.5)
    p += [fianco, fianco.ry(180)]
    testa = superficie([[(x, y, 0) for x in (-W / 2 + 1.5, W / 2 - 1.5)] for y in (B, H)] , V).a(0, 0, L / 2)
    timp = [(W / 2 - 1.5, H)] + [((W / 2 - 1.5) * cos(radians(g)), H + 15 * sin(radians(g))) for g in range(18, 180, 18)] + [(-W / 2 + 1.5, H)]
    f = Parte([(x, y, 0) for x, y in timp], [Faccia(range(len(timp)), V)])._finita().a(0, 0, L / 2)
    p += [testa, testa.ry(180), f, f.ry(180)]
    mezzo = superficie([[((W / 2 + 1.5) * cos(radians(g)), H - .5 + 16 * sin(radians(g)), z) for z in (L / 2 + 2, 0)] for g in range(0, 91, 18)], T).densita(.7)
    p += quattro(mezzo)
    nerv = box(3.4, H - B, 2.4, V).senza("+y", "-y", "-z")
    for z in (-153, -122, -91, -60, 60, 91, 122, 153): p += [nerv.ry(90).a(W / 2 - .4, B, z), nerv.ry(-90).a(-W / 2 + .4, B, z)]
    nt = box(3, H - B, 3, V).senza("+y", "-y")
    for x in (-20, 20): p += [nt.a(x, B, L / 2 + .8), nt.a(x, B, -L / 2 - .8)]
    # porta scorrevole con guide
    porta = box(66, H - B - 5, 3, V, .5).senza("-z") + somma(*[box(2.6, H - B - 7, 1.4, V).senza('-z').a(x, 1, 2) for x in (-30, -10, 10, 30)]) + box(9, 1.4, 1.6, T).a(-24, 30, 3) + box(1.6, 8, 1.8, T).a(-27.5, 26, 3)
    guida = box(150, 2.4, 3, T, .4)
    for g in (90, -90): p += [porta.a(0, B + 2.5, W / 2 - .6).ry(g), guida.a(34, H - 2.6, W / 2 + .4).ry(g), guida.a(34, B + .4, W / 2 + .4).ry(g)]
    # telaio, respingenti, carrelli
    p += specchi(box(4, 8, L, F, .6).a(W / 2 - 6, B - 8)) + [box(W - 4, 9, 4, F, .6).a(0, B - 8.5, z) for z in (-L / 2 + 1, L / 2 - 1)]
    resp = (tornio([(2.6, 0), (2.6, 8), (3.4, 8.2), (3.4, 9.4), (0, 9.8)], 6, F)).rx(90)
    for x in (-27, 27): p += [resp.a(x, B - 4, L / 2 + 2), resp.ry(180).a(x, B - 4, -L / 2 - 2)]
    p += [box(6, 6, 5, F).a(0, B - 7, z) for z in (L / 2 + 4, -L / 2 - 4)]
    ruota = tornio([(0, 0), (13, 0), (15.6, .8), (14.2, 2.2), (14, 4.6), (11, 3.4), (3.4, 3.8), (0, 6)], 14, ["ruggine 5a3a28"] * 4 + ["ruggine 4a3022 sporco=.8"] * 3).rz(-90)
    lato = prisma([(-34, 12), (-30, 9), (-14, 9), (-8, 5), (8, 5), (14, 9), (30, 9), (34, 12), (34, 18), (12, 23), (-12, 23), (-34, 18)], 3.2, F)
    boccola, molla = box(9, 9, 4, F).senza('-z'), cil(3, 9, 8, "ruggine 5a4030 sporco=.8", 0)
    for zc in (-105, 105):
        for dz in (-21, 21): p += specchi(ruota.a(21, 14, zc + dz))
        for s in (90, -90):
            q = lato.a(0, 0, 32) + boccola.a(-21, 9.5, 34) + boccola.a(21, 9.5, 34) + molla.a(-5, 6, 34.5) + molla.a(5, 6, 34.5)
            p.append(q.ry(s).a(0, 0, zc))
        p.append(box(56, 7, 12, F, .5).a(0, 14, zc))
    p.append(box(40, 12, 90, F, 1).a(0, 12, 0).densita(.6))
    scala = somma(*[box(1, 66, 1, T).senza('+y', '-y').a(x, B - 6) for x in (-5, 5)], *[box(10, .9, .9, T).senza('+x', '-x').a(0, B - 2 + 10 * i) for i in range(6)])
    p.append(scala.a(33, 0, L / 2 + 3))
    return p


# ---------------------------------------------------------------- impianti ed esterni

@arredo("condizionatore", "esterni", 1.4, muro=True)
def condizionatore():
    P, F = "vernice d2cfc2 usura=.25 ruggine=.6 sporco=.7 lucido=.5 decal=clima", "acciaio 8b8c88 zinco=.6 sporco=.7"
    p = [box(27, 18.5, 10, P, .6).a(0, 4, 8)]
    anello = tornio([(7.6, 0), (7.6, .9), (7.0, 1.1), (6.8, .2)], 20, P).rx(90).a(-4, 13.2, 12.9)
    p.append(anello)
    G = "acciaio 5b5d5e sporco=.6 ruv=.5"
    raggi = [tubo([(0, 0, 0), (7.3, 0, 0)], .16, 3, G, tappi=False).rz(g).a(-4, 13.2, 13.7) for g in range(0, 360, 45)]
    p += raggi
    for r in (2.6, 4.6, 6.2): p.append(tubo([(r * cos(radians(30 * i)) - 4, 13.2 + r * sin(radians(30 * i)), 13.7) for i in range(12)], .16, 3, G, chiuso=True))
    p.append(cil(1.7, .5, 10, P, .2).rx(90).a(-4, 13.2, 13.6))
    st = box(1.4, 1.4, 14, F, .2).a(0, 2.6, 7) + box(1.4, 9, 1.2, F, .2).a(0, -5, .6) + box(1, 1, 13.5, F, .1).a(0, -.5, -6.75).rx(-36).a(0, 3.4, 11.6)
    p += [st.a(-9.5, 0, 0), st.a(9.5, 0, 0)]
    p.append(tubo([(13.4, 8, 7), (15.5, 8, 7), (16.4, 6.8, 6), (16.4, 2, 3), (15.4, -3, 1)], .8, 6, "gomma c9c4b4 sporco=.8"))
    p.append(tubo([(13.4, 10, 7), (15, 10, 7), (15.6, 8.4, 6), (15.4, 2, 2.6), (14.4, -3, 1)], .5, 5, "gomma 2a2a2a"))
    # la base dell'arredo e' il punto piu' basso delle staffe
    return [q.a(0, 5) for q in p]


@arredo("tubo", "esterni", 1.0, muro=True)
def tubo_muro():
    V, F = "vernice 8b8f8c usura=.4 ruggine=.7 sporco=.65", "acciaio 7d7e7b sporco=.7 zinco=.5"
    p = [tornio([(3, 0), (3, 96)], 14, V).a(0, 0, 5.4)]
    fl = tornio([(3.1, 0), (4.8, 0), (5, .3), (5, 1.4), (4.8, 1.7), (3.1, 1.7)], 14, V)
    bull = cil(.55, 2.5, 6, F).a(4.0, -.4)
    for y in (0, 46.6, 48.3, 94.3):
        p.append(fl.a(0, y, 5.4))
    for g in range(0, 360, 60): p.append(bull.ry(g).a(0, 47.1, 5.4))
    st = tornio([(3.2, 0), (3.6, 0), (3.6, 2), (3.2, 2)], 14, F).a(0, 0, 5.4) + box(6, 2, .5, F, .1).a(0, 0, .3) + box(1.4, 1.6, 2.4, F).a(0, .2, 1.4)
    p += [st.a(0, 20), st.a(0, 73)]
    return p


@arredo("lampione", "strada", 1.0)
def lampione():
    V, L = "vernice 4a5250 usura=.4 ruggine=.7 sporco=.6", "tinta f4ecd2 ruv=.25 sporco=.2"
    p = [box(11, 1.2, 11, V, .3).senza("-y"), tornio([(4, 1.2), (3.7, 2), (3.5, 24), (3.0, 25.5), (2.5, 27), (1.7, 152)], 12, V)]
    p += quattro(cil(.7, 1.2, 6, "acciaio 8a8a86 sporco=.6").a(4.3, 1.2, 4.3))
    arco_ = [(0, 150 + 13 * sin(radians(g)), 17 - 17 * cos(radians(g))) for g in (0, 22, 45, 66, 85)]
    p.append(tubo(arco_ + [(0, 164, 30)], [1.7, 1.65, 1.6, 1.5, 1.45, 1.4], 8, V))
    testa = prisma([(-3.6, 0), (3.6, 0), (3.3, 2), (1.8, 3.4), (-1.8, 3.4), (-3.3, 2)], 17, V, .8)
    p += [testa.rx(-5).a(0, 162.4, 36.5), box(5.4, .6, 11, L, .2).rx(-5).a(0, 161.9, 37.5)]
    p.append(box(4.4, 11, .6, V, .2).a(0, 9, 3.6))
    return p


@arredo("lampada_muro", "strada", 1.6, muro=True)
def lampada_muro():
    V, L = "vernice 3d4343 usura=.5 ruggine=.6 sporco=.6", "tinta f6eccb ruv=.2 sporco=.25"
    p = [box(7, 9, 1.2, V, .3).a(0, 1.5, .6), tubo([(0, 8, 1), (0, 9.6, 4), (0, 9.6, 6.5), (0, 8.6, 8)], .75, 8, V)]
    p.append(tornio([(4.9, 5.6), (5.1, 5.8), (3.4, 7.8), (1.6, 8.8), (0, 9)], 14, V).a(0, 0, 8))
    p.append(tornio([(0, .6), (1.7, .9), (2.9, 2.4), (3.0, 5.7)], 12, L).a(0, 0, 8))
    p.append(tornio([(4.6, 5.9), (0, 6.4)], 14, V).rx(180).a(0, 12, 8))
    for g in range(0, 180, 45): p.append(tubo([(3.6, 5.7, 0), (3.4, 2.2, 0), (2, .2, 0), (0, -.1, 0), (-2, .2, 0), (-3.4, 2.2, 0), (-3.6, 5.7, 0)], .22, 4, V, tappi=False).ry(g).a(0, 0, 8))
    p.append(tubo([(3.55 * cos(radians(30 * i)), 3.4, 3.55 * sin(radians(30 * i)) + 8) for i in range(12)], .22, 4, V, chiuso=True))
    return p


@arredo("tenda_sole", "strada", .8, muro=True)
def tenda_sole():
    S, F = "stoffa e4dcc4 colore2=2f6b52 passo=13.714 pieghe=.5 trama=2.2 sporco=.55", "acciaio a7a8a4 sporco=.5 ruv=.45"
    A, xs = 96, [-48 + 96 * i / 8 for i in range(9)]
    p = []
    onda = lambda x, t: -1.3 * sin(pi * t) - .5 * sin(pi * t) * cos(2 * pi * x / 24)
    tl = [[(x, 7.8 + 25 * t + onda(x, t), 42 - 40 * t) for x in xs] for t in (0, .33, .66, 1)]
    p.append(superficie(tl, S, True, .25))
    n = 21
    festoni = superficie([[(-48 + 96 * i / n, .3 if i % 3 else 1.6, 42.3) for i in range(n + 1)], [(-48 + 96 * i / n, 7, 42) for i in range(n + 1)]], S)
    p += [festoni, Parte(festoni.V, [f.copia() for f in festoni.F]).ry(180).a(0, 0, 84.2)]
    p += [tubo([(-48, 7, 41.8), (48, 7, 41.8)], .8, 6, F), box(98, 5, 4.6, "vernice d9d6cc usura=.2 sporco=.6", .8).a(0, 30.4, 2.4)]
    br = tubo([(0, 25, 2), (-13, 13.5, 21), (0, 7, 41)], .75, 6, F)
    p += specchi(br.a(38))
    return p


@arredo("banco_mercato", "strada", 1.0)
def banco_mercato():
    A, S = "legno 9b774a sporco=.7 grigio=.45", "stoffa d9cfb4 colore2=a63d2f passo=16 pieghe=.7 trama=2.2 sporco=.6"
    F = "acciaio 8d8f8d zinco=.5 sporco=.6"
    p = []
    asse = [box(78, 1.2, 7.4, A, .2), box(78, 1.2, 7.4, A, .2)]
    for i in range(5): p.append(asse[i % 2].ry(180 * (i > 2)).a(0, 26.8, -15.2 + 7.6 * i))
    g = box(3, 27, 3, A, .3).senza("+y", "-y")
    p += quattro(g.a(35, 0, 15.5))
    p += [box(70, 3, 1.4, A, .2).a(0, 23.6, 17.6), box(70, 3, 1.4, A, .2).a(0, 23.6, -17.6), box(74, 1, 32, "legno 8a6a42 sporco=.8 grigio=.5 decal=ripiano").senza("-y").a(0, 6).densita(.6)]
    # telo frontale
    xs = [-39 + 78 * i / 16 for i in range(17)]
    p.append(superficie([[(x, y, 19.4 + .55 * sin(i * 1.9) * (1.5 - y / 27)) for i, x in enumerate(xs)] for y in (3.5, 26.6)], "stoffa 5d6c4c pieghe=1.6 trama=2 sporco=.75"))
    pal = tubo([(0, 0, 0), (0, 72, 0)], .95, 8, F)
    p += [pal.a(x, 0, -19) for x in (-39, 39)] + [tubo([(0, 0, 0), (0, 64, 0)], .95, 8, F).a(x, 0, 20.6) for x in (-39, 39)]
    p += [tubo([(-41, y, z), (41, y, z)], .8, 6, F) for y, z in ((72, -19), (64, 20.6), (68.4, 0))]
    xs = [-43 + 86 * i / 8 for i in range(9)]
    R = [[(x, y + d * (.9 if i % 2 else 0), z) for i, x in enumerate(xs)] for y, z, d in ((62.6, 26.6, -1), (66.1, 20.6, 0), (67.4, 10, -1), (70.1, 0, 0), (71.6, -9, -1), (74, -19, 0), (71.4, -23, -1))]
    p.append(superficie(R, S, True, .25))
    p.append(superficie([[(x, 57.8 + (1 if i % 2 else 0), 26.9) for i, x in enumerate(xs)], [(x, 62.6 - (.9 if i % 2 else 0), 26.6) for i, x in enumerate(xs)]], S))
    # cassette di frutta inclinate
    C = "legno b28d58 sporco=.4 grigio=.15"
    def cassetta(col, seme):
        r = random.Random(seme)
        q = box(20, .5, 15, C) + somma(*[box(20, 2.0, .5, C).a(0, y, z) for y in (.4, 2.9) for z in (-7.2, 7.2)]) + somma(*[box(.6, 5, 14.6, C).a(x) for x in (-9.8, 9.8)])
        fr = tornio([(2.1, 1.2), (1.6, 2.9), (0, 3.7)], 7, f"tinta {col} ruv=.4 sporco=.1")
        for i in range(5):
            for j in range(3): q = q + fr.ry(r.uniform(0, 360)).a(-7.6 + 3.8 * i + r.uniform(-.4, .4), 1.2 + r.uniform(-.3, .6), -4.6 + 4.6 * j + r.uniform(-.5, .5))
        return q
    for x, col in ((-26, "c4692a"), (0, "8f2f22"), (26, "7f8f38")): p.append(cassetta(col, x).rx(13).a(x, 29.6, 5))
    return p


@arredo("vaso_pianta", "strada", 1.2)
def vaso_pianta():
    C = "pietra b06a45 grana=.35 sporco=.65"
    p = [tornio([(6.4, 0), (6.8, .4), (8.6, 13), (9.6, 13.3), (9.8, 16.4), (9.4, 17), (8.5, 17), (8.2, 15)], 18, C), tornio([(8.4, 15.4), (0, 15.8)], 12, "terra")]
    r = random.Random(3)
    c = (0, 16, 0)
    for i in range(16):  # foglie larghe ad arco
        g, l, alz = 137.5 * i + r.uniform(-14, 14), r.uniform(16, 24), 68 - i * 2.9
        w, pt, y, x = r.uniform(3.6, 4.8), [], 15.5, .4
        for k in range(4):
            pt.append((x, y)); a = radians(alz + 12 - 27 * k); x += cos(a) * l / 3; y += sin(a) * l / 3
        lum = .62 + .38 * i / 16 + r.uniform(-.08, .08)
        for k in range(3):
            (x0, y0), (x1, y1) = pt[k], pt[k + 1]
            q = [(x0, y0, w), (x1, y1, w), (x1, y1, -w), (x0, y0, -w)]
            t0, t1 = lum * (.45 + .19 * k), lum * (.64 + .19 * k)
            p.append(carta(q, [(.5 + k / 6, .01), (.5 + (k + 1) / 6, .01), (.5 + (k + 1) / 6, .24), (.5 + k / 6, .24)], ALFA, [(t0,) * 3, (t1,) * 3, (t1,) * 3, (t0,) * 3], c).ry(g))
    return p


def ciuffo(centro, dim, r, zona, luce, sfera, verso=None):
    """Una carta quadrata di foglie, orientata a caso ma mai di taglio dall'alto."""
    d = (verso or Vector((r.gauss(0, 1), r.gauss(0, .55), r.gauss(0, 1)))).normalized()
    u = Vector((0, 1, 0)).cross(d).normalized(); w = d.cross(u)
    g = r.uniform(-.7, .7); u, w = u * cos(g) + w * sin(g), w * cos(g) - u * sin(g)
    c, m = Vector(centro), dim / 2
    q = [c - u * m - w * m, c + u * m - w * m, c + u * m + w * m, c - u * m + w * m]
    for v in q: v.y = max(0, v.y)
    x, y, l = zona
    e = .004
    uv = [(x + e, y + e), (x + l - e, y + e), (x + l - e, y + l - e), (x + e, y + l - e)]
    if r.random() < .5: uv = [uv[1], uv[0], uv[3], uv[2]]
    t = [tuple(min(1, luce(v) * k) for k in (r.uniform(.94, 1), 1, r.uniform(.9, 1))) for v in q]
    return carta(q, uv, ALFA, t, sfera)


@arredo("cespuglio", "strada", 1.0)
def cespuglio():
    r, p = random.Random(8), []
    def luce(v): return max(.3, min(1, .32 + .55 * (v.y / 30) + .3 * (hypot(v.x, v.z) / 22 - .5)))
    for i in range(96):
        g, h = 137.5 * i, (i + .5) / 96
        rag = 17 * sqrt(max(.1, 1 - (h - .2) ** 2 * 1.1)) * (r.uniform(.45, .7) if i % 3 == 0 else r.uniform(.82, 1.04))
        c = (rag * cos(radians(g)), 9.5 + 16.5 * h, rag * sin(radians(g)) * .9)
        p.append(ciuffo(c, r.uniform(16, 21), r, (0, 0, .5), luce, (0, 6, 0), Vector((c[0], (h - .3) * 14, c[2])).normalized() + Vector((r.gauss(0, .9), r.gauss(0, .6), r.gauss(0, .9)))))
    B = "corteccia 5a4632 passo=2"
    for g, i in ((20, 14), (150, 18), (265, 16)): p.append(tubo([(1, 0, 0), (i * .35, 9, 0), (i * .6, 20, 0)], [.8, .55, .25], 4, B, tappi=False).ry(g))
    return p


@arredo("albero", "strada", .75)
def albero():
    r, p = random.Random(21), []
    B = "corteccia 5f4d3b passo=.8 sporco=.3"
    p.append(tubo([(0, -1, 0), (.3, 4, .2), (.9, 30, .5), (-.6, 62, 1), (1.2, 92, -.5), (.4, 122, .6), (2, 150, 0)], [8.4, 6.2, 5.0, 4.5, 3.9, 2.6, 1.2], 10, B, tappi=False).densita(1.3))
    for g in range(0, 360, 90): p.append(tubo([(4.5, 7, 0), (8, 1.8, 0), (13, -.6, 0)], [2.2, 1.9, .5], 6, B, tappi=False).ry(g + 25))
    punte = []
    for i in range(9):
        g, y0, l = 137.5 * i + 30, 74 + 8.2 * i, r.uniform(44, 56) * (1 - .055 * i)
        alz = radians(32 + 4 * i)
        q = [Vector((l * t * cos(alz * (1 - .3 * t)), y0 + l * t * sin(alz) * (1.05 - .2 * t), 0)) for t in (0, .35, .7, 1)]
        ramo = tubo(q, [2.3, 1.7, 1.1, .4], 6, B, tappi=False).ry(g); p.append(ramo)
        m = Matrix.Rotation(radians(g), 3, "Y")
        punte += [(m @ q[3], 1.0), (m @ q[2], .8), (m @ ((q[1] + q[2]) / 2 + Vector((0, 6, 0))), .7)]
    punte += [(Vector((2, 158, 0)), 1.1), (Vector((-6, 148, 8)), 1), (Vector((8, 146, -8)), 1)]
    centro = Vector((0, 118, 0))
    def luce(v): return max(.3, min(1, .16 + .0068 * (v - centro).length + .0058 * (v.y - 85)))
    for c, k in punte:
        for _ in range(15 if k > .75 else 11):
            o = Vector((r.gauss(0, 1), r.gauss(0, .62), r.gauss(0, 1))) * 10.5
            p.append(ciuffo(c + o, r.uniform(27, 35) * k, r, (0, .5, .5) if r.random() < .5 else (.5, .5, .5), luce, centro - Vector((0, 25, 0))))
    return p


@arredo("palma", "strada", .75)
def palma():
    r, p = random.Random(5), []
    B = "corteccia 7a6750 passo=.8 anelli=5 sporco=.35"
    pt = [(0, -1, 0), (.4, 5, 0), (2, 45, 0), (5, 95, 0), (10, 145, 0), (16, 188, 0)]
    p.append(tubo(pt, [9, 6.6, 5.4, 4.9, 4.6, 5.6], 12, B, tappi=False))
    cima = Vector((16.5, 188, 0))
    p.append(tornio([(5.4, 0), (6.6, 5), (4, 12), (0, 15)], 10, "corteccia 6d5a35 passo=1.4").a(16.3, 184))
    for i in range(26):
        g, alz, l = 137.5 * i, 74 - 3.9 * i + r.uniform(-5, 5), r.uniform(60, 74)
        x, y, pp = 3.0, 6.0, []
        for k in range(6):
            pp.append((x, y)); a = radians(alz - 19 * k); x += cos(a) * l / 5; y += sin(a) * l / 5
        secca = i > 21
        tono = (.75, .58, .36) if secca else (.92 + r.uniform(-.1, .08), 1, .85)
        lum = .55 + .45 * min(1, i / 9) if not secca else .8
        giro, tw = g, r.uniform(-9, 9)
        for s in (1, -1):  # due falde a V: la fronda ha volume da ogni lato
            for k in range(5):
                (x0, y0), (x1, y1) = pp[k], pp[k + 1]
                w0, w1 = [11.5 * (.35, .8, 1, .95, .7, .3)[j] * 1.15 for j in (k, k + 1)]
                q = [(x0, y0 - w0 * .42, s * w0), (x1, y1 - w1 * .42, s * w1), (x1, y1, 0), (x0, y0, 0)]
                uv = [(.5 + k / 10, .255 if s > 0 else .495), (.5 + (k + 1) / 10, .255 if s > 0 else .495), (.5 + (k + 1) / 10, .375), (.5 + k / 10, .375)]
                # la fronda e' larga quanto la zona: la larghezza reale la danno le uv
                uv = [(u, .375 + (v - .375) * f) for (u, v), f in zip(uv, (1, 1, 0, 0))]
                if s > 0: q, uv = q, uv
                else: q, uv = q[::-1], uv[::-1]
                L0 = [tuple(c * lum * (.55 + .09 * j) for c in tono) for j in (k, k + 1)]
                tin = [L0[0], L0[1], L0[1], L0[0]] if s > 0 else [L0[0], L0[1], L0[1], L0[0]]
                p.append(carta(q, uv, ALFA, tin, (0, -30, 0)).rx(tw).ry(giro).tr(Matrix.Translation(cima)))
    return p


@arredo("colonna", "strada", .9)
def colonna():
    C = "pietra c2b594 grana=.8 sporco=.7 vena=a08c66"
    p = [box(30, 5, 30, C, .6).senza("-y"), box(30, 6, 30, C, .6).a(0, 122)]
    prof = [(13.6, 5), (14.4, 6.2), (14.4, 8), (13.2, 9.4), (12.4, 9.8), (12.4, 11), (11.4, 12), (11.2, 40), (10.9, 70), (10.2, 100), (9.7, 112), (10.6, 112.6), (10.6, 114), (9.9, 114.6), (10, 116.4), (12, 118.6), (14, 122)]
    p.append(tornio(prof, 20, C))
    return p


@arredo("arco", "strada", .62)
def arco():
    C = "pietra bda982 grana=.9 sporco=.75"
    p, w, r, imp = [], 32.0, 32.0, 64.0
    # pilastri con zoccolo e capitello, conci alterni
    pil = box(16, 52, 20, C + " conci=13", .8).a(0, 7).senza("-y", "+y")
    zoc, cap = box(18.4, 7, 22.4, C, .8).senza("-y"), box(18.4, 5, 22.4, C, .8).a(0, 59)
    for s in (-1, 1): p += [q.a(s * 40) if s > 0 else q.sx().a(-40) for q in (pil, zoc, cap)]
    # cunei dell'arco
    n = 9
    for i in range(n):
        a0, a1 = pi * i / n, pi * (i + 1) / n
        R = 41.0 if i != n // 2 else 42.6
        g = .004
        q = [(r * cos(a0 + g), r * sin(a0 + g)), (R * cos(a0 + g), R * sin(a0 + g)), (R * cos(a1 - g), R * sin(a1 - g)), (r * cos(a1 - g), r * sin(a1 - g))]
        p.append(prisma(q, 21.4 if i != n // 2 else 24, C, .7).a(0, imp))
    # riempimento sopra l'arco fino alla cornice
    pt = [(r + 8.5, 0)] + [((r + 8.5) * cos(radians(g)), (r + 8.5) * sin(radians(g))) for g in (15, 30, 45, 60, 75, 90)]
    for s in (1, -1):
        q = [(48, 0), (48, 46), (0, 46)] + [(x, y) for x, y in pt[::-1]]
        m = prisma(q, 18, C + " conci=13", 0)
        p.append((m if s > 0 else m.sx()).a(0, imp))
    p.append(box(101, 4, 24, C, .9).a(0, 108.2))
    p.append(box(98, 1.8, 21, C, .5).a(0, 106.6))
    return p


@arredo("ringhiera", "esterni", 1.1)
def ringhiera():
    V = "vernice 3a4144 usura=.5 ruggine=.75 sporco=.5"
    p = [tubo([(-32, 32.2, 0), (32, 32.2, 0)], 1.1, 8, V), box(64, 1.2, 1.2, V, .15).a(0, 4), box(64, 1, 1, V, .15).a(0, 27)]
    mont, piatto = box(1.8, 31.6, 1.8, V, .2).senza("+y", "-y"), box(5, .7, 5, V, .15).senza("-y")
    for x in (-30.5, 0, 30.5): p += [mont.a(x), piatto.a(x)]
    b = box(.8, 22, .8, V).senza("+y", "-y")
    for i in range(13):
        x = -26 + 52 * i / 12
        if abs(x) > 2: p.append(b.a(x, 5.1))
    return p


@arredo("scala_pioli", "esterni", 1.0, muro=True)
def scala_pioli():
    V = "vernice a8923f usura=.42 ruggine=.7 sporco=.6"
    m = box(1, 100, 2.4, V, .15)
    p = [m.a(-8, 0, 7), m.a(8, 0, 7)]
    pi_ = tubo([(-8, 0, 0), (8, 0, 0)], .55, 6, V, tappi=False)
    p += [pi_.a(0, 5 + 10 * i, 7) for i in range(10)]
    st = box(.8, 2.2, 6.4, V, .1).a(0, 0, 3.2) + box(4, 4.4, .5, V, .1).a(0, -1.1, .25)
    for y in (12, 50, 88): p += [st.a(-8, y), st.a(8, y)]
    return p


@arredo("panchina", "strada", 1.2)
def panchina():
    L, G = "legno 8d5f38 sporco=.5 grigio=.35", "vernice 2c3231 usura=.4 ruggine=.7 sporco=.6"
    a = [box(56, 1.3, 3.0, L, .25), box(56, 1.3, 3.0, L, .25)]
    p = [a[i % 2].ry(180 * (i // 2)).a(0, 12.9, 7.6 - 3.5 * i) for i in range(5)]
    for i in range(3): p.append(a[i % 2].rx(-76).a(0, 17.4 + 3.7 * i, -8.9 - .95 * i))
    fianco = prisma([(-10.5, 0), (-8.4, 0), (-7.2, 11.4), (6.6, 11.4), (8.2, 0), (10.4, 0), (8.6, 12.9), (-7.0, 12.9), (-10.6, 28), (-12.0, 27.6), (-9.2, 13)], 2, G, .2).ry(-90)
    p += [fianco.a(x) for x in (-23, 23)]
    br = tubo([(0, 12.5, 7.6), (0, 20, 7.8), (0, 21, 6.6), (0, 21, -8.2)], .8, 6, G)
    p += [br.a(x) for x in (-23, 23)]
    return p


@arredo("cartello", "strada", 1.3)
def cartello():
    F, R = "acciaio 9b9d9b zinco=.7 sporco=.5", "acciaio 8b8e8e zinco=.5 sporco=.5"
    p = [tubo([(0, 0, 0), (0, 86, 0)], 1.0, 10, F), cil(3, .8, 10, F, .2)]
    r = 2.0
    pt = []
    for cx, cy, g0 in ((-13 + r, r, 150), (13 - r, r, 270), (0, 22.5 - 2 * r + 1.6, 30)):
        pt += [(cx + r * cos(radians(g0 + 40 * k)), cy + r * sin(radians(g0 + 40 * k))) for k in range(4)]
    p.append(prisma(pt, .5, "vernice d8d8d4 usura=.12 ruggine=.4 sporco=.45 lucido=.35 liscio=1 decal=segnale", 0, R).a(0, 62, 1.5))
    p.append(prisma(rettangolo(24, 8, 1.2, 2), .5, "vernice d8d8d4 usura=.12 sporco=.45 lucido=.35 liscio=1 decal=segnale", 0, R).a(0, 52.5, 1.5))
    for y in (55.7, 66, 78): p.append(box(3.4, 1.4, 2.8, F, .2).a(0, y, 0))
    return p


@arredo("quadro_elettrico", "esterni", 1.4, muro=True)
def quadro_elettrico():
    V, F = "vernice 8f9693 usura=.35 ruggine=.55 sporco=.6 decal=quadro", "acciaio 77797a sporco=.6"
    p = [box(22, 30, 8, V, .5).a(0, 5, 4).senza("-z"), box(20.6, 28.6, .9, V, .3).a(0, 5.7, 8.3).senza("-z")]
    p.append(box(24, 1.2, 10.4, V, .3).a(0, 35, 5))
    p += [box(1.8, 5, 1.2, F, .3).a(8.2, 17.5, 9), box(1.2, 3, .9, V, .2).a(-10.3, 9, 8.8), box(1.2, 3, .9, V, .2).a(-10.3, 27, 8.8)]
    c = tubo([(0, 0, 0), (0, 5.2, 0)], 1, 8, "gomma 3a3b3c sporco=.6", tappi=True)
    p += [c.a(x, 0, 4) for x in (-6, -2.5, 1)] + [cil(1.5, .9, 8, F).a(x, 4.2, 4) for x in (-6, -2.5, 1)]
    return p


@arredo("rete", "esterni", 1.0)
def rete():
    F = "acciaio 8f918e zinco=.7 sporco=.6"
    palo = tubo([(0, 0, 0), (0, 73, 0)], 1.2, 8, F)
    p = [palo.a(x) for x in (-47, 0, 47)] + [tubo([(-47, y, 0), (47, y, 0)], .7, 6, F, tappi=False) for y in (4, 71)]
    p += [cil(1.5, 1.4, 8, F, .3).a(x, 73) for x in (-47, 0, 47)]
    L, H, k = 94, 66, 1 / 9.6
    p.append(carta([(-47, 4.5, .9), (47, 4.5, .9), (47, 70.5, .9), (-47, 70.5, .9)], [(0, 0), (L * k, 0), (L * k, H * k), (0, H * k)], RETE))
    for x in (-47, 0, 47): p += [box(2.9, .7, 2.9, F).a(x, y) for y in (12, 37, 62)]
    return p


@arredo("traliccio", "esterni", .7)
def traliccio():
    V = "vernice a3772a usura=.45 ruggine=.8 sporco=.55"
    H, B, n = 192.0, 14.4, 6
    def angolare(l, w, t): return Parte(*_elle(l, w, t, V))._finita()
    mont = angolare(H, 3.6, .6)
    p = quattro(mont.a(-B - 1.4, 0, -B - 1.4))
    passo = H / n
    diag = hypot(2 * B, passo)
    d = box(1.8, diag, .5, V).a(0, -diag / 2).rz(-degrees(atan2(2 * B, passo)))
    o = box(2 * B, 2, .5, V)
    for i in range(n):
        for g in range(4):
            q = d if (i + g) % 2 else d.ry(180)
            p.append(q.a(0, passo * (i + .5), B + 1.1).ry(90 * g))
    for i in range(n + 1):
        for g in range(4): p.append(o.a(0, min(H - 2, max(0, passo * i - 1)), B + 1.0).ry(90 * g))
    fz = box(7, 7, .5, V)
    for i in (0, n // 2, n):
        for g in range(4):
            for x in (-12, 12): p.append(fz.a(x, min(H - 7, max(0, passo * i - 3.5)), B + 1.3).ry(90 * g))
    p += quattro(box(8, 1, 8, V, .2).a(B, 0, B))
    return p


def _elle(l, w, t, mat):
    P = [(0, 0), (w, 0), (w, t), (t, t), (t, w), (0, w)]
    V = [(x, 0, z) for x, z in P] + [(x, l, z) for x, z in P]
    F = [Faccia([(i + 1) % 6, i, 6 + i, 6 + (i + 1) % 6], mat) for i in range(6)] + [Faccia(range(6, 12), mat), Faccia(range(5, -1, -1), mat)]
    F[6].v.reverse(); F[7].v.reverse()
    return V, F


# ---------------------------------------------------------------- interni

def telaio_porta(mat, w=40.0, h=76.0, sp=4.0, d=8.0):
    m, t = box(sp, h + sp, d, mat, .4).senza("-y"), box(w - .01, sp, d, mat, .4)
    p = [m.a(-w / 2 - sp / 2), m.sx().a(w / 2 + sp / 2), t.a(0, h)]
    cop = box(3.4, h + sp, .8, mat, .25).senza("-y")
    return p + quattro(cop.a(w / 2 + sp - .4, 0, d / 2 + .2)) + [box(w + 2 * sp + 2.4, 3.4, 1, mat, .25).a(0, h + sp - .8, s * (d / 2 + .3)) for s in (-1, 1)]


def al_muro(p):
    """Porta: retro del telaio a z=0, anta aperta verso +Z col cardine a -X."""
    return [q.a(0, 0, 4.8) for q in p]


@arredo("porta_legno", "interni", 1.0)
def porta_legno():
    M = "legno 8a5f38 vernice=5b3b24 usura=.22 sporco=.4 lucido=.6"
    A = "legno 8a5f38 vernice=6a452a usura=.25 sporco=.45 lucido=.55 decal=porta"
    p = telaio_porta(M)
    O = "acciaio a08a52 ruv=.35 sporco=.4"
    an = [box(39.4, 75, 2.2, A, .25)]
    for z, s in ((1.5, 0), (-1.5, 180)):
        man = cil(1.5, .4, 10, O, .1).rx(90) + tubo([(0, 0, .3), (0, 0, 2), (-1, 0, 2.6), (-5.4, 0, 2.6)], .5, 6, O)
        q = man.sx() if not s else man.ry(180)
        an.append(q.a(-16.6, 35, .8 if not s else -.8))
    anta = somma(*an).a(-19.8, .3, 0)  # cardine in x=0
    p.append(anta.ry(90).a(-18.6, 0, 3.6))
    p += [cil(.6, 4, 6, O, .1).a(-19.6, y, 4.4) for y in (10, 38, 66)]
    return al_muro(p)


@arredo("porta_metallo", "interni", 1.0)
def porta_metallo():
    M, A = "vernice 4c5356 usura=.4 ruggine=.6 sporco=.6", "vernice 5f6f72 usura=.32 ruggine=.6 sporco=.6 decal=porta_metallo"
    F = "acciaio 8c8e90 sporco=.5"
    p = telaio_porta(M)
    an = [box(39.4, 75, 2.6, A, .3)]
    bar = tubo([(-15, 34, 1.2), (-15, 34, 3.4), (15, 34, 3.4), (15, 34, 1.2)], .8, 6, "vernice a3382c usura=.4 sporco=.4", tappi=False)
    an += [bar, box(4, 7, 1.6, F, .3).a(-15.5, 30.6, 1.6), box(4, 7, 1.6, F, .3).a(15.5, 30.6, 1.6)]
    an += [box(3, 9, .5, F, .1).a(-16.2, 30, -1.5), tubo([(-16, 35, -1.5), (-16, 35, -3.6), (-11, 35, -3.6)], .55, 6, F)]
    an += [box(12, 2.4, 2, F, .3).a(-11, 71, 1.8)]
    p.append(somma(*an).a(-19.8, .3, 0).ry(90).a(-18.4, 0, 3.6))
    p += [cil(.7, 5, 6, F, .1).a(-19.6, y, 4.4) for y in (10, 38, 66)]
    return al_muro(p)


@arredo("finestra", "interni", 1.1, muro=True)
def finestra():
    M = "legno 9a8058 vernice=d3cdbb usura=.28 sporco=.6"
    p = [box(46, 3, 7.4, "pietra b9b3a4 grana=.6 sporco=.7", .5).a(0, 0, 3.7).senza("-z")]
    st, tr = box(3.4, 46, 3.6, M, .4).senza("-z"), box(33.7, 3.4, 3.6, M, .4).senza("-z")
    p += specchi(st.a(18.6, 3, 1.8)) + [tr.a(0, 45.6, 1.8), tr.a(0, 3, 1.8)]
    p.append(superficie([[(x, y, .6) for x in (-17, 0, 17)] for y in (6, 46)], "vetro 141b20 sporco=.55 decal=finestra"))
    an = somma(box(2.4, 39.4, 1.8, M, .3).a(1.3, 6.3), box(2.4, 39.4, 1.8, M, .3).a(15.7, 6.3), box(12.2, 2.4, 1.8, M, .3).a(8.5, 6.3), box(12.2, 2.4, 1.8, M, .3).a(8.5, 43.3), box(12.2, 1.4, 1.2, M, .2).a(8.5, 30))
    p += specchi(an.a(0, 0, 1.5)) + [box(2, 40, 1, M, .3).a(0, 6, 2.6), box(1, 4, 1.4, "acciaio 9a8a5a", .3).a(0, 22, 3.4)]
    return p


@arredo("persiana", "interni", 1.0, muro=True)
def persiana():
    M = "legno 8c7752 vernice=3f5f4e usura=.4 sporco=.6 lucido=.6"
    f = [box(2.6, 47, 1.8, M, .3).a(1.3), box(2.6, 47, 1.8, M, .3).a(18.7)] + [box(15, 3, 1.8, M, .3).a(10, y) for y in (0, 22, 44)]
    st = box(15, 2.7, .5, M).rx(-38)
    f += [st.a(10, 3.4 + 2.35 * i, .1) for i in range(8)] + [st.a(10, 25.4 + 2.35 * i, .1) for i in range(8)]
    an = somma(*f)
    p = [an.ry(-24).a(-20.6, 0, 1.4), an.sx().a(20.6, 0, 1.4)]
    F = "vernice 26292a ruggine=.8 usura=.5"
    p += [box(3.4, 1, .6, F, .1).a(19.4, y, 2.7) for y in (5, 40)] + [cil(.5, 2.4, 6, F).a(s * 20.8, y, 1.3) for s in (-1, 1) for y in (4.4, 39.4)]
    return p


@arredo("scrivania", "interni", 1.0)
def scrivania():
    L, G = "legno a98a62 usura=.3 sporco=.3 grigio=.05 lucido=.5 vena=.5", "vernice 4a4e52 usura=.3 ruggine=.2 sporco=.35"
    N, S = "plastica 1f2022 ruv=.4 sporco=.35", "vetro 0c0f12 sporco=.3 decal=schermo"
    p = [box(50, 1.3, 25, L, .25).a(0, 21.9)]
    ga = box(2, 21, 2, G, .2).senza("-y", "+y")
    p += [ga.a(-23, 0, z) for z in (-10.5, 10.5)] + [box(2, 1.6, 21, G, .2).a(-23, 19.6), box(44, 11, .7, G, .1).a(0, 9, -10)]
    p.append(box(14, 21.4, 22, "vernice 6b6f72 usura=.28 ruggine=.2 sporco=.35 decal=cassettiera", .3).a(16.5, .5).senza("-y"))
    man = tubo([(-3, 0, 0), (-3, 0, 1), (3, 0, 1), (3, 0, 0)], .3, 5, "acciaio a5a7a9", tappi=False)
    p += [man.a(16.5, y, 11) for y in (18.4, 12.4, 5)]
    # monitor, tastiera, fogli
    p += [box(9, .5, 6.5, N, .2).a(-6, 23.2, -5), box(1.6, 5, 1, N, .2).a(-6, 23.6, -6.5), box(19, 11.4, 1.4, N, .35).a(-6, 27, -5.5)]
    p.append(superficie([[(x, y, -4.77) for x in (-14.8, 2.8)] for y in (27.8, 37.8)], S))
    p += [box(14, .7, 4.8, "plastica 2a2b2d ruv=.6 sporco=.3 decal=tastiera", .2).a(-6, 23.2, 5), box(2, 1, 3.4, N, .4).a(4.5, 23.2, 5.5)]
    p += [box(6.4, .7, 9, "cartone d9d5c8 sporco=.15 decal=foglio", 0).ry(-14).a(15, 23.2, 3), cil(1.3, 3, 10, "ceramica b9c3c4", .15).a(12, 23.2, -7)]
    return p


@arredo("sedia", "interni", 1.3)
def sedia():
    S, N, F = "stoffa 33383f trama=3 pieghe=.12 sporco=.45", "plastica 1c1d1f ruv=.5 sporco=.5", "acciaio 8e9093 ruv=.3 sporco=.4"
    p = []
    raz = tubo([(0, 3.6, 1), (0, 3.0, 5.5), (0, 2.4, 9.6)], [1.1, .85, .6], 5, N)
    rot = cil(1.0, 1.4, 8, N, .2, sotto=True).rz(90).a(.7, 1, 9.6) + box(.9, 1.4, 1.2, N, .2).a(0, 1.2, 9.6)
    for g in range(0, 360, 72): p += [raz.ry(g), rot.ry(g)]
    p += [cil(1.3, 6, 10, N).a(0, 3), cil(.8, 5, 8, F).a(0, 8.5), box(8, 1.4, 8, N, .4).a(0, 12.6)]
    p.append(box(16.4, 2.6, 15.6, S, 1.1).a(0, 13.8, .6))
    sch = superficie([[(x * w, y, -7.6 - .13 * (y - 24) ** 2 / 9 + .012 * (x * w) ** 2 + .9 * sin((y - 17) / 5)) for x in (-1, -.55, 0, .55, 1)] for y, w in ((18.4, 6), (19.4, 7.2), (24, 7.8), (29, 7.4), (32.4, 6.6), (33.6, 5))], S)
    ret = Parte([Vector((v.x, v.y, v.z - 1.7 + .012 * v.x ** 2 * .3)) for v in sch.V], [f.copia() for f in sch.F])
    for f in ret.F: f.v.reverse(); f.uv = f.uv[::-1]; f.loc = f.loc[::-1]; f.uid = next(forme._id); f.isola = -f.isola; f.mat = N
    p += [sch, ret, _bordo(sch, ret, 6, 5, N)]
    p.append(tubo([(0, 13.2, -3), (0, 13.4, -9), (0, 16, -11), (0, 24, -10.6)], [.9, .9, .85, .8], 6, N))
    br = tubo([(0, 13.6, -2), (2.2, 14, -1.6), (2.8, 16, -1.2), (2.8, 21.4, -1)], .75, 6, N).a(7) + box(2.4, 1.2, 9.6, N, .5).a(9.8, 21.4, .4)
    return p + specchi(br)


def _bordo(a, b, R, C, mat):
    """Striscia che unisce il contorno di due griglie uguali."""
    giro = [(0, j) for j in range(C)] + [(i, C - 1) for i in range(1, R)] + [(R - 1, j) for j in range(C - 2, -1, -1)] + [(i, 0) for i in range(R - 2, -1, -1)]
    return superficie([[b.V[i * C + j] for i, j in giro], [a.V[i * C + j] for i, j in giro]], mat)


@arredo("scaffale", "interni", .95)
def scaffale():
    V, C = "vernice 5c6468 usura=.4 ruggine=.5 sporco=.5", ["cartone a8865c decal=scatola", "cartone 9b7a50 sporco=.5 decal=scatola"]
    mont = box(1.5, 66, 1.5, V, .1).senza("-y")
    p = quattro(mont.a(20.6, 0, 7.4))
    rip = box(41, 1.4, 15.4, V, .15)
    ys = (3, 18.4, 33.8, 49.2, 64)
    p += [rip.a(0, y) for y in ys]
    dg = box(1, 48, .3, V).rz(40).a(15.4, 6, -8.1)
    p += [dg, dg.sx()]
    s1, s2, s3 = box(14, 10, 12, C[0], .15), box(10, 7.4, 11, C[1], .15), box(11, 12, 12.4, C[1], .15)
    p += [s1.a(-12, 4.4, .3), s3.ry(4).a(4, 4.4, 0), s2.ry(-6).a(-14, 19.8, .5), s1.ry(182).a(1, 19.8, 0), s2.a(14.6, 19.8, .2), s3.ry(178).a(-10, 35.2, 0), s2.ry(3).a(11, 35.2, 0), s1.ry(-3).a(9, 50.6, 0)]
    B, T = "vernice 7a3b2a usura=.4 sporco=.5", "acciaio 9c9ea0 sporco=.4"
    lat = tornio([(3, 0), (3, 7), (2.7, 7.3), (0, 7.3)], 12, B)
    p += [lat.a(-15, 50.6, 1), lat.ry(80).a(-8.4, 50.6, -1), lat.ry(200).a(2.4, 35.2, 2)]
    return p


@arredo("armadietto", "interni", 1.0)
def armadietto():
    V = "vernice 566f78 usura=.38 ruggine=.55 sporco=.5"
    p = [box(33, 58, 15.5, V, .4).a(0, 3, -.4), box(32, 3, 14.4, "gomma 1f2021").a(0, 0, -.6).senza("-y", "+y")]
    a = [box(10.4, 55, .9, V + " decal=armadietto", .25).senza("-z") for _ in range(3)]
    for i, x in enumerate((-10.8, 0, 10.8)):
        p.append(a[i].a(x, 4.5, 7.5)); p.append(box(1.2, 4, .9, "acciaio 8c8e90 sporco=.4", .2).a(x + 3.7, 31, 8.2))
        p.append(box(.9, 1.6, .5, "acciaio b0902c ruv=.35", .1).a(x + 3.7, 29.4, 8.6) if i != 1 else box(4, 1.6, .2, "tinta e2ded0").a(x, 47, 8))
    return p


@arredo("server", "interni", 1.05)
def server():
    N = "vernice 26282b usura=.22 ruggine=.1 sporco=.3 lucido=.5"
    p = [box(19.6, 61, 30, N, .4).a(0, 1.5, -.6).senza("-y"), box(18, 1.5, 28, "gomma 121213").a(0, 0, -.6).senza("-y", "+y")]
    p.append(superficie([[(x, y, 14.45) for x in (-8.3, 8.3)] for y in (4, 60)], "plastica 17181a sporco=.2 decal=server"))
    m = box(1.4, 60, 1.6, N, .2)
    p += specchi(m.a(9.0, 2, 15)) + [box(19.6, 2, 1.6, N, .2).a(0, y, 15) for y in (1.6, 60.4)]
    # maniglie dei moduli
    h = box(.6, 2.2, .8, "acciaio 8c8e90 sporco=.2", .1)
    for y in (6, 10.5, 15, 24, 28.5, 33, 42, 46.5): p += [h.a(-7.6, y, 14.8), h.a(7.6, y, 14.8)]
    cav = ["2d5f8a", "a3412f", "8a8a3a", "2d5f8a"]
    for i, c in enumerate(cav):
        x = -5 + 3.2 * i
        p.append(tubo([(x, 39.4, 14.4), (x + .2, 39, 16), (x + 1.4, 36.4, 16.3), (x + 2.8, 38, 16.1), (x + 3.4, 39.4, 14.4)], .22, 4, f"tinta {c} sporco=.1", tappi=False))
    return p


@arredo("divano", "interni", 1.05)
def divano():
    S = "pelle 5a4030 sporco=.45"
    p = [box(62, 8.5, 25, S, 1).a(0, 2.6, .5).senza("-y"), box(62, 17, 7.5, S, 1.8).rx(-8).a(0, 9, -9.6)]
    br = box(7.6, 13, 27, S, 2).a(0, 6, .6)
    p += [br.a(-28.6), br.sx().a(28.6)]
    cus = [box(24.4, 4.8, 20, S, 1.5), box(24.4, 4.8, 20, S, 1.5)]
    def gonfia(v): v.y += .5 * cos(v.x / 12.2 * 1.3) * (v.y > 2); return v
    p += [cus[0].deforma(gonfia).a(-12.3, 10.2, 3), cus[1].deforma(gonfia).a(12.3, 10.2, 3)]
    sch = [box(24.2, 13, 5.4, S, 1.7), box(24.2, 13, 5.4, S, 1.7)]
    p += [sch[0].rx(-13).a(-12.3, 14, -5.4), sch[1].rx(-13).a(12.3, 14, -5.4)]
    p += quattro(cil(1.1, 3, 8, "legno 4a3220").a(27, 0, 9.5))
    return p


@arredo("letto", "interni", 1.0)
def letto():
    F, M = "vernice 5d6660 usura=.45 ruggine=.6 sporco=.5", "stoffa c9c3b0 trama=3 pieghe=.6 sporco=.5 colore2=8d9aa0 passo=5 asse=X"
    C = "stoffa 5f6650 trama=1.6 pieghe=1.7 sporco=.45"
    p = [box(27.6, 5.4, 61, M, 1.4).a(0, 11)]
    # coperta che scende sui lati
    zs = [30.8, 22, 12, 2, -8, -10]
    prof = [(-15, 5.6), (-14.7, 10.5), (-14.3, 15.6), (-12.6, 17), (0, 17.4), (12.6, 17), (14.3, 15.6), (14.7, 10.5), (15, 5.6)]
    g = [[(x * (1 + .012 * sin(j * 2.1 + i)), y + (.35 * sin(j * 1.7 + i * 1.3) if 0 < i < 8 else .9 * sin(j * 1.3)) - (1.2 if j == 5 else 0), z) for i, (x, y) in enumerate(prof)] for j, z in enumerate(zs)]
    p.append(superficie(g, C))
    p.append(superficie([[(x, min(y, 7 + .2 * i), 31.2) for i, (x, y) in enumerate(prof)], [(x, y, 30.8) for x, y in prof]], C))
    cu = box(19, 4.2, 11, "stoffa d6d2c4 trama=3 pieghe=1.2 sporco=.4", 1.6)
    def cuscino(v): k = 1 - (abs(v.x) / 9.5) ** 3 * .5; v.y = 2.1 + (v.y - 2.1) * k; return v
    p.append(cu.deforma(cuscino).ry(3).a(0, 16, -22))
    for z, h in ((-32, 32), (32, 24)):
        p += [tubo([(-14.4, 0, z), (-14.4, h - 3, z), (-12, h, z), (12, h, z), (14.4, h - 3, z), (14.4, 0, z)], .95, 8, F)]
        b = tubo([(0, 9, z), (0, h, z)], .5, 5, F, tappi=False)
        p += [b.a(x) for x in (-8, -2.7, 2.7, 8)] + [tubo([(-14.4, 9, z), (14.4, 9, z)], .7, 6, F, tappi=False)]
    p += specchi(box(1.2, 3, 64, F, .15).a(13.8, 8.4)) + [box(27, .6, 62, F).a(0, 10.3)]
    return p


@arredo("lavello", "interni", 1.0)
def lavello():
    B, X = "legno 9a8a6a vernice=c2c0b4 usura=.25 sporco=.55 decal=mobiletto", "acciaio b4b8bb ruv=.26 sporco=.35"
    p = [box(40, 24.5, 18, B, .3).a(0, 3, -.4).senza("-y", "+y"), box(38, 3, 16, "gomma 222222").a(0, 0, -1).senza("-y", "+y")]
    # piano con vasca incavata
    x0, x1, z0, z1, y = -17, 1, -6.2, 6.2, 28
    def q(pts): return Parte(pts, [Faccia(range(4), X)])._finita()
    p += [box(41.4, 1.2, 1, X, .2).a(0, 26.8, 9.6), box(41.4, 3.6, .8, X, .2).a(0, 26.8, -9.4)]
    p += [q([(-20.7, y, 9.6), (20.7, y, 9.6), (20.7, y, z1), (-20.7, y, z1)]), q([(-20.7, y, z0), (20.7, y, z0), (20.7, y, -9.4), (-20.7, y, -9.4)]),
          q([(-20.7, y, z1), (x0, y, z1), (x0, y, z0), (-20.7, y, z0)]), q([(x1, y, z1), (20.7, y, z1), (20.7, y, z0), (x1, y, z0)])]
    yb, r = 21, 1.4
    p += [q([(x0, y, z0), (x1, y, z0), (x1 - r, yb, z0 + r), (x0 + r, yb, z0 + r)][::-1]), q([(x0, y, z1), (x1, y, z1), (x1 - r, yb, z1 - r), (x0 + r, yb, z1 - r)]),
          q([(x0, y, z0), (x0, y, z1), (x0 + r, yb, z1 - r), (x0 + r, yb, z0 + r)]), q([(x1, y, z0), (x1, y, z1), (x1 - r, yb, z1 - r), (x1 - r, yb, z0 + r)][::-1]),
          q([(x0 + r, yb, z1 - r), (x1 - r, yb, z1 - r), (x1 - r, yb, z0 + r), (x0 + r, yb, z0 + r)])]
    p += specchi(q([(20.7, 26.8, 9.6), (20.7, 26.8, -9.4), (20.7, y, -9.4), (20.7, y, 9.6)]))
    p.append(cil(1.5, .15, 10, "acciaio 55585a").a(-8, yb, 0))
    ner = box(.8, .35, 11, X, .1)
    p += [ner.a(4.5 + 2.7 * i, 28, 0) for i in range(6)]
    R = "acciaio c4c8ca ruv=.14 sporco=.25"
    p += [cil(1.6, 1, 10, R, .2).a(-8, 28, -7.6), tubo([(-8, 29, -7.6), (-8, 36, -7.6), (-8, 37.8, -6.4), (-8, 38, -4), (-8, 37, -1.8), (-8, 35.6, -1.6)], .6, 8, R)]
    p += [tubo([(-8, 30.4, -7.6), (-5.4, 31.4, -7.4), (-3.8, 32.6, -7.2)], .4, 6, R)]
    man = tubo([(0, -3, 0), (0, -3, 1.2), (0, 3, 1.2), (0, 3, 0)], .32, 5, R, tappi=False)
    p += [man.a(x, 20, 8.6) for x in (-2.2, 2.2)]
    return p
