"""Le 12 armi. Misure in cm da docs/ARMI.md. Ogni funzione riempie le parti ("" corpo, "mobile", "luce", "vetro")."""
from forme import *


def reflex(z, y, lungo=4.2):
    """Mirino reflex: basetta, cornice aperta 3,4 x 2,9 cm centrata a quota y, torretta, lente nella parte `vetro`."""
    est = [(-2.35, -2.1), (-2.35, 1.2), (-1.7, 2.0), (1.7, 2.0), (2.35, 1.2), (2.35, -2.1)]
    dentro = [(-1.85, -1.5), (-1.85, .95), (-1.45, 1.5), (1.45, 1.5), (1.85, .95), (1.85, -1.5)]
    c = prof([(a, b + y) for a, b in est], lungo, "anodizzato", asse='z', dove=z + lungo / 2, bevel=.12)
    taglia(c, prof([(a, b + y) for a, b in dentro], lungo + 2, "anodizzato", asse='z', dove=z + lungo / 2, bevel=0))
    box((0, y - 2.45, z + lungo / 2), (3.3, .9, lungo + 1.2), "anodizzato", .12)
    cil(1.5, 2.75, .75, "anodizzato", y=y - 2.4, z=z + lungo / 2, asse='x', lati=10)
    cil(2.2, 3.0, .85, "gomma", y=y - .3, z=z + lungo * .55, asse='x', lati=10)
    vite(0, y + 2.0, z + lungo * .5, 1, .5, asse='y')
    vite(-2.35, y - .4, z + 1.2, -1, .3)
    vite(-2.35, y - .4, z + lungo - 1.2, -1, .3)
    parte("vetro")
    box((0, y, z + lungo - .6), (3.7, 3.0, .12), "vetro", 0)
    parte("")


def piccozza():
    loft([(-11.5, 0, 0, 2.6, 3.7), (-11, 0, 0, 3.2, 4.4), (-9, 0, 0, 3.1, 4.2), (-7, 0, 0, 2.6, 3.5), (0, 0, .15, 2.5, 3.4), (12, 0, .2, 2.4, 3.3), (28, 0, 0, 2.5, 3.5), (38, 0, 0, 2.7, 3.9), (47.4, 0, 0, 2.6, 3.7)], "frassino", e=2.2, n=14)
    for i in range(7):  # presa di gomma ad anelli
        giro([(-.95, 1.25), (-.8, 1.72), (.5, 1.72), (.75, 1.25)], "gomma", 0, .12, -5.2 + i * 2, 14).data.transform(Matrix.Diagonal((.86, 1, 1.08, 1)))
    cil(9.2, 10.4, 1.95, "acciaio", y=.2, lati=14)
    # occhio e testa forgiata
    prof([(38.6, -3), (39.6, -3.6), (46, -3.5), (47, -2.7), (47, 2.7), (46, 3.5), (39.6, 3.6), (38.6, 3)], 4.0, "acciaio", bevel=.45, seg=2)
    becco = [(39.8, -3.2), (40.1, -6), (40.0, -8.5), (39.5, -11.2), (38.6, -14), (37.3, -16.9), (35.7, -19.7), (34.3, -21.6), (34.9, -22.0), (37.2, -20.6), (39.6, -18.2), (41.6, -15.4), (43.2, -12.2), (44.4, -9), (45.2, -6), (45.6, -3.2)]
    o = prof(becco, 2.6, "acciaio", bevel=.35)
    for v in o.data.vertices:  # si assottiglia verso la punta
        t = max(0, min(1, (-v.co.z - 4) / 18))
        v.co.x *= 1 - .72 * t
    loft([(3.0, 0, 42.8, 2.6, 5.6, 4), (6, 0, 42.7, 2.8, 3.8, 4), (9, 0, 42.2, 4.6, 2.2, 4), (12, 0, 41.2, 7.2, 1.2, 4), (14.4, 0, 40.0, 8.6, .25, 4)], "acciaio", asse='y', n=12, liscia=35)
    box((0, 0, 47.5), (.5, 3.2, .5), "alluminio", .1)
    for y in (-2, 2):
        specchia(lambda l: vite(l * 2.0, y, 43, l, .55, sporge=.3))
    tubo([(0, .3, -10), (-1.9, -1.5, -11.5), (-1.6, -4.5, -12.5), (0, -6.5, -12.8), (1.6, -4.5, -12.5), (1.9, -1.5, -11.5)], .22, "cordura", 6, chiuso=True)
    return [("ACCIAIO C60  1.9 KG", -1, 42.8, 0, 6.2, .9, (.35, .34, .33), None)]


def schioppo():
    y = 6.2
    # calcio in noce con impugnatura a pistola
    loft([(-37.4, 0, -1.6, 3.9, 12.6, 3), (-34, 0, -1.2, 3.9, 11.8, 3), (-26, 0, .2, 3.7, 9.6, 2.8), (-17, 0, 1.6, 3.5, 7.2, 2.5), (-10, 0, 2.4, 3.3, 5.6, 2.4), (-5.5, 0, 2.5, 3.2, 5.6, 2.4), (-1, 0, 3.3, 3.1, 5.6, 2.4), (3.4, 0, 4.9, 3.2, 5.6, 2.8)], "noce", n=18)
    loft([(4.2, 0, 1.2, 3.0, 5.6, 2.4), (1.5, 0, .5, 3.1, 5.2, 2.4), (-2, 0, -.9, 3.0, 4.9, 2.4), (-5, 0, -2.2, 3.1, 5.0, 2.4), (-6.4, 0, -2.8, 2.9, 4.5, 2.4)], "noce", asse='y', n=16)
    loft([(-39.3, 0, -1.7, 3.6, 12.4, 3), (-39, 0, -1.7, 4.0, 12.9, 3), (-37.3, 0, -1.6, 4.0, 12.8, 3)], "gomma", n=18)
        # castello
    c = prof([(1.6, 3.0), (1.2, 5.4), (2.4, 8.2), (4.2, 9.0), (21.6, 9.0), (22.6, 8.4), (22.6, 2.9), (21, 2.5), (4, 2.5)], 3.7, "brunito", bevel=.5, seg=2)
    taglia(c, box((1.9, 6.9, 13.2), (1.5, 2.3, 7.6), "brunito", 0), box((0, 2.4, 15.2), (2.5, 1.4, 8.4), "brunito", 0))
    box((1.2, 6.9, 13.2), (.4, 2.0, 7.4), "cromo", .1)
    cil(15.6, 16.2, .55, "acciaio", x=1.45, y=6.9)
    specchia(lambda l: [vite(l * 1.85, 3.6, z, l, .36) for z in (6.6, 18.4)])
    paragrilletto(3.4, 11, 2.6, 3.2, "brunito")
    grilletto(7.3, 2.4)
    cil(-.3, .55, .5, "acciaio", x=0, y=9.0, z=3.6, asse='y')
    # canna, serbatoio, bindella
    giro([(20, 1.55), (26, 1.5), (30, 1.28), (57.4, 1.16)], "brunito", 0, 7.2)
    canna(56, 58, 1.24, .95, "brunito", 0, 7.2)
    cil(20, 51.5, 1.28, "brunito", y=4.3)
    giro([(51.4, 1.45), (52, 1.55), (53.6, 1.55), (54.3, 1.1), (54.5, .5), (54.5, 0)], "acciaio", 0, 4.3)
    prof([(49.2, 3.4), (49.2, 7.8), (50.4, 7.8), (50.4, 3.4)], 1.4, "brunito")
    box((0, 8.55, 41), (.75, .35, 32), "brunito", .05)
    for z in range(27, 58, 5):
        box((0, 8.2, z), (.5, .6, .8), "brunito", 0)
    cil(8.6, 9.25, .2, "ottone", y=0, z=56.6, asse='y', lati=8)
    slitta(5, 16, 8.95, "anodizzato", largo=1.9, alto=.4)
    parte("mobile")  # astina con rigature
    a = loft([(29.4, 0, 4.4, 4.2, 4.2, 2.8), (30.4, 0, 4.3, 4.9, 4.9, 2.8), (36, 0, 4.2, 5.1, 5.1, 2.8), (42, 0, 4.2, 4.9, 4.9, 2.8), (44.2, 0, 4.4, 4.0, 4.1, 2.8)], "noce", n=18)
    for i in range(6):
        loft([(31.6 + i * 1.8, 0, 4.1, 5.0, 4.9, 2.8), (32.0 + i * 1.8, 0, 4.1, 5.32, 5.25, 2.8), (32.7 + i * 1.8, 0, 4.1, 5.32, 5.25, 2.8), (33.1 + i * 1.8, 0, 4.1, 5.0, 4.9, 2.8)], "noce", n=18)
    specchia(lambda l: box((l * 1.35, 4.2, 25), (.35, 1.0, 10), "acciaio", .08))
    parte("")
    return [("VALMORA  CAL.12 / 76", -1, 13, 5.2, 8, .85, (.30, .29, .27), None), ("N. 20418", -1, 18.8, 7.4, 3, .55, (.30, .29, .27), None)]


