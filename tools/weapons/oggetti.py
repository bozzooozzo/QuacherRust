"""Granate, proiettili, bossoli, oggetti a terra e mani."""
from forme import *
import mani

USURA = {"mani": .5, "medico": .3, "incendiaria": .3, "fumogena": .4, "razzo": .3}
RAGGIO = {"pedana": .3, "medico": .15, "giubbotto": .2, "munizioni": .12, "razzo": .1}
LATO = {"frammentazione": 512, "flash": 512, "fumogena": 512, "incendiaria": 512, "esca": 512, "razzo": 256, "colpo40": 256, "bossolo": 128, "cartuccia": 128, "chiodo": 128,
        "medico": 512, "giubbotto": 512, "munizioni": 512, "pedana": 512, "mani": 1024}


def spoletta(y, r=1.35, leva=7.5, fuori=2.6):
    """Testa con leva a molla, spina e anello: comune a tutte le granate."""
    giro([(y - .6, r), (y + .3, r), (y + .5, r * .8), (y + 1.6, r * .8), (y + 1.9, r * .55), (y + 1.9, 0)], "alluminio", asse='y', lati=16)
    prof([(-.9, y + 1.0), (-1.0, y + 2.3), (1.4, y + 2.4), (fuori, y + 1.5), (fuori + .25, y - .6), (fuori + .15, y - leva), (fuori - .1, y - leva), (fuori, y - .6), (fuori - .25, y + 1.3), (1.2, y + 2.0), (-.6, y + 1.9), (-.6, y + 1.0)], 1.5, "acciaio", bevel=.06)
    cil(-1.4, 1.4, .16, "acciaio", y=y + 1.3, z=.2, asse='x', lati=6, smusso=.03)
    tubo([(-1.6, y + 1.3 + 1.25 * math.sin(math.tau * k / 14) - 1.0, .2 + 1.25 * math.cos(math.tau * k / 14)) for k in range(14)], .13, "acciaio", 6, chiuso=True)


def frammentazione():
    pr = [(-4.6, 0), (-4.6, 1.4), (-4.3, 1.9)]
    for i in range(5):
        a0, a1 = -62 + i * 25, -62 + i * 25 + 19
        for a in (a0, a0 + 2, (a0 + a1) / 2, a1 - 2, a1):
            rr = 1.0 if a not in (a0, a1) else .93
            pr.append((4.4 * math.sin(math.radians(a)) - .1, 3.1 * math.cos(math.radians(a)) * rr))
    pr += [(4.3, 1.5), (4.8, 1.3), (4.8, 0)]
    o = giro(pr, "verde", asse='y', lati=24)
    for v in o.data.vertices:  # solchi verticali
        a = math.atan2(v.co.y, v.co.x) * 8 / math.tau
        if abs(a - round(a)) < .1 and abs(v.co.z) < 4:
            v.co.x *= .93
            v.co.y *= .93
    spoletta(5.2, 1.3, 8.4, 3.0)
    return []


def flash():
    c = cil(-5.4, 4.2, 1.95, "acciaio", asse='y', lati=20, smusso=.15)
    for j in range(4):
        for k in range(6):
            o = cil(1.7, 1.99, .52, "nero", y=-3.8 + j * 2.1, asse='z', lati=8, smusso=0)
            ruota(o, 'y', 60 * k + 30 * (j % 2))
    for a, b in ((-6.6, -5.2), (4.0, 5.4)):
        cil(a, b, 2.35, "anodizzato", asse='y', lati=6, smusso=.2)
    spoletta(6, 1.2, 8.2, 2.7)
    return []