def doppiacanna():
    loft([(-33.4, 0, -4.4, 3.8, 11.8, 3), (-28, 0, -3.4, 3.8, 10.4, 2.9), (-18, 0, -1.5, 3.5, 7.4, 2.5), (-9, 0, .1, 3.1, 4.9, 2.2), (-3, 0, 1.2, 2.9, 4.2, 2.2), (2, 0, 2.5, 3.2, 4.6, 2.4), (6, 0, 3.7, 4.2, 5.6, 3)], "noce_scuro", n=18)
    loft([(-35.4, 0, -4.7, 3.7, 11.8, 3), (-35, 0, -4.7, 4.0, 12.2, 3), (-33.3, 0, -4.4, 4.0, 12.1, 3)], "gomma", n=18)
    # bascula con piastre laterali
    prof([(4.6, 1.6), (4.2, 4.4), (6, 6.9), (13.2, 7.2), (14.6, 6.6), (14.6, 4), (18.4, 3.2), (18.4, 1.9), (12, 1.1), (7, 1.0)], 4.3, "acciaio", bevel=.45, seg=2)
    for l in (-1, 1):
        prof([(5.4, 2.4), (5.2, 4.6), (7, 6.0), (12, 6.2), (13.6, 4.8), (13, 2.6), (9, 1.9)], .5, "cromo", x=l * 2.2, bevel=.15)
        for z, yy in ((6.4, 3.4), (9.6, 5.4), (12.4, 3.6)):
            vite(l * 2.45, yy, z, l, .34)
        # cane esterno
        prof([(6.2, 5.2), (5.4, 7.2), (3.9, 8.2), (3.6, 9.0), (4.6, 8.9), (6.4, 8.4), (7.6, 9.2), (8.2, 8.7), (7.3, 7.0), (7.8, 5.2)], .7, "acciaio", x=l * 1.75, bevel=.14)
    loft([(5.6, 0, 7.4, 1.2, .8, 3), (8, .15, 7.6, 1.0, .7, 3), (10, .5, 7.7, 1.5, .8, 3)], "acciaio", n=10)
    paragrilletto(1.8, 11.4, 1.6, 3.5, "acciaio")
    grilletto(5.4, 1.4, lungo=2.4)
    grilletto(7.9, 1.4, lungo=2.4)
    for l in (-1, 1):
        giro([(12, 1.6), (18, 1.5), (30, 1.22), (45, 1.16)], "brunito", l * 1.27, 5.6)
        canna(43, 46.4, 1.17, .93, "brunito", l * 1.27, 5.6)
    box((0, 6.75, 29), (.9, .3, 33), "brunito", .06)
    box((0, 4.6, 29), (1.0, .4, 33), "brunito", .06)
    cil(6.8, 7.2, .2, "ottone", z=45.4, asse='y', lati=8)
    loft([(16, 0, 3.7, 4.4, 3.4, 2.8), (18, 0, 3.6, 5.0, 3.9, 2.8), (26, 0, 3.7, 4.9, 3.7, 2.7), (33, 0, 4.1, 4.2, 2.9, 2.6), (35.4, 0, 4.7, 3.2, 1.7, 2.4)], "noce_scuro", n=18)
    vite(0, 1.75, 25, -1, .55, asse='y')
    tubo([(0, -7.0, -26), (0, -9.2, -26.4), (0, -9.2, -24.4), (0, -6.4, -24)], .16, "acciaio", 6)
    return [("BRESCIOLA 1921", -1, 9.5, 3.5, 3.8, .6, (.10, .09, .08), None)]


def sparachiodi():
    y = 7.0
    impugnatura(4.6, 0, "gomma", 9.6, 1.6, 3.2, 4.6)
    prof([(-3.6, 2.9), (-4.2, 6), (5, 6), (6.6, 3.4), (3, 2.6)], 3.9, "polimero", bevel=.4)
    # testata, cilindro, flangia
    giro([(-7.6, 0), (-7.6, 3.4), (-7.0, 4.0), (-3.2, 4.3), (-2.8, 4.5), (-2.8, 4.7), (-1.4, 4.7), (-1.4, 4.1)], "polimero", 0, y, 0, 24)
    for k in range(9):  # feritoie di scarico
        a = math.radians(180 + 40 * k)
        o = box((0, y + 3.9, -5.2), (.75, .8, 2.6), "nero", 0)
        ruota(o, 'z', 40 * k, (0, y, 0))
    cil(-1.4, 16.4, 4.15, "giallo", y=y, lati=24, smusso=.25)
    giro([(16.4, 3.4), (16.4, 4.6), (18.2, 4.6), (18.6, 4.2), (20.2, 2.6), (20.2, 0)], "alluminio", 0, y, 0, 24)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        cx, cy = 3.95 * math.cos(a), y + 3.95 * math.sin(a)
        cil(15.6, 19.0, .55, "acciaio", x=cx, y=cy, lati=6)
        cil(-3.4, -.9, .55, "acciaio", x=cx * 1.03, y=y + (cy - y) * 1.03, lati=6)
    for z in (3.2, 8.4, 13.4):
        giro([(z, 4.1), (z + .15, 4.45), (z + .85, 4.45), (z + 1, 4.1)], "giallo", 0, y, 0, 24)
    slitta(-1, 9, y + 4.1, "anodizzato", largo=1.8)
    specchia(lambda l: box((l * 4.05, y + .4, 6.4), (.5, 3.4, 8.5), "polimero", .2))
    # naso guida e sicura
    box((0, y - .4, 23), (2.6, 3.6, 7), "alluminio", .3)
    cil(26, 33.4, 1.0, "acciaio", y=y, lati=12)
    canna(33, 34.4, .95, .36, "acciaio", 0, y, 12)
    # tamburo dei chiodi con sportello
    cil(-2.6, 2.6, 5.4, "polimero", y=-3.6, z=16.6, asse='x', lati=24, smusso=.35)
    for l in (-1, 1):
        giro([(l * 2.5, 4.6), (l * 2.9, 4.6), (l * 2.9, 4.0), (l * 2.65, 3.8), (l * 2.65, 2.2), (l * 2.95, 2.0), (l * 2.95, 0)], "polimero", 0, -3.6, 16.6, 24, 'x')
        for k in range(8):
            o = box((l * 2.72, -3.6 + 3.0, 16.6), (.25, 1.5, .5), "alluminio", .06)
            ruota(o, 'x', 45 * k, (0, -3.6, 16.6))
    specchia(lambda l: vite(l * 2.95, -3.6, 16.6, l, .9))
    prof([(19.4, -2), (24.8, 5), (24.8, 6.6), (20.2, 6.6), (15, 2.0)], 2.2, "alluminio", bevel=.2)
    for i in range(6):
        box((0, -.2 + i * 1.12, 22.3 + i * .55), (2.5, .28, .3), "ottone", .05)
    # braccio tra impugnatura e tamburo, bombola
    prof([(1.5, -4.2), (1.5, -6), (12, -5.6), (12, -3.6)], 1.5, "polimero", bevel=.2)
    cil(-7.5, 3.8, 2.3, "anodizzato", y=-7.4, lati=18, smusso=.6)
    giro([(-1, 1), (-1, 2.38), (.6, 2.38), (.6, 1)], "rosso", 0, -7.4, 0, 18)
    cil(-9.4, -7.4, 1.1, "ottone", y=-7.4, lati=12)
    cil(-8.9, -8.2, 1.7, "acciaio", y=-7.4, lati=8)
    tubo([(1.2, -7.4, -8.4), (2.6, -6, -9.4), (2.8, -1, -8.6), (2.0, 4, -7), (1.6, 6, -6)], .42, "gomma", 8)
    grilletto(4.0, 2.5, "acciaio", 2.8)
    paragrilletto(2.2, 7.6, 2.8, 3.6, "polimero", .26)
    parte("mobile")
    specchia(lambda l: tubo([(l * 1.7, y - 1.6, 20.6), (l * 1.7, y - 1.6, 31), (l * 1.0, y - .9, 34.2)], .3, "acciaio", 6))
    giro([(33.6, .7), (33.6, 1.45), (36.2, 1.3), (36.2, .7)], "acciaio", 0, y, 0, 12)
    parte("")
    return [("PNEUMO 90", -1, 6.4, y + 1.1, 6.4, 1.3, (.75, .72, .62), None), ("MAX 8 BAR", -1, 6.4, y - .6, 4.6, .7, (.75, .72, .62), None), ("CHIODI 2.8x70", -1, 16.6, -7.7, 5, .6, (.5, .48, .42), None)]


def perforatore():
    y = 7.4
    impugnatura(4.0, 0, "gomma", 10.4, -.3, 3.3, 4.4)
    # maniglia a D
    tubo([(0, y - .5, -2.5), (0, y + .5, -6.2), (0, 2.5, -7.8), (0, -5.5, -6.6), (0, -7.4, -2)], 1.25, "polimero", 10)
    prof([(-3.8, 3.0), (-4.8, 6), (-4, 11), (4, 12.6), (9, 12.6), (9, 2), (3.4, 1.8)], 5.2, "polimero", bevel=.7, seg=2)
    prof([(-2.4, -5.4), (-3, -8), (12, -8.4), (13.4, -6), (13.4, 2.6), (9.6, 2.6), (8.4, -3.6), (4, -5.2)], 4.8, "polimero", bevel=.5, seg=2)
    # motore alettato
    cil(8.4, 24, 5.1, "rosso", y=y, lati=24, smusso=.5)
    for i in range(6):
        giro([(10.4 + i * 1.7, 5.0), (10.5 + i * 1.7, 5.55), (11.3 + i * 1.7, 5.55), (11.4 + i * 1.7, 5.0)], "alluminio", 0, y, 0, 24)
    for l in (-1, 1):
        box((l * 4.9, y - 3.6, 15), (1.2, 2.2, 11), "polimero", .25)
        for i in range(5):
            box((l * 2.62, y - 1.5 + i * 1.1, 1.6), (.12, .55, 6), "nero", 0)
        cil(l * 5.3, l * 6.2, 1.15, "polimero", y=y - 3.6, z=12.4, asse='x', lati=12)
    # riduttore
    giro([(23.6, 5.0), (24.4, 5.3), (26.4, 5.3), (27, 4.7), (33, 3.5), (34, 3.5), (34, 0)], "alluminio", 0, y, 0, 24)
    for k in range(6):
        a = math.radians(30 + 60 * k)
        cil(23.2, 27.2, .5, "acciaio", x=4.75 * math.cos(a), y=y + 4.75 * math.sin(a), lati=6)
    giro([(33.6, 3.7), (34.2, 4.0), (36.6, 4.0), (37, 3.7)], "acciaio", 0, y, 0, 24)  # collare
    tubo([(-3.6, y, 35.3), (-6.5, y, 35.3), (-8, y, 35.3)], 1.0, "acciaio", 8)
    giro([(-8, 1.0), (-8.4, 2.0), (-9.2, 2.1), (-10, 1.6), (-12, 1.75), (-15, 1.75), (-17.6, 1.6), (-18.6, 2.1), (-19.4, 1.8), (-19.4, 0)], "gomma", 0, y, 35.3, 14, 'x')
    box((0, y + 5.2, 1), (2.4, .7, 5), "gomma", .2)
    box((0, y + 5.0, 25), (1.0, 1.0, 1.6), "acciaio", .15)
    grilletto(4.2, 1.0, "acciaio", 4.6)
    tubo([(1.8, -7.6, 11), (2.8, -5, 14.5), (3.4, 0, 16), (3.6, 3, 17)], .5, "gomma", 8)
    parte("mobile")  # mandrino e punta: gira attorno a y
    giro([(37, 2.0), (37, 3.0), (38.6, 3.2), (42.6, 3.0), (45.6, 1.7), (46.4, 1.6), (46.4, 0)], "acciaio", 0, y, 0, 18)
    for k in range(9):
        o = box((0, y + 3.1, 40.4), (.45, .3, 3.4), "acciaio", .08)
        ruota(o, 'z', 40 * k, (0, y, 0))
    bm = bmesh.new()  # punta elicoidale: sezione a due lobi che ruota
    prec = None
    for i in range(41):
        t = i / 40
        r = 1.35 if t < .93 else 1.35 * (1 - (t - .93) / .07) + .02
        an = []
        for k in range(8):
            a = math.tau * k / 8 + t * math.tau * 3.2
            q = r * (1.0 if k % 4 in (0, 1) else .55)
            an.append(bm.verts.new(B(q * math.cos(a), y + q * math.sin(a), 46 + 22 * t)))
        if prec:
            for k in range(8):
                bm.faces.new([prec[k], prec[(k + 1) % 8], an[(k + 1) % 8], an[k]])
        prec = an
    import forme
    forme._obj(bm, "acciaio", liscia=35)
    parte("")
    return [("TORRICELLI  RH-40", -1, 3.2, y + 2.9, 9, 1.3, (.62, .60, .55), ("polimero",)), ("1100 W  IP54", -1, 6, -6.6, 7, .9, (.45, .44, .40), ("polimero",))]