def lattina(corpo, fascia, testo, nervature):
    pr = [(-7.2, 0), (-7.2, 2.7), (-6.9, 3.05)]
    if nervature:
        for i in range(4):
            y = -5.6 + i * 1.0
            pr += [(y, 3.05), (y + .15, 2.8), (y + .55, 2.8), (y + .7, 3.05)]
    pr += [(4.7, 3.05), (5.0, 3.2), (5.4, 3.2), (5.6, 3.0), (5.7, 1.4), (5.7, 0)]
    giro(pr, corpo, asse='y', lati=24)
    giro([(1.6, 1.5), (1.6, 3.12), (3.6, 3.12), (3.6, 1.5)], fascia, asse='y', lati=24)
    for k in range(6):
        o = cil(5.55, 5.76, .4, "nero", x=2.1, asse='y', lati=8, smusso=0)
        ruota(o, 'y', 60 * k)
    spoletta(6.2, 1.35, 9.4, 3.5)
    return [(testo, -1, 0, -.4, 3.8, .8, (.42, .42, .36), None)]


def fumogena():
    return lattina("polimero_verde", "bianco", "FUMO  HC", False)


def incendiaria():
    return lattina("anodizzato", "rosso", "INC  TH3", True)


def esca():
    loft([(-6, 0, 0, 4.6, 4.6, 5), (-5.6, 0, 0, 5.2, 5.2, 5), (3.8, 0, 0, 5.2, 5.2, 5), (4.6, 0, 0, 4.2, 4.2, 4)], "polimero_sabbia", asse='y', n=20)
    for l in (-1, 1):
        cil(l * 2.5, l * 2.75, 1.75, "polimero", y=-2.8, asse='x', lati=18)
        for i in range(5):
            box((l * 2.76, -4.0 + i * .6, 0), (.12, .26, 2.6 - abs(i - 2) * .45), "nero", 0)
        box((l * 2.6, 1.6, 0), (.3, 1.7, 3.4), "polimero", .1)
    box((0, 1.6, 2.6), (3.0, 2.2, .3), "polimero", .1)
    cil(4, 9.2, .2, "gomma", x=-1.7, z=-1.4, asse='y', lati=6)
    spoletta(5, 1.2, 7.6, 3.0)
    return [("ESCA AUDIO", -1, 0, 3.1, 4.2, .7, (.05, .04, .03), ("polimero_sabbia",))]


def razzo():
    giro([(-22, 1.6), (-20, 2.6), (-18, 3.6), (8, 3.6), (9, 4.1), (18, 4.1), (22, 3.6), (27, 2.2), (30, .8), (30.4, 0)], "verde", lati=14)
    giro([(-22.4, 0), (-20.4, 1.0), (-20.4, 1.7), (-22.6, 1.8), (-22.6, 1.4)][::-1], "acciaio", lati=12)
    giro([(9.6, 2), (9.6, 4.2), (11.4, 4.2), (11.4, 2)], "giallo", lati=14)
    for k in range(4):
        o = prof([(-20, 3), (-22, 9), (-18, 9), (-12, 3)], .5, "acciaio", bevel=.1)
        o.data.transform(Matrix.Identity(4))
        ruota(o, 'z', 90 * k + 45)
    return []


def colpo40():
    giro([(-4.6, 0), (-4.6, 1.8), (-4.2, 2.0), (-.6, 2.0), (-.4, 2.15), (1.2, 2.15), (1.6, 2.0), (3.4, 1.7), (4.8, .9), (5.1, 0)], "alluminio", lati=14)
    giro([(1.4, 2.02), (1.6, 2.1), (3.4, 1.76), (4.9, .92), (5.2, 0)], "giallo", lati=14)
    return []


def bossolo():
    giro([(-2.2, 0), (-2.2, .46), (-2.0, .48), (-1.9, .4), (-1.7, .48), (1.2, .46), (1.6, .33), (2.2, .33), (2.2, .26), (1.0, .26), (1.0, 0)], "ottone", lati=8)
    return []


def cartuccia():
    giro([(-3, 0), (-3, 1.05), (-2.8, 1.08), (-2.7, 1.0), (-1.6, 1.0)], "ottone", lati=10)
    giro([(-1.6, .98), (3, .98), (3, .8), (0, .8), (0, 0)], "rosso", lati=10)
    return []


def chiodo():
    giro([(-3.6, 0), (-3.6, .5), (-3.4, .5), (-3.3, .2), (3, .2), (3.8, 0)], "acciaio", lati=6)
    return []