def lanciagranate():
    yc, yb = 4.6, 9.2  # asse del tamburo e della canna
    impugnatura(1.4, 0, "gomma", 9.4, 2.4, 3.2, 4.7)
    prof([(-4.6, 1.8), (-5, 8), (-3, 12.6), (4.6, 12.6), (4.6, -3.0), (3.4, -3.0), (2.6, .6)], 4.6, "verde", bevel=.4, seg=2)
    cil(4.4, 6.8, 7.7, "verde", y=yc, lati=26, smusso=.4)
    cil(19.4, 21.2, 7.7, "verde", y=yc, lati=26, smusso=.4)
    prof([(4, 12.0), (4, 13.6), (30, 13.6), (32, 12.4), (32, 11.2), (21, 11.2), (21, 12.2), (7, 12.2)], 3.2, "verde", bevel=.25)
    slitta(-2, 30, 13.5, "anodizzato")
    box((0, 12.9, 0), (3.2, 1.4, 6), "verde", .3)
    giro([(21, 3.1), (22, 3.1), (22.4, 2.75), (40, 2.65), (40.3, 3.05), (43, 3.05)], "anodizzato", 0, yb, 0, 24)
    canna(41, 43.2, 3.0, 2.1, "anodizzato", 0, yb, 24, 7)
    for i in range(5):
        giro([(24 + i * 1.5, 2.6), (24.1 + i * 1.5, 3.0), (24.8 + i * 1.5, 3.0), (24.9 + i * 1.5, 2.6)], "anodizzato", 0, yb, 0, 18)
    cil(20.8, 23.4, 1.1, "acciaio", y=yc, lati=12)
    # impugnatura anteriore
    box((0, yb - 3.3, 34.4), (2.8, 1.6, 8.5), "verde", .25)
    impugnatura(yb - 3.8, 34.6, "gomma", 9.6, .2, 3.2, 3.9)
    # calcio tubolare
    specchia(lambda l: cil(-24, -4, .62, "acciaio", x=l * 1.6, y=7.6, lati=10))
    loft([(-26.4, 0, 3.4, 3.6, 12.6, 3.2), (-26, 0, 3.4, 4.0, 13, 3.2), (-24, 0, 3.6, 4.2, 12.6, 3.2), (-22.8, 0, 6.6, 4.2, 5, 3.2)], "gomma", n=16)
    box((0, 9.2, -13), (3.6, 1.6, 9), "polimero", .4)
    for l in (-1, 1):
        for z, yy in ((-2.8, 4), (2.4, 10.6), (-2.6, 10.6)):
            vite(l * 2.3, yy, z, l, .45)
        cil(l * 2.2, l * 3.1, .8, "acciaio", y=2.6, z=.6, asse='x', lati=10)
        box((l * 3.35, 2.6, 1.6), (.5, .7, 2.4), "acciaio", .12)
    grilletto(4.2, .4, "acciaio")
    paragrilletto(2.4, 8.4, -.5, 2.9, "verde", .26)
    parte("mobile")  # tamburo a sei camere
    cil(7.1, 19.1, 7.2, "anodizzato", y=yc, lati=28, smusso=.3)
    for k in range(6):
        a = math.radians(90 + 60 * k)
        cx, cy = 4.6 * math.cos(a), yc + 4.6 * math.sin(a)
        canna(18.4, 19.3, 2.25, 2.0, "acciaio", cx, cy, 10)
        a2 = a + math.radians(30)
        for z in (10.4, 15.6):
            o = box((0, yc + 7.1, z), (1.9, .7, 3.2), "nero", .2)
            ruota(o, 'z', 60 * k + 30, (0, yc, 0))
    parte("")
    return [("LG-6  40 mm", -1, 0, 7.0, 6.0, 1.1, (.42, .40, .30), None), ("SICURA", -1, .8, 4.3, 2.4, .6, (.42, .40, .30), None), ("LOTTO 07-B", -1, 1, 11.3, 4.4, .7, (.42, .40, .30), None)]


def lanciarazzi():
    y = 11
    giro([(-40, 5.1), (48, 5.1)], "verde", 0, y, 0, 28)
    giro([(47.4, 5.1), (48, 5.7), (53.4, 6.6), (54.4, 6.6), (54.4, 6.1), (48, 4.6), (30, 4.6), (30, 0)], "polimero", 0, y, 0, 28)
    giro([(-39.4, 5.1), (-40, 5.6), (-43, 5.6), (-49.5, 7.0), (-50, 6.9), (-50, 6.5), (-43, 4.4), (-30, 4.4), (-30, 0)], "acciaio", 0, y, 0, 28)
    for z in (-33, -20, 26, 41):
        giro([(z, 5.0), (z + .2, 5.5), (z + 2.2, 5.5), (z + 2.4, 5.0)], "anodizzato", 0, y, 0, 28)
        box((0, y - 5.6, z + 1.2), (1.6, .9, 1.8), "acciaio", .15)
    # ogiva del razzo in canna
    giro([(36, 4.2), (43, 4.2), (46, 3.7), (50, 2.3), (52.4, .9), (52.8, 0)], "verde", 0, y, 0, 20)
    giro([(43.2, 2), (43.2, 4.3), (44.3, 4.15), (44.3, 2)], "giallo", 0, y, 0, 20)
    # gruppo di scatto
    prof([(-5, 6.2), (-5, 4.2), (-3, 3.4), (8, 3.4), (10.5, 5), (22, 5), (23, 6.2)], 3.6, "polimero", bevel=.35)
    impugnatura(4.2, 0, "gomma", 9.6, 2.2, 3.2, 4.6)
    impugnatura(5.6, 18, "gomma", 9.8, .2, 3.2, 4.0)
    paragrilletto(2.2, 8.6, 3.6, 3.3, "polimero", .26)
    grilletto(4.4, 3.4)
    # poggiaspalla e guanciale
    prof([(-27, 6.6), (-26, 3.2), (-20, 1.8), (-13, 3.0), (-12, 6.6)], 6.4, "gomma", bevel=.6, seg=2)
    loft([(-22, -4.6, y + 1.5, 1.6, 6, 3), (-20, -5.0, y + 1.5, 2.2, 7, 3), (-9, -5.0, y + 1.5, 2.2, 7, 3), (-7, -4.6, y + 1.5, 1.6, 6, 3)], "gomma", n=14)
    # ottica a sinistra
    box((-5.4, y + 3.4, 9), (2.2, 2.4, 7), "anodizzato", .3)
    box((-7.6, y + 5.4, 9), (4.4, 5.0, 11), "polimero_verde", .5, 2)
    giro([(14.2, 1.8), (14.4, 2.1), (17.4, 2.2), (17.4, 1.8), (16.4, 1.8), (16.4, 0)], "polimero", -7.6, y + 5.6, 0, 18)
    giro([(16.3, 1.75), (16.9, 0)], "vetro", -7.6, y + 5.6, 0, 18)
    giro([(3.8, 1.5), (2, 1.9), (.6, 1.9), (.6, 1.4), (1.6, 1.3), (1.6, 0)], "gomma", -7.6, y + 5.6, 0, 16)
    cil(-10.4, -9.6, 1.0, "acciaio", y=y + 6, z=9, asse='x', lati=12)
    cil(y + 7.8, y + 8.7, 1.0, "acciaio", x=-7.6, z=10, asse='y', lati=12)
    slitta(-4, 14, y + 5.0, "anodizzato")
    prof([(30, y + 5), (31, y + 7.6), (31.8, y + 7.6), (33, y + 5)], .6, "acciaio", bevel=.1)
    tubo([(4.4, 5.4, 6), (5.6, 7, 4), (5.9, 10, -8), (5.6, 11, -24), (5.4, 10.5, -34)], .4, "gomma", 8)
    box((4.6, 8, 2), (2.0, 3.6, 7), "polimero", .3)
    tubo([(-1, 4.6, 26.5), (-3.4, -.6, 18), (-4.2, -4.4, 4), (-4.0, -4.6, -10), (-3, -1, -23), (-1, 4.8, -31)], .5, "cordura", 6, piatto=.4)
    return [("RL-84  MOD. 2", -1, 33, y + .6, 9, 1.6, (.45, .42, .28), ("verde",)), ("<< VAMPA POSTERIORE", -1, -30, y - 1.8, 9, .9, (.5, .28, .04), ("verde",)), ("84 mm  HE  LOTTO 3-17", -1, 33.5, y - 1.4, 9.5, .8, (.45, .42, .28), ("verde",)), ("RL-84  MOD. 2", 1, 12, y + .8, 9, 1.6, (.45, .42, .28), ("verde",))]