def medico():
    """Valigetta medica in polimero, coperchio, cerniere, fascia rossa e croce piccola. Origine a terra."""
    for l, (a, b) in enumerate(((0, 6.6), (6.9, 11.4))):
        prof([(-12, a + .8), (-11.2, a), (11.2, a), (12, a + .8), (12, b - .8), (11.2, b), (-11.2, b), (-12, b - .8)], 34, "polimero_bianco", bevel=1.0, seg=2)
    box((0, 6.75, 0), (33.6, .5, 23.6), "gomma", 0)
    for x in (-13, 13):
        prof([(-12.15, .3), (12.15, .3), (12.15, 11.2), (11.4, 11.7), (-11.4, 11.7), (-12.15, 11.2)], 2.2, "polimero_bianco", x=x, bevel=.4)
    for x in (-9, 9):
        box((x, 6.8, 12.1), (3.2, 4.4, .9), "alluminio", .25)
        box((x, 5.6, 12.6), (2.4, 1.4, .5), "acciaio", .15)
        cil(x - 2, x + 2, .6, "acciaio", y=6.8, z=-12.1, asse='x', lati=8)
    tubo([(-5, 7.6, 12.2), (-5, 8, 14.2), (-4, 8, 15.2), (4, 8, 15.2), (5, 8, 14.2), (5, 7.6, 12.2)], .8, "gomma", 8)
    box((0, 11.45, 0), (8.6, .3, 8.6), "bianco", .1)
    box((0, 10.8, 0), (6.2, 2, 2.0), "rosso", .05)
    for z in (-2.05, 2.05):
        box((0, 10.8, z), (2.0, 2, 2.1), "rosso", .05)
    box((0, 3.4, 11.4), (20, 1.6, 1.4), "rosso", .08)
    return []


def giubbotto():
    """Giubbotto portapiastre in piedi: davanti verso +Z, origine a terra."""
    def pannello(z, verso):
        prof([(-12, 0), (12, 0), (14.5, 4), (15, 16), (12, 21), (11, 27), (7.2, 31.4), (4.6, 28), (-4.6, 28), (-7.2, 31.4), (-11, 27), (-12, 21), (-15, 16), (-14.5, 4)], 2.6, "cordura", asse='z', dove=z, bevel=1.0, seg=2)
        prof([(-10, 6), (10, 6), (11, 8), (11, 21), (8, 26), (-8, 26), (-11, 21), (-11, 8)], 1.6, "cordura", asse='z', dove=z + verso * 1.6, bevel=.7)
    pannello(5.5, 1)
    pannello(-5.5, -1)
    for l in (-1, 1):
        tubo([(l * 7.4, 30, 5.6), (l * 7.6, 33.4, 3), (l * 7.6, 34, 0), (l * 7.6, 33.4, -3), (l * 7.4, 30, -5.6)], 1.5, "cordura", 8, piatto=1.6)
        box((l * 14.2, 9, 0), (1.6, 11, 12), "cordura", .5)
    for i in range(3):
        x = -7.4 + i * 7.4
        box((x, 6.2, 9.4), (6.4, 9.6, 3.2), "cordura", .6)
        box((x, 11.2, 9.7), (6.6, 2.6, 3.6), "tessuto", .5)
        box((x, 9.6, 11.5), (2.2, 2.6, .3), "gomma", .1)
    for y in (15.6, 18.2, 20.8, 23.4):
        box((0, y, 8.05), (18.5 - max(0, y - 20) * .9, 1.3, .35), "tessuto", .08)
    box((-6.2, 25.2, 8.0), (5, 2.2, .5), "polimero_sabbia", .1)
    cil(8, 10.4, .8, "polimero", x=8.6, y=22.4, z=0, lati=8)
    return []