def folgoratore():
    y = 8.4
    impugnatura(3.6, 0, "gomma", 9.8, 2.0, 3.2, 4.6)
    # trasformatore
    prof([(-17, 4.6), (-17, 12), (-15.6, 13.6), (4.4, 13.6), (6, 12.4), (6, 4.2), (4.6, 3.2), (-15, 3.2)], 8.6, "verde", bevel=.5, seg=2)
    for i in range(9):  # lamierini del nucleo
        box((0, y + 5.4, -13.2 + i * 1.15), (7.2, 1.3, .55), "acciaio", .06)
    for l in (-1, 1):
        for i in range(6):
            box((l * 4.3, 5.4 + i * 1.05, -11), (.16, .5, 7), "nero", 0)
        for z, yy in ((-16, 4.4), (-16, 12.4), (4.8, 12.2), (4.8, 4.6)):
            vite(l * 4.3, yy, z, l, .5)
        # condensatori
        for i in range(3):
            cil(-3.4, 2.4, 1.35, "polimero", x=l * 5.2, y=5.4 + i * 2.9, lati=14, smusso=.25)
            cil(2.3, 2.9, .9, "alluminio", x=l * 5.2, y=5.4 + i * 2.9, lati=12)
            tubo([(l * 5.2, 5.4 + i * 2.9, 2.9), (l * 5.0, 5.4 + i * 2.9, 4.4), (l * 4.2, y + .5 * (i - 1), 6.6)], .22, "rosso" if i == 1 else "gomma", 6)
    # flangia, bobina di rame, flangia
    cil(6, 7.6, 5.4, "ceramica", y=y, lati=24, smusso=.3)
    giro([(z, r) for i in range(9) for z, r in ((7.6 + i * 1.17, 3.6), (7.85 + i * 1.17, 4.15), (8.45 + i * 1.17, 4.15), (8.7 + i * 1.17, 3.6))], "rame", 0, y, 0, 18)
    cil(18.2, 20, 5.4, "ceramica", y=y, lati=24, smusso=.3)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        cil(5.4, 20.8, .45, "acciaio", x=4.6 * math.cos(a), y=y + 4.6 * math.sin(a), lati=6)
    box((0, y - .3, 20.8), (10.4, 2.8, 2.6), "polimero", .4)
    for l in (-1, 1):  # elettrodi con isolatori a campana
        x = l * 4.0
        giro([(21.6, 1.9)] + [(z, r) for i in range(4) for z, r in ((22.4 + i * 2.1, 2.2 - i * .16), (23.0 + i * 2.1, 2.15 - i * .16), (23.4 + i * 2.1, 1.15), (24.2 + i * 2.1, 1.1))] + [(31, .9), (31, 0)], "ceramica", x, y, 0, 13)
        cil(30.6, 32, 1.05, "ottone", x=x, y=y, lati=8)
        tubo([(x, y, 31), (x, y, 42), (x * .95, y, 45), (x * .62, y, 49.5), (x * .45, y, 51.6)], .55, "rame", 10)
        giro([(-.9, 0), (-.7, .6), (0, .95), (.7, .6), (.9, 0)], "acciaio", x * .42, y, 52, 12)
        cil(36.6, 38, .95, "acciaio", x=x, y=y, lati=6)
    tubo([(-4, y - 1.0, 37.3), (0, y - 1.6, 37.3), (4, y - 1.0, 37.3)], .4, "ceramica", 8)
    # presa anteriore
    prof([(6, 3.4), (7, 1.8), (20, 1.8), (22, 3.6), (22, 5), (6, 5)], 3.4, "polimero", bevel=.3)
    impugnatura(2.4, 16, "gomma", 9.6, .2, 3.2, 4.0)
    paragrilletto(2.2, 7.8, 3.0, 3.2, "polimero", .26)
    grilletto(4.2, 2.8)
    tubo([(0, y + 5.2, -15), (0, y + 8.4, -13), (0, y + 8.8, -4), (0, y + 8.4, 3), (0, y + 5, 5)], .6, "gomma", 8, piatto=1.5)
    prof([(-19, 5), (-19, 11), (-17, 11.6), (-17, 4.4)], 6, "gomma", bevel=.4)
    box((0, y + 5.4, 1), (3.4, .6, 4.2), "polimero", .15)
    parte("luce")  # valvola tra gli elettrodi e spia
    giro([(22, .9), (22.6, 1.3), (28.6, 1.3), (30.2, .7), (30.6, 0)], "luce_blu", 0, y, 0, 14)
    box((0, y + 5.75, 1), (2.2, .1, 2.6), "luce_blu", 0)
    parte("")
    return [("ALTA TENSIONE", -1, -9.5, 12.4, 8.2, 1.0, (.55, .33, .04), ("verde",)), ("ARCO 70 kV", -1, -1.0, 3.9, 5.0, .7, (.5, .47, .36), ("verde",))]


def raygun():
    y = 7.6
    impugnatura(4.2, 0, "gomma", 9.6, 2.2, 3.2, 4.6)
    corpo = prof([(-9, 5), (-9, 9.4), (-7, 11.2), (9.6, 11.2), (11.4, 10), (11.4, 4.2), (9, 3), (-6, 3)], 5.4, "alluminio", bevel=.5, seg=2)
    prof([(-8.4, 5.4), (-8.4, 8.8), (-6.8, 10), (-3, 10), (-1.4, 8.8), (-1.4, 5.4), (-2.4, 4.2), (-7.4, 4.2)], 5.9, "polimero", bevel=.25)
    for i in range(8):  # radiatore
        box((0, y + .1, .6 + i * 1.12), (6.9, 5.6, .42), "anodizzato", .08)
    # tubo di scarica con quattro barre
    cil(11.2, 13.4, 3.5, "anodizzato", y=y, lati=20, smusso=.25)
    cil(27.4, 29.8, 3.5, "anodizzato", y=y, lati=20, smusso=.25)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        cil(13, 28, .48, "acciaio", x=2.8 * math.cos(a), y=y + 2.8 * math.sin(a), lati=8)
    for z in (17.6, 22.8):
        giro([(z, 2.0), (z, 3.25), (z + .6, 3.25), (z + .6, 2.0), (z, 2.0)], "anodizzato", 0, y, 0, 20)
    # testa ottica
    giro([(29.6, 3.0), (30.4, 3.3), (31, 3.3)] + [(z, r) for i in range(7) for z, r in ((31.1 + i * .62, 3.75), (31.4 + i * .62, 3.75), (31.55 + i * .62, 3.55), (31.65 + i * .62, 3.55))] + [(35.6, 3.3), (39.5, 2.7), (41.6, 2.7), (42, 2.5), (42, 1.7), (40.6, 1.6), (40.6, 0)], "anodizzato", 0, y, 0, 22)
    # cella e presa
    prof([(6.4, 3.6), (7.4, 1.4), (22.4, 1.4), (24.4, 3.4), (24.4, 4.4), (6.4, 4.4)], 3.6, "polimero", bevel=.3)
    box((0, -1.8, 11.6), (4.0, 6.6, 6), "giallo", .35)
    box((0, -4.9, 11.6), (4.3, 1.2, 6.3), "polimero", .3)
    impugnatura(2.2, 20.4, "gomma", 9.0, .2, 3.2, 4.0)
    slitta(-6, 9, 11.1, "anodizzato")
    box((0, 12.6, -2.5), (2.6, 1.9, 4.6), "polimero", .3)
    prof([(6, 11.6), (6.4, 13.4), (7, 13.4), (7.4, 11.6)], .5, "acciaio", bevel=.08)
    for l in (-1, 1):
        for z, yy in ((-7.2, 6), (-7.2, 9), (10.4, 5), (10.4, 9.6)):
            vite(l * (2.95 if z < 0 else 2.7), yy, z, l, .42)
        tubo([(l * 2.0, 3.0, 14), (l * 3.4, 2.6, 16), (l * 3.7, 4.6, 20), (l * 3.2, 6, 26), (l * 2.6, 6.4, 28.4)], .34, "gomma", 7)
    paragrilletto(2.2, 8.2, 3.0, 3.2, "acciaio")
    grilletto(4.2, 2.8)
    parte("luce")
    cil(13.2, 27.6, 1.7, "luce_viola", y=y, lati=16, smusso=.1)
    giro([(40.7, 1.55), (41.3, 0)], "luce_viola", 0, y, 0, 14)
    box((0, 12.7, -4.85), (1.8, 1.1, .1), "luce_viola", 0)
    parte("")
    return [("RADIAZIONE LASER", -1, -5, 7.8, 6.2, .8, (.62, .36, .04), ("polimero",)), ("CLASSE 4", -1, -5, 6.4, 4, .8, (.55, .54, .5), ("polimero",)), ("CELLA 48 V", -1, 11.6, -1.4, 4.6, .9, (.05, .045, .04), ("giallo",))]


def cecchino():
    y = 8.2
    # calcio in laminato: corpo, impugnatura, guanciale
    c = prof([(-34, 5.6), (-34, -6.4), (-30, -6.6), (-13, -3.6), (-9.5, -3.4), (-7, -7.8), (-3, -8.2), (-.4, -6.6), (1.6, 0), (2.6, 2.2), (15, 2.2), (17, 3.0), (34, 4.2), (36.4, 5.4), (36.4, 7.4), (-2, 7.6), (-6, 5.2), (-14, 5.6)], 4.6, "laminato", bevel=.95, seg=3)
    taglia(c, prof([(-11.6, .2), (-7.4, -.8), (-4.6, 1.2), (-5.2, 3.0), (-11, 3.2)], 9, "laminato", bevel=.4), box((0, 7.6, 14), (3.2, 2.2, 34), "laminato", 0))
    prof([(-29, 5.2), (-29, 8.3), (-27.6, 9.0), (-15, 9.0), (-13, 8.2), (-13, 5.2)], 3.9, "polimero", bevel=.7, seg=2)
    cil(3, 7, .5, "acciaio", z=-25, asse='y', lati=8)
    loft([(-37, 0, -.4, 3.9, 11.6, 3.4), (-36.6, 0, -.4, 4.5, 12.3, 3.4), (-34.6, 0, -.4, 4.5, 12.3, 3.4)], "gomma", n=18)
    box((0, -.4, -34.3), (4.3, 11.8, .5), "polimero", 0)
    # azione
    a = cil(-5, 19, 1.85, "brunito", y=y, lati=20, smusso=.2)
    taglia(a, box((1.6, y + .6, 9.4), (2.2, 2.2, 8), "brunito", 0))
    prof([(4, 1.0), (4, 2.6), (13.4, 2.6), (13.4, .4)], 3.0, "brunito", bevel=.2)
    prof([(5, -2.6), (5, 1.4), (12.8, 1.4), (12.8, -1.8)], 2.4, "polimero", bevel=.3)
    paragrilletto(-2.6, 4.6, 1.4, 3.3, "brunito")
    grilletto(.2, 1.4, lungo=2.8)
    # canna pesante scanalata e freno
    b = giro([(18, 1.75), (24, 1.55), (68, 1.12)], "brunito", 0, y, 0, 18)
    for k in range(6):
        o = box((0, y + 1.36, 45), (.34, .3, 34), "nero", 0)
        ruota(o, 'x', 0.56, (0, y + 1.36, 45))
        ruota(o, 'z', 60 * k + 30, (0, y, 0))
    br = giro([(67.4, 1.2), (67.8, 1.75), (76, 1.75), (76.4, 1.55), (76.4, .5), (74, .5), (74, 0)], "acciaio", 0, y, 0, 16)
    for z in (69.6, 71.8, 74.0):
        taglia(br, box((0, y + .1, z), (5, 1.7, .95), "acciaio", 0))
    # ottica con anelli e torrette
    yo = 14.2
    slitta(-4, 18, y + 1.75, "anodizzato", largo=2.1, alto=.7)
    giro([(-9, 1.9), (-9, 2.25), (-8.6, 2.3), (-5, 2.3), (-4.4, 2.1), (-3.6, 1.75), (17, 1.75), (20.5, 2.9), (21, 3.0), (28, 3.0), (28.3, 2.9), (28.3, 2.6), (27, 2.6), (27, 0)], "anodizzato", 0, yo, 0, 22)
    giro([(27.05, 2.55), (27.7, 0)], "vetro", 0, yo, 0, 18)
    giro([(-8.5, 0), (-8.5, 1.9)], "vetro", 0, yo, 0, 18)
    for i in range(3):
        giro([(-7.8 + i * .9, 2.2), (-7.7 + i * .9, 2.45), (-7.3 + i * .9, 2.45), (-7.2 + i * .9, 2.2)], "gomma", 0, yo, 0, 18)
    for z in (-1.5, 13.4):
        giro([(z, 1.7), (z + .1, 2.25), (z + 1.9, 2.25), (z + 2, 1.7)], "anodizzato", 0, yo, 0, 16)
        box((0, yo - 2.6, z + 1), (2.6, 2.2, 1.9), "anodizzato", .2)
        specchia(lambda l: vite(l * 2.2, yo, z + 1, l, .35))
    box((0, yo, 6), (4.2, 4.0, 3.4), "anodizzato", .5)
    cil(yo + 1.8, yo + 3.8, 1.35, "anodizzato", z=6, asse='y', lati=16)
    cil(1.8, 3.7, 1.35, "anodizzato", y=yo, z=6, asse='x', lati=16)
    cil(-3.3, -1.8, 1.2, "anodizzato", y=yo, z=6, asse='x', lati=16)
    # bipiede ripiegato
    box((0, 3.4, 31.5), (3.2, 1.3, 3), "acciaio", .25)
    for l in (-1, 1):
        tubo([(l * 1.5, 3.0, 31.5), (l * 1.9, 3.1, 50)], .55, "anodizzato", 8)
        tubo([(l * 1.9, 3.1, 50), (l * 2.0, 3.2, 58)], .38, "acciaio", 8)
        cil(57.4, 60, .75, "gomma", x=l * 2.0, y=3.2, lati=10, smusso=.25)
        cil(49, 50.6, .8, "acciaio", x=l * 1.9, y=3.1, lati=8)
    vite(-2.3, 3.6, 20, -1, .4)
    vite(-2.3, 3.2, -1, -1, .4)
    parte("mobile")  # otturatore: ruota e scorre lungo l'asse y
    cil(-8, 12.6, 1.05, "cromo", y=y, lati=14)
    giro([(-9.4, .5), (-9.2, 1.3), (-6.4, 1.5), (-5.2, 1.5)], "brunito", 0, y, 0, 14)
    tubo([(1.0, y, -3.4), (3.0, y - .5, -3.6), (4.6, y - 2.0, -4.2), (5.4, y - 3.0, -4.6)], .5, "acciaio", 8)
    giro([(-1.3, 0), (-.9, .9), (0, 1.25), (.9, .9), (1.3, 0)], "polimero", 5.9, y - 3.6, -4.8, 12, 'x')
    parte("")
    return [("LR-7", -1, 26, 5.7, 3.6, 1.0, (.30, .25, .18), None)]