def munizioni():
    """Cassetta di lamiera aperta con cartucce a vista. Origine a terra."""
    c = prof([(-9, .6), (-8.4, 0), (8.4, 0), (9, .6), (9, 14.4), (-9, 14.4)], 28, "verde", bevel=.35)
    taglia(c, box((0, 9.4, 0), (26.6, 12, 16.6), "nero", 0))
    for y in (4, 10.4):
        prof([(-9.35, y), (9.35, y), (9.35, y + .9), (-9.35, y + .9)], 28.6, "verde", bevel=.3)
    # coperchio ribaltato dietro
    prof([(-9.4, 13.8), (-10.2, 14.4), (-15.4, 30.6), (-14.4, 31.6), (-12.6, 31.0), (-8.6, 15.2)], 28.8, "verde", bevel=.35)
    cil(-14, 14, .55, "acciaio", y=14.4, z=-9.4, asse='x', lati=8)
    for l in (-1, 1):
        tubo([(l * 14.1, 10, -3), (l * 15.4, 9, -3), (l * 15.6, 7, -2.6), (l * 15.6, 7, 2.6), (l * 15.4, 9, 3), (l * 14.1, 10, 3)], .4, "acciaio", 6)
    box((0, 11.4, 9.4), (4, 3.6, .7), "acciaio", .2)
    # file di cartucce e due caricatori
    for i in range(9):
        for k in range(2):
            x = -11.4 + i * 1.75
            giro([(6, .74), (12.6, .74), (13.4, .5), (14.4, .5)], "ottone", x, 0, -5.4 + k * 1.9, 8, 'y')
            giro([(14.4, .46), (15.6, .3), (16.4, .05), (16.4, 0)], "rame", x, 0, -5.4 + k * 1.9, 8, 'y')
    for i in range(4):
        giro([(7, 1.15), (12.6, 1.15), (12.8, 0)], "rosso", -10.6 + i * 3.2, 0, 3.4, 10, 'y')
        giro([(12.4, 1.2), (13.8, 1.2), (14, 1.0), (14, 0)], "ottone", -10.6 + i * 3.2, 0, 3.4, 10, 'y')
    for i in range(2):
        box((6.4 + i * 3.8, 12.2, -1), (2.6, 9.6, 6.6), "polimero", .4)
        box((6.4 + i * 3.8, 17.2, -1), (2.9, .9, 7), "polimero", .25)
    return []


def pedana():
    """Pedana di lancio pneumatica 230 x 230, alta 16 cm. Origine a terra; parte mobile = piatto."""
    prof([(-115, 0), (115, 0), (108, 7), (-108, 7)], 216, "acciaio", bevel=1.2)
    for l in (-1, 1):
        prof([(l * 108, 0), (l * 115, 0), (l * 108, 7)], 230, "acciaio", asse='z', bevel=.8)
        box((l * 100, 7.6, 0), (12, 2.4, 200), "giallo", .6)
        box((0, 7.6, l * 100), (188, 2.4, 12), "giallo", .6)
        for k in (-1, 1):
            cil(7, 11, 5, "acciaio", x=l * 100, z=k * 100, asse='y', lati=6, smusso=.6)
        cil(-60, 60, 3.6, "anodizzato", x=l * 86, y=6.6, asse='z', lati=10)
    parte("mobile")
    box((0, 10, 0), (164, 5, 164), "alluminio", 1.4, 2)
    for i in range(-4, 5):
        box((i * 17, 13, 0), (7, 1.6, 146), "gomma", .5)
    for l in (-1, 1):
        for k in (-1, 1):
            cil(12, 14, 3.4, "acciaio", x=l * 76, z=k * 76, asse='y', lati=6, smusso=.4)
    parte("luce")
    for l in (-1, 1):
        box((l * 90.6, 8.2, 0), (2.4, 1.6, 150), "luce_blu", 0)
        box((0, 8.2, l * 90.6), (150, 1.6, 2.4), "luce_blu", 0)
    parte("")
    return []


OGGETTI = {f.__name__: f for f in (frammentazione, flash, fumogena, incendiaria, esca, razzo, colpo40, bossolo, cartuccia, chiodo, medico, giubbotto, munizioni, pedana)} | mani.MANI