def mp5k():
    y = 8.4
    impugnatura(4.4, 0, "polimero", 9.6, 2.4, 3.0, 4.6)
    prof([(-5, 5.8), (-5, 4.6), (-3, 3.6), (4.6, 3.4), (6.4, 4.0), (6.4, 5.8)], 3.0, "polimero", bevel=.3)
    # castello stampato con nervature
    c = prof([(-10, 5.4), (-10, 9.6), (-9, 10.6), (12.6, 10.6), (13.4, 9.8), (13.4, 5.6), (6, 5.2)], 3.2, "brunito", bevel=.6, seg=2)
    taglia(c, box((1.7, 8.5, 6.4), (1.2, 1.9, 6.2), "brunito", 0))
    box((1.05, 8.5, 6.4), (.3, 1.7, 6.0), "cromo", .08)
    for l in (-1, 1):
        box((l * 1.62, 6.7, -1), (.32, .8, 14), "brunito", .12)
        box((l * 1.62, 9.6, -4), (.26, .5, 9), "brunito", .1)
        for z, yy in ((-3.4, 4.9), (5.4, 4.6), (12, 6.4)):
            vite(l * 1.55, yy, z, l, .42)
    # pozzetto e caricatore curvo
    prof([(6.6, 6), (6.6, 2.6), (11.4, 2.2), (11.8, 6)], 2.9, "brunito", bevel=.2)
    prof([(7.1, 3), (7.2, -2), (8.0, -7), (9.6, -12), (11.4, -16), (15.2, -14.6), (13.2, -10), (11.8, -5.4), (11.0, -1), (10.9, 3)], 2.2, "acciaio", bevel=.25)
    for l in (-1, 1):
        prof([(8.4, 1), (8.6, -3), (9.6, -8), (11.6, -13), (12.4, -12.7), (10.6, -8), (9.5, -3), (9.2, 1)], .3, "acciaio", x=l * 1.1, bevel=.08)
    box((0, -15.6, 13.4), (2.6, .8, 4.8), "acciaio", .15, rot=('x', -20))
    # tubo di armamento, canna, mirino anteriore
    cil(7, 20.6, 1.05, "brunito", y=10.2, lati=16, smusso=.2)
    giro([(13, 1.5), (20.6, 1.4), (20.8, 1.0), (22.6, .95)], "brunito", 0, y, 0, 16)
    canna(22.4, 24.2, 1.05, .5, "acciaio", 0, y, 14)
    # astina con impugnatura verticale e paramano
    prof([(12.4, 9.6), (12.4, 6.2), (13.4, 5.2), (20.6, 5.2), (21.4, 6.4), (21.4, 9.6)], 3.8, "polimero", bevel=.5, seg=2)
    impugnatura(6, 17.4, "polimero", 10.4, -.4, 3.1, 4.0)
    prof([(20.4, 5.6), (21.6, 5.2), (21.8, -1.4), (20.9, -4.6), (20.1, -4.2), (20.6, -1.2)], 2.4, "polimero", bevel=.25)
    # tappo posteriore
    prof([(-11.6, 5.8), (-11.6, 9.4), (-11, 10), (-9.6, 10.2), (-9.6, 5.2)], 3.3, "polimero", bevel=.4, seg=2)
    slitta(-6, 10, 10.55, "anodizzato")
    reflex(-1.2, 14.2)
    paragrilletto(2.2, 7.4, 3.5, 3.0, "polimero", .26)
    grilletto(4.0, 3.4)
    cil(-2.0, -1.4, .7, "acciaio", y=5.0, z=.6, asse='x', lati=12)
    prof([(.3, 4.7), (.3, 5.3), (2.4, 5.6), (2.5, 5.1)], .4, "acciaio", x=-2.0, bevel=.08)
    parte("mobile")  # manetta d'armamento a sinistra
    cil(-3.4, -1.0, .42, "acciaio", y=10.2, z=17.4, asse='x', lati=10)
    giro([(-4.6, .5), (-4.4, .8), (-2.8, .8), (-2.6, .5)], "polimero", 0, 10.2, 17.4, 10, 'x')
    parte("")
    return [("VALMORA  PM-5K  9x19", -1, -2.4, 8.4, 9.0, .8, (.40, .39, .37), None)]


def m4():
    y = 9.4
    impugnatura(4.6, 0, "polimero", 9.8, 2.8, 2.9, 4.6)
    # castello inferiore e bocchettone
    prof([(-4.6, 8.0), (-5.0, 7.0), (-4.2, 5.0), (-2.0, 4.0), (6.8, 4.0), (7.6, 1.6), (14.8, .9), (15.2, 4.6), (15.6, 6.0), (15.6, 8.0)], 2.5, "anodizzato", bevel=.28, seg=2)
    prof([(7.3, 1.4), (7.2, 3), (15.2, 2.4), (15.2, .5)], 2.9, "anodizzato", bevel=.25)
    # castello superiore
    u = prof([(-4.4, 7.9), (-4.4, 10.4), (-3.4, 11.5), (15.8, 11.5), (15.8, 7.9)], 2.75, "anodizzato", bevel=.35, seg=2)
    taglia(u, box((1.5, 9.4, 8.2), (1.1, 1.7, 6.2), "anodizzato", 0))
    prof([(4.4, 8.2), (3.6, 10.2), (4.5, 10.4), (5.0, 8.4)], 1.0, "anodizzato", x=1.6, bevel=.15)
    cil(-2.6, 1.6, .75, "anodizzato", x=1.75, y=8.9, lati=12)
    cil(-3.3, -2.5, .62, "acciaio", x=1.75, y=8.9, lati=10)
    prof([(5.2, 8.3), (5.2, 8.6), (11.2, 8.6), (11.2, 8.3)], .4, "acciaio", x=1.45, bevel=.06)
    slitta(-4, 35.6, 11.4, "anodizzato")
    # leve
    vite(-1.25, 5.3, -2.6, -1, .4)
    vite(1.25, 5.3, -2.6, 1, .4)
    specchia(lambda l: [vite(l * 1.25, 6.9, z, l, .33) for z in (-3.6, 14.2)])
    cil(-1.9, -1.2, .62, "acciaio", y=6.5, z=.8, asse='x', lati=12)
    prof([(.4, 6.2), (.4, 6.8), (2.8, 6.75), (2.8, 6.3)], .35, "acciaio", x=-1.75, bevel=.07)
    prof([(6.6, 8.0), (6.6, 6.2), (7.6, 6.2), (8.4, 7.4), (8.4, 8.0)], .5, "acciaio", x=-1.5, bevel=.1)
    cil(1.2, 1.75, .6, "acciaio", y=5.4, z=6.6, asse='x', lati=10)
    # leva di armamento
    box((0, 11.0, -5.0), (4.4, .75, 1.1), "anodizzato", .15)
    prof([(-5.4, 10.7), (-5.4, 11.3), (-3.2, 11.3), (-3.2, 10.7)], .7, "anodizzato", x=-2.0, bevel=.1)
    # astina ottagonale con feritoie
    ot = [(-1.3, -3.0), (1.3, -3.0), (2.45, -1.7), (2.45, 1.0), (1.3, 2.2), (-1.3, 2.2), (-2.45, 1.0), (-2.45, -1.7)]
    h = prof([(a, b + y) for a, b in ot], 19.8, "anodizzato", asse='z', dove=25.8, bevel=.2)
    tagli = []
    for z in (19.4, 24.4, 29.4, 33.4):
        lun = 3.6 if z < 33 else 2.2
        tagli += [box((l * 2.5, y - .35, z), (.9, .85, lun), "nero", .2) for l in (-1, 1)]
        tagli.append(box((0, y - 3.0, z), (.85, .8, lun), "nero", .2))
        for l in (-1, 1):
            t = box((l * 1.95, y + 1.65, z), (.9, .8, lun), "nero", .2)
            ruota(t, 'z', 0, (0, 0, 0))
            tagli.append(t)
    taglia(h, *tagli)
    giro([(15.6, 2.5), (15.8, 2.75), (16.8, 2.75), (17, 2.5)], "acciaio", 0, y - .3, 0, 18)
    # canna e rompifiamma
    giro([(35, 1.1), (36, .95), (42.4, .92)], "brunito", 0, y, 0, 16)
    f = giro([(42.2, .95), (42.5, 1.18), (43.2, 1.18), (43.4, 1.05), (43.8, 1.12), (47.4, 1.12), (47.8, 1.0), (47.8, .55), (45.4, .55), (45.4, 0)], "acciaio", 0, y, 0, 16)
    for k in range(3):
        t = box((0, y, 45.7), (.36, 4, 2.2), "acciaio", 0)
        ruota(t, 'z', 60 * k + 30, (0, y, 0))
        taglia(f, t)
    # caricatore in polimero con nervature
    prof([(8.0, 2), (8.3, -4), (9.0, -9), (10.2, -14), (16.6, -12.8), (15.6, -8), (15.0, -3), (14.7, 2)], 2.25, "polimero", bevel=.28)
    for i in range(5):
        t = i / 4
        box((0, -3.6 - i * 1.9, 11.9 + t * t * 1.1 + t * .5), (2.55, .55, 5.2), "polimero", .15, rot=('x', -6 - 5 * t))
    box((0, -13.6, 13.4), (2.8, 1.0, 7.2), "polimero", .25, rot=('x', -11))
    # tubo e calcio telescopico
    cil(-19.4, -4.4, 1.5, "anodizzato", y=y - .6, lati=16)
    cil(-5.4, -4.4, 1.9, "acciaio", y=y - .6, lati=12)
    s = prof([(-24, 10.6), (-24, -1.4), (-22.4, -1.6), (-20.6, 1.6), (-13, 5.4), (-9.4, 6.0), (-9, 7.4), (-9, 10.2), (-10, 10.8)], 3.5, "polimero", bevel=.5, seg=2)
    taglia(s, prof([(-21.6, 5.4), (-21.6, 2.8), (-14.6, 6.0), (-15, 6.6)], 9, "polimero", bevel=.2))
    prof([(-25.2, 10.8), (-25.2, -1.6), (-23.8, -1.7), (-23.8, 10.9)], 3.7, "gomma", bevel=.4)
    box((0, 5.6, -11), (1.4, 1.0, 4.4), "polimero", .2)
    reflex(3.2, 15.9)
    box((0, 12.6, 5.3), (3.0, 1.6, 4.8), "anodizzato", .2)
    paragrilletto(2.2, 7.2, 4.1, 2.8, "anodizzato")
    grilletto(3.8, 4.1)
    parte("mobile")  # otturatore nella finestra
    box((.75, 9.4, 8.2), (.9, 1.5, 6.6), "cromo", .15)
    cil(6.4, 7.0, .3, "acciaio", x=1.15, y=9.6, lati=8)
    parte("")
    return [("VALMORA  VC-4 CQB", -1, 11.4, 3.3, 5.6, .62, (.42, .41, .39), None), ("CAL 5.56  N. 004417", -1, 11.4, 2.4, 5.6, .5, (.42, .41, .39), None), ("SIC  COLPO  RAFF", -1, 1.6, 7.55, 4.4, .4, (.42, .41, .39), None)]


ARMI = ["piccozza", "schioppo", "doppiacanna", "sparachiodi", "perforatore", "lanciagranate", "lanciarazzi", "folgoratore", "raygun", "cecchino", "mp5k", "m4"]
