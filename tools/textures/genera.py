"""Genera i 36 materiali del mondo in assets/gfx/textures.  python3 genera.py [nome ...]
Una texture copre 4 x 4 m: 1 pixel = 4 mm. Altezze in millimetri, colori sRGB."""
import sys
from base import *

M = {}
def materiale(f): M[f.__name__] = f; return f


def stains(seed, f=3):
    return smooth(-.3, 1.8, fbm(f, octaves=6, gain=.55, seed=seed))


def drips(seed, amount=1.0):
    """Colature verticali."""
    a = fbm(40, 2, octaves=4, gain=.6, seed=seed)
    return smooth(.5, 2.4, a + .5 * fbm(4, octaves=4, seed=seed + 1)) * amount


def concrete(seed, base, panels, dirty):
    low, mid, fine = fbm(3, octaves=5, seed=seed), fbm(14, octaves=6, gain=.65, seed=seed + 1), white(seed + 2, .7)
    c = tone(flat(base), low * .045 + mid * .035 + fine * .018)
    c = mix(c, base * rgb(232, 226, 210), stains(seed + 3) * .35)
    h = mid * .35 + fine * .12 + low * .8
    d, _ = cells(1500, seed + 4)
    size = np.random.default_rng(seed + 5).uniform(.0004, .0026, 1500)[_[..., 0]]
    pits = smooth(size, size * .4, d[..., 0]) * (fbm(5, seed=seed + 6) > -.2)
    c, h = c * (1 - .42 * pits[..., None]), h - pits * 4
    if panels:
        # Casseri: due corsi da 2 m, giunti verticali sfalsati, fori dei tiranti.
        row = np.floor(V * 2)
        wob = fbm(8, seed=seed + 7) * .0007
        jh, jv = grid_lines(2, .0028, "v", .5, wob), 0
        x = (U * 2 + row * .5) % 1
        jv = smooth(.0052, .002, np.minimum(x, 1 - x) + wob)
        j = np.maximum(jh, jv)
        pid = (np.floor(U * 2 + row * .5) % 2 + row * 2).astype(int)
        c = tone(c, np.array([.03, -.045, -.02, .04])[pid])
        h = h - j * 5 + np.array([0, 1.2, .6, -.8])[pid]
        lip = gauss(j, 5) - j * .5
        c = c * (1 - .38 * j[..., None]) * (1 - .10 * np.clip(lip, 0, 1)[..., None])
        hx, hy = (x * 2) % 1 - .5, (V * 4) % 1 - .5
        r = np.hypot(hx * 1.0, hy)
        hole = smooth(.034, .026, r)
        c, h = c * (1 - .62 * hole[..., None]), h - hole * 14
        bleed = gauss(np.roll(hole, 30, 0), 14) * smooth(-.5, 1.5, fbm(30, 3, octaves=3, seed=seed + 8))
        c = mix(c, base * .62, np.clip(bleed * 1.6, 0, .5))
    if dirty:
        g = smooth(-.2, 1.7, fbm(4, octaves=7, gain=.62, seed=seed + 9))
        c = mix(c, rgb(66, 62, 54), g * .42)
        c = mix(c, rgb(84, 82, 52), smooth(1.0, 2.6, fbm(6, octaves=6, gain=.6, seed=seed + 10)) * .3)
        c = mix(c, base * 1.12, smooth(1.3, 2.3, fbm(5, octaves=6, gain=.6, seed=seed + 11)) * .5)
        k = cracks(4, seed + 12, 1.0, 50, .2)
        c, h = c * (1 - .35 * k[..., None]), h - k * 5
        chips = smooth(2.1, 2.3, fbm(9, octaves=6, gain=.6, seed=seed + 13))
        c, h = mix(c, rgb(150, 142, 128) * (.8 + .1 * white(seed + 14, 1)[..., None]), chips * .7), h - chips * (5 - 1.5 * fbm(60, octaves=3, seed=seed + 15))
    rough = .82 + mid * .04 - stains(seed + 3) * .1
    return c, h, rough


@materiale
def cemento(): return dict(zip(("color", "height", "rough"), concrete(10, rgb(152, 149, 142), True, False)))


@materiale
def cemento_sporco(): return dict(zip(("color", "height", "rough"), concrete(30, rgb(138, 134, 125), False, True)))


def plaster(seed, base, peel, grime):
    low, mid = fbm(2, octaves=5, seed=seed), fbm(18, octaves=5, gain=.6, seed=seed + 1)
    trowel = fbm(10, 34, octaves=4, seed=seed + 2)
    u, v = warp(.012, 5, seed)
    grain = white(seed + 3, 1.0)
    c = tone(flat(base), low * .035 + mid * .022 + grain * .012)
    c = mix(c, base * .5 + .42, smooth(.2, 2.2, fbm(4, octaves=5, seed=seed + 4)) * .35)  # scolorito
    h = mid * .45 + trowel * .5 + grain * .16
    # Rattoppi: stesso muro ripreso con un'altra mano di colore.
    patch = smooth(1.15, 1.22, fbm(3, octaves=3, gain=.4, seed=seed + 5))
    c, h = mix(c, base * .88 + .06, patch * .55), h + patch * .9
    # Intonaco caduto: bordo netto, sotto si vede la malta grezza.
    field = fbm(4, octaves=7, gain=.55, seed=seed + 6, u=u, v=v)
    hole = smooth(peel, peel + .05, field)
    thin = smooth(peel - .16, peel - .12, field) * (1 - hole)
    under = tone(flat(rgb(158, 143, 122)), fbm(30, octaves=5, gain=.7, seed=seed + 7) * .09 + white(seed + 8, .9) * .05)
    c = mix(c, np.clip(base * .55 + .40, 0, 1), thin * .6)
    c = mix(c, under, hole)
    h = h * (1 - hole) - hole * (9 - fbm(40, octaves=4, gain=.7, seed=seed + 9) * 1.3) - thin * 1.2
    k = cracks(3, seed + 10, 1.0, 45, .22) * (1 - hole)
    c, h = c * (1 - .22 * k[..., None]), h - k * 3
    c = mix(c, rgb(104, 92, 74), np.clip(stains(seed + 11) * grime + drips(seed + 12, grime * .8), 0, .6))
    return dict(color=c, height=h, rough=.86 + mid * .03 + hole * .06 - patch * .05)


@materiale
def intonaco_beige(): return plaster(50, rgb(192, 172, 142), 2.8, .20)
@materiale
def intonaco_bianco(): return plaster(70, rgb(212, 206, 194), 2.9, .18)
@materiale
def intonaco_azzurro(): return plaster(90, rgb(126, 146, 154), 2.65, .20)
@materiale
def intonaco_verde(): return plaster(110, rgb(134, 144, 120), 2.75, .22)


def courses(rows, cols, joint, seed, jitter=.0, shift=.5, wob=.0012, freq=20):
    """Corsi sfalsati. Rende (distanza dal bordo in lati, id, coordinate locali)."""
    r = np.random.default_rng(seed)
    v = V + fbm(freq, octaves=4, seed=seed + 1) * wob; u = U + fbm(freq, octaves=4, seed=seed + 2) * wob
    row = np.floor(v * rows).astype(int) % rows
    edges = np.sort((np.arange(cols) + r.uniform(-jitter, jitter, (rows, cols)))[...], 1) / cols
    off = (np.arange(rows) % 2) * shift / cols + r.uniform(-.2, .2, rows) * (jitter > 0) / cols
    x = (u + off[row]) % 1
    e = edges[row]
    k = (x[..., None] >= e).sum(-1) - 1
    left = np.where(k < 0, np.take_along_axis(e, np.full((N, N, 1), cols - 1), 2)[..., 0] - 1, np.take_along_axis(e, np.maximum(k, 0)[..., None], 2)[..., 0])
    k2 = (k + 1) % cols
    right = np.take_along_axis(e, k2[..., None], 2)[..., 0] + (k == cols - 1)
    fy = (v * rows) % 1
    du, dv = np.minimum(x - left, right - x), np.minimum(fy, 1 - fy) / rows
    return np.minimum(du, dv) - joint, (k % cols) + row * cols, (x - left) / (right - left), fy, np.hypot(np.minimum(du - joint * 2.5, 0), np.minimum(dv - joint * 2.5, 0))


@materiale
def mattoni_rossi():
    d, i, x, y, corner = courses(52, 16, .0011, 130, wob=.0006, freq=48)
    r = np.random.default_rng(131)
    m = smooth(-.0004, .0012, d + fbm(70, octaves=3, seed=132) * .00035)
    n = 52 * 16
    pal = np.array([rgb(142, 78, 58), rgb(156, 92, 66), rgb(126, 66, 50), rgb(166, 104, 76), rgb(112, 62, 50), rgb(148, 84, 60)])
    c = pal[r.integers(0, 6, n)][i] * r.uniform(.88, 1.1, n)[i][..., None]
    fine, mid = white(133, .9), fbm(60, octaves=4, gain=.7, seed=134)
    c = tone(c, fine * .045 + mid * .06)
    c = mix(c, rgb(186, 170, 150), smooth(1.0, 2.6, mid + .5 * fbm(5, seed=135)) * .4)   # efflorescenze
    mortar = tone(flat(rgb(164, 155, 140)), fine * .05 + mid * .05)
    c = mix(mortar, c, m)
    c = c * .85 + c.mean(-1, keepdims=True) * .15
    c = mix(c, rgb(62, 54, 46), np.clip(stains(136) * .22 + drips(137, .25), 0, .6))
    h = m * (8 + r.normal(0, 1.1, n)[i] + (x - .5) * r.normal(0, 1.2, n)[i]) + mid * .55 * m + fine * .25 - smooth(1.9, 2.3, fbm(44, octaves=4, seed=138)) * 4 * m
    return dict(color=c, height=h, rough=.84 + mid * .04 + (1 - m) * .08, scale=.8)


@materiale
def blocchi_arenaria():
    d, i, x, y, _ = courses(9, 5, .0016, 150, jitter=.18, wob=.0011, freq=16)
    r = np.random.default_rng(151); n = 45
    edge = fbm(30, octaves=5, gain=.65, seed=152)
    m = smooth(-.0008, .0032, d + edge * .0008)
    pal = np.array([rgb(190, 164, 122), rgb(178, 150, 110), rgb(200, 176, 136), rgb(170, 146, 112), rgb(186, 156, 112)])
    c = pal[r.integers(0, 5, n)][i] * r.uniform(.92, 1.06, n)[i][..., None]
    strata = fbm(3, 40, octaves=4, gain=.6, seed=153)
    mid, fine = fbm(16, octaves=6, gain=.68, seed=154), white(155, .9)
    c = tone(c, strata * .025 + mid * .045 + fine * .025)
    c = mix(tone(flat(rgb(142, 124, 98)), fine * .05 + mid * .05), c, m)
    c = c * .82 + c.mean(-1, keepdims=True) * .18
    c = mix(c, rgb(96, 80, 60), np.clip(stains(156) * .32 + drips(157, .22) + smooth(.03, 0, d) * .12, 0, .6))
    erode = smooth(1.2, 2.0, fbm(12, octaves=6, gain=.65, seed=158))
    round_ = np.clip(d / .012, 0, 1) ** .5
    h = m * (9 + round_ * 5 + r.normal(0, 2.0, n)[i]) + mid * 1.1 + strata * .4 + fine * .22 - erode * 5 * m
    c = c * (1 - .16 * erode[..., None])
    return dict(color=c, height=h, rough=.9 + mid * .03, scale=.8)


@materiale
def pietra():
    u, v = warp(.004, 14, 170)
    d, i = cells(0, 171, u, v * 1.0, k=3, grid=(10, 14, .36))
    edge = (d[..., 1] - d[..., 0])
    m = smooth(.004, .013, edge + fbm(40, octaves=4, seed=172) * .0012)
    r = np.random.default_rng(173); n = 140
    pal = np.array([rgb(134, 128, 118), rgb(118, 114, 108), rgb(148, 138, 122), rgb(126, 116, 102), rgb(106, 104, 102), rgb(154, 146, 132)])
    k = i[..., 0]
    c = pal[r.integers(0, 6, n)][k] * r.uniform(1.0, 1.2, n)[k][..., None]
    mid, fine = fbm(20, octaves=6, gain=.7, seed=174), white(175, .9)
    c = tone(c, mid * .08 + fine * .035)
    c = mix(tone(flat(rgb(132, 122, 106)), fine * .07 + mid * .06), c, m)
    c = mix(c, rgb(78, 80, 54), smooth(.9, 2.2, fbm(6, octaves=6, gain=.62, seed=176)) * .38)
    c = mix(c, rgb(60, 56, 50), stains(177) * .28)
    tilt = (U * 0 + r.normal(0, 1.4, n)[k])
    h = m * (13 + np.clip(edge / .05, 0, 1) ** .6 * 9 + tilt) + mid * 1.9 * (.4 + .6 * m) + fine * .3
    return dict(color=c, height=h, rough=.88 + mid * .03, scale=.7)


@materiale
def asfalto():
    d, i = cells(42000, 190)
    r = np.random.default_rng(191)
    stone = smooth(.0026, .0010, d[..., 0]) * (r.random(42000)[i[..., 0]] > .3)
    tint = r.uniform(.75, 1.5, 42000)[i[..., 0]]
    low, mid = fbm(3, octaves=5, seed=192), fbm(10, octaves=6, gain=.6, seed=193)
    c = tone(flat(rgb(74, 73, 72)), low * .05 + mid * .04 + white(194, .8) * .05)
    c = mix(c, np.clip(rgb(98, 96, 92) * tint[..., None], 0, 1), stone * .55)
    c = mix(c, rgb(112, 106, 96), smooth(.3, 2.2, fbm(4, octaves=6, gain=.6, seed=195)) * .35)  # polvere
    oil = smooth(2.0, 2.9, fbm(5, octaves=5, seed=196))
    c = c * (1 - .28 * oil[..., None])
    k = cracks(3, 197, 1.0, 60, .2)
    c, h = c * (1 - .34 * k[..., None]), stone * 1.6 + mid * .5 + low * 1.5 - k * 6
    return dict(color=c, height=h, rough=.9 - oil * .35 + mid * .02, q=(80, 72, 78))


@materiale
def lastricato():
    d, i, x, y, corner = courses(14, 9, .0022, 210, jitter=.2, wob=.0016, freq=22)
    d = d + corner * -.5
    n = 14 * 9; r = np.random.default_rng(211)
    mid, fine = fbm(22, octaves=6, gain=.66, seed=212), white(213, .9)
    m = smooth(-.0004, .0040, d + mid * .0007)
    pal = np.array([rgb(140, 132, 120), rgb(128, 122, 114), rgb(152, 142, 126), rgb(134, 124, 108), rgb(120, 116, 110)])
    c = pal[r.integers(0, 5, n)][i] * r.uniform(.9, 1.08, n)[i][..., None]
    c = tone(c, mid * .05 + fine * .03)
    joint = tone(flat(rgb(92, 82, 66)), fine * .12 + mid * .1)
    joint = mix(joint, rgb(82, 86, 50), smooth(.4, 1.6, fbm(7, octaves=5, seed=214)) * .6)
    c = mix(joint, c, m)
    c = mix(c, rgb(84, 74, 60), stains(215) * .3 + smooth(.02, .0, d) * .12)
    worn = np.clip(d / .016, 0, 1) ** .55
    tilt = ((x - .5) * r.normal(0, 2.2, n)[i] + (y - .5) * r.normal(0, 2.2, n)[i])
    h = m * (8 + worn * 6 + r.normal(0, 1.6, n)[i] + tilt) + mid * .8 + fine * .22
    return dict(color=c, height=h, rough=.8 - worn * .12 * m + mid * .03 + (1 - m) * .1, scale=.8)


@materiale
def piastrelle():
    n = 16
    a = np.minimum(grid_dist(n, U), grid_dist(n, V))
    m = smooth(.0006, .0018, a)
    i = (np.floor(U * n) + np.floor(V * n) * n).astype(int)
    r = np.random.default_rng(230)
    c = flat(rgb(190, 187, 176)) * r.uniform(.93, 1.03, n * n)[i][..., None]
    c[np.isin(i, r.choice(n * n, 9))] *= .90
    c = tone(c, fbm(5, seed=231) * .012 + fbm(60, octaves=3, seed=232) * .012)
    grout = tone(flat(rgb(118, 112, 102)), fbm(8, octaves=6, gain=.7, seed=233) * .14)
    c = mix(grout, c, m)
    k = cracks(4, 234, 1, 26, .15) * m
    chip = smooth(.0075, .0065, a + .0035 * fbm(40, octaves=3, seed=235)) * (r.random(n * n) < .03)[i] * m
    c = mix(c * (1 - .4 * k[..., None]), rgb(158, 146, 128), chip)
    grime = np.clip(stains(236) * .22 + smooth(.010, 0, a) * .16 * (1 + fbm(9, seed=237) * .5), 0, .5)
    c = mix(c, rgb(98, 88, 70), grime * .8)
    tx, ty = r.normal(0, .5, n * n)[i], r.normal(0, .5, n * n)[i]
    h = m * (4 + ((U * n) % 1 - .5) * tx + ((V * n) % 1 - .5) * ty) - chip * 2.5 - k + fbm(4, seed=238) * .1
    return dict(color=c, height=h, rough=.24 + grime * .6 + (1 - m) * .6 + chip * .5 + smooth(-.5, 2, fbm(9, octaves=6, gain=.6, seed=239)) * .14)


def grid_dist(n, x):
    f = (x * n) % 1
    return np.minimum(f, 1 - f) / n


@materiale
def marmo():
    n = 5
    a = np.minimum(grid_dist(n, U), grid_dist(n, V)); i = (np.floor(U * n) + np.floor(V * n) * n).astype(int)
    r = np.random.default_rng(250)
    # Ogni lastra prende un punto diverso della cava.
    ou, ov = r.random(n * n)[i], r.random(n * n)[i]
    u, v = (U + ou) % 1, (V + ov) % 1
    w1, w2 = fbm(4, octaves=6, gain=.55, seed=251, u=u, v=v), fbm(3, octaves=7, gain=.6, seed=252, u=u, v=v)
    vein = np.exp(-np.abs(fbm(3, octaves=6, gain=.5, seed=253, u=u, v=v)) * 16) * smooth(-.8, 1.2, w1)
    thin = np.exp(-np.abs(fbm(7, octaves=6, gain=.55, seed=254, u=u, v=v)) * 20) * smooth(0, 1.6, w2)
    c = tone(flat(rgb(204, 199, 189)), w2 * .03)
    c = mix(c, rgb(166, 160, 152), smooth(.2, 2.2, w1) * .45)
    c = mix(c, rgb(118, 112, 106), np.clip(vein * .7 + thin * .4, 0, .75))
    c = c * r.uniform(.94, 1.03, n * n)[i][..., None]
    m = smooth(.0003, .0011, a)
    c = mix(flat(rgb(112, 104, 92)), c, m)
    scuff = smooth(.0, 2.2, fbm(7, octaves=6, gain=.65, seed=255))
    c = mix(c, rgb(140, 128, 108), scuff * .10 + smooth(.006, 0, a) * .12)
    return dict(color=c, height=m * 1.5 + white(256, 1.5) * .02, rough=.16 + scuff * .22 + (1 - m) * .5, q=(84, 70, 78), size=1024)


def wood(n, seed, pal, knots=10, contrast=1.0, v=V):
    """Assi verticali: rende colore, altezza, distanza dal bordo, indice."""
    r = np.random.default_rng(seed)
    i = np.floor(U * n).astype(int) % n
    off = r.random(n)[i]
    vv = (v + off) % 1
    bend = fbm(6, 3, octaves=4, seed=seed + 1, u=U, v=vv) * .0016
    u = U + bend
    k = np.zeros((N, N)); swirl = np.zeros((N, N))
    for _ in range(knots):
        ku, kv, s = r.random(), r.random(), r.uniform(.004, .008)
        du, dv = (U - ku + .5) % 1 - .5, ((V - kv + .5) % 1 - .5) * .55
        same = i == int(ku * n)
        d = np.hypot(du, dv) / s
        k = np.maximum(k, smooth(1.0, .6, d) * same)
        swirl += np.exp(-(d / 2.4) ** 2) * same * np.sign(du) * s * 1.3
    u = u - swirl
    grain = fbm(150, 3, octaves=2, seed=seed + 2, u=u, v=vv) * .7 + fbm(60, 2, octaves=3, seed=seed + 3, u=u, v=vv)
    rings = np.sin((u * n * 6 + fbm(5, 2, octaves=3, seed=seed + 4, u=u, v=vv) * .8 + off * 9) * 2 * np.pi) * smooth(-.6, 1, fbm(4, 1, octaves=2, seed=seed + 5, u=u, v=vv))
    c = np.array(pal)[r.integers(0, len(pal), n)][i] * r.uniform(.86, 1.1, n)[i][..., None]
    c = tone(c, (grain * .055 + rings * .045) * contrast + fbm(3, 6, seed=seed + 6) * .05)
    c = mix(c, c * .42, k)
    return c, grain * .38 + rings * .25 - k * .6, grid_dist(n, U), i, r


@materiale
def assi_legno():
    n = 20
    c, h, a, i, r = wood(n, 270, [rgb(150, 122, 90), rgb(138, 110, 80), rgb(160, 134, 102), rgb(126, 102, 78), rgb(146, 126, 102)], 26)
    # Giunti di testa sfalsati e chiodi.
    cut = r.random(n)[i]
    dv = np.abs((V - cut + .5) % 1 - .5)
    gap = np.maximum(smooth(.0014, .0006, a + fbm(20, octaves=3, seed=271) * .0002), smooth(.0014, .0006, dv))
    x = (U * n) % 1
    nail = smooth(.0021, .0015, np.hypot(np.minimum(np.abs(x - .2), np.abs(x - .8)) / n, np.minimum(np.abs(dv - .008), np.abs(((V - cut) % .25 + .125) % .25 - .125))))
    c = mix(c, rgb(120, 116, 108), smooth(0, 2.2, fbm(6, 3, octaves=6, gain=.6, seed=272)) * .42)  # grigio da sole
    split = smooth(1.9, 2.5, fbm(110, 5, octaves=3, seed=273))
    c = c * (1 - .85 * gap[..., None]) * (1 - .45 * split[..., None])
    c = mix(c, rgb(52, 44, 38), nail * .85)
    c = mix(c, rgb(72, 60, 46), np.clip(stains(274) * .28 + smooth(.005, 0, a) * .22, 0, .5))
    h = h - gap * 12 - split * 2 - nail + r.normal(0, 1.2, n)[i] + (x - .5) * r.normal(0, 1.0, n)[i]
    return dict(color=c, height=h, rough=.74 + stains(275) * .1, scale=.9)


@materiale
def cassa_legno():
    # Una faccia di cassa intera: il mondo la adatta alla faccia del blocco.
    pal = [rgb(168, 136, 92), rgb(158, 126, 84), rgb(178, 148, 104), rgb(150, 122, 84)]
    c, h, a, i, r = wood(6, 290, pal, 9)
    cf, hf, _, _, _ = wood(8, 291, [rgb(152, 120, 78), rgb(144, 114, 76)], 8)
    e = np.minimum(np.minimum(U, 1 - U), np.minimum(V, 1 - V))
    vertical = np.minimum(U, 1 - U) < np.minimum(V, 1 - V)
    cfh, hfh = cf.transpose(1, 0, 2), hf.T
    frame = smooth(.128, .125, e)
    mid = smooth(.062, .059, np.abs(V - .5)) * (1 - frame)
    fc, fh = np.where(vertical[..., None], cf, cfh), np.where(vertical, hf, hfh)
    c, h = c * (1 - .85 * smooth(.0045, .002, a)[..., None]), h - 16 * smooth(.0045, .002, a) + r.normal(0, 1, 6)[i]
    c, h = mix(c, cfh, mid), h * (1 - mid) + mid * (hfh + 20)
    c, h = mix(c, fc, frame), h * (1 - frame) + frame * (fh + 24)
    # Ombra a contatto accanto alle tavole in rilievo.
    raised = np.maximum(frame, mid)
    c = c * (1 - .5 * np.clip(gauss(raised, 9) * 1.5, 0, 1) * (1 - raised))[..., None]
    seam = smooth(.0035, .001, np.abs(np.minimum(U, 1 - U) - np.minimum(V, 1 - V))) * frame
    c, h = c * (1 - .7 * seam[..., None]), h - seam * 8
    bolts = np.zeros((N, N))
    for bx, by in [(.03, .03), (.09, .09), (.03, .5 - .03), (.03, .5 + .03), (.09, .5)]:
        for x in (bx, 1 - bx):
            for y in {by, 1 - by}: bolts = np.maximum(bolts, smooth(.0095, .008, np.hypot(U - x, V - y)))
    c, h = mix(c, rgb(92, 88, 84), bolts * .9), h + bolts * 5
    c = c * (1 - .35 * smooth(.006, 0, e)[..., None])
    c = mix(c, rgb(84, 66, 44), np.clip(stains(292, 4) * .32, 0, .5))
    wear = smooth(1.4, 2.4, fbm(9, octaves=6, gain=.65, seed=293))
    c = mix(c, rgb(196, 172, 132), wear * raised * .35)
    return dict(color=c, height=h, rough=.7 + stains(294) * .12 - bolts * .25, metal=bolts * .7, scale=.32)


def container(base, seed):
    waves = 16
    f = (U * waves) % 1
    prof = smooth(.10, .24, f) * smooth(.90, .76, f)     # greca trapezoidale
    low, mid = fbm(3, octaves=5, seed=seed), fbm(12, octaves=6, gain=.62, seed=seed + 1)
    c = tone(flat(base), low * .05 + mid * .03)
    c = mix(c, base * .55 + .33, smooth(-.2, 2.2, fbm(4, 2, octaves=6, gain=.6, seed=seed + 2)) * .32)  # vernice cotta dal sole
    edge = smooth(.06, .02, np.abs(f - .24)) + smooth(.06, .02, np.abs(f - .76))
    field = fbm(9, octaves=7, gain=.66, seed=seed + 3) + edge * .55
    rust = smooth(1.75, 1.95, field)
    halo = smooth(1.35, 1.8, field) * (1 - rust)
    c = mix(c, rgb(124, 82, 56), halo * .45)
    c = mix(c, rust_color(seed + 4), rust)
    run = gauss(np.roll(rust, 40, 0), 3) * smooth(0, 1.6, fbm(70, 3, octaves=3, seed=seed + 5))
    c = mix(c, rgb(118, 72, 46), np.clip(run, 0, .5))
    c = mix(c, rgb(58, 52, 46), np.clip(stains(seed + 6) * .28 + drips(seed + 7, .3) + (1 - prof) * .14, 0, .5))
    scr = cracks(9, seed + 8, 1, 26, .05)
    c = mix(c, rgb(150, 146, 140), scr * .35 * (1 - rust))
    h = prof * 34 + mid * .25 + rust * (fbm(90, octaves=3, seed=seed + 9) * .5 - .8)
    return dict(color=c, height=h, rough=.48 + mid * .05 + rust * .4 + stains(seed + 6) * .12, metal=rust * .1, scale=.62, ao=.6)


@materiale
def container_blu(): return container(rgb(58, 86, 112), 310)
@materiale
def container_rosso(): return container(rgb(132, 62, 50), 330)


@materiale
def metallo_ruggine():
    c = rust_color(350)
    f, fine = fbm(6, octaves=8, gain=.68, seed=351), white(352, .8)
    paint = smooth(.55, .7, f)
    pc = tone(flat(rgb(104, 112, 108)), fbm(20, octaves=4, seed=353) * .05)
    c = mix(tone(c, fine * .06), pc, paint * .9)
    c = mix(c, rgb(70, 38, 24), smooth(.35, .55, f) * (1 - paint) * .6)
    a = np.minimum(grid_dist(2, U), grid_dist(2, V))
    j = smooth(.0024, .001, a)
    riv = smooth(.0042, .0034, np.hypot(np.minimum(np.abs(((U * 16) % 1) - .5) / 16, 1), np.abs(grid_dist(2, V) - .014)))
    riv = np.maximum(riv, smooth(.0042, .0034, np.hypot(np.abs(((V * 16) % 1) - .5) / 16, np.abs(grid_dist(2, U) - .014))))
    c = c * (1 - .6 * j[..., None]) * (1 - .22 * gauss(riv, 4)[..., None])
    c = mix(c, rgb(62, 42, 30), np.clip(drips(354, .45), 0, .5))
    h = paint * 1.1 + fbm(70, octaves=4, gain=.7, seed=355) * .55 * (1 - paint) + riv * 6 - j * 6 + fbm(3, seed=356) * 1.5
    return dict(color=c, height=h, rough=.88 - paint * .34 + fine * .02, metal=.12 * (1 - paint) + .0, scale=1.0)


@materiale
def lamiera_grecata():
    n = 28
    f = (U * n) % 1
    prof = .5 - .5 * np.cos(f * 2 * np.pi)
    sheet = np.floor(U * 4).astype(int)
    low, spang = fbm(3, octaves=5, seed=370), cells(5000, 371, k=1)
    sp = np.random.default_rng(372).normal(0, 1, 5000)[spang[1].reshape(N, N)]
    c = tone(flat(rgb(158, 160, 160)), low * .03 + sp * .022 + np.array([.02, -.04, .03, -.02])[sheet])
    lap = smooth(.0022, .0008, np.abs((V * 2 + .02) % 1 - .5) / 2)
    lapv = smooth(.0016, .0006, grid_dist(4, U))
    # Viti con rondella e colature di ruggine sotto.
    sv = np.minimum(np.abs((V * 2) % 1 - .56), np.abs((V * 2) % 1 - .06)) / 2
    su = np.abs(((U * n / 4) % 1) - .125) / (n / 4)
    screw = smooth(.0032, .0024, np.hypot(su, sv))
    field = fbm(8, octaves=7, gain=.66, seed=373) + lap * .8 + gauss(screw, 8) * 5
    rust = smooth(1.7, 2.5, field)
    run = sum(np.roll(gauss(screw, 2.2), s, 0) * (1 - s / 200) for s in range(8, 200, 16))
    c = mix(c, rgb(140, 92, 62), np.clip(run * .55 * smooth(-1, 1, fbm(60, 3, octaves=3, seed=374)), 0, .6))
    c = mix(c, rust_color(375), rust * .85)
    c = c * (1 - .5 * lap[..., None]) * (1 - .35 * lapv[..., None])
    c = mix(c, rgb(70, 68, 64), np.clip(stains(376) * .25 + drips(377, .3) + (1 - prof) * .12, 0, .5))
    h = prof * 22 - lap * 3 - lapv * 3 + screw * 5
    return dict(color=c, height=h, rough=.44 + stains(376) * .16 + rust * .4 + sp * .02, metal=.55 * (1 - rust), scale=.72, ao=.6)


@materiale
def grigliato():
    # Grigliato pressato: barre portanti fitte e traverse, sotto e' buio.
    a, b = np.abs((U * 64) % 1 - .5) / 64, np.abs((V * 32) % 1 - .5) / 32
    bar, tie = smooth(.0024, .0017, a), smooth(.0026, .0019, b)
    m = np.maximum(bar, tie)
    frame = smooth(.0078, .007, np.minimum(grid_dist(2, U), grid_dist(2, V)))
    m = np.maximum(m, frame)
    f = fbm(7, octaves=7, gain=.65, seed=390)
    c = tone(flat(rgb(112, 114, 114)), f * .06 + white(391, 1) * .03)
    rust = smooth(1.2, 2.0, f)
    c = mix(c, rust_color(392), rust * .8)
    c = mix(flat(rgb(20, 20, 21)), c, m)
    h = np.maximum(bar * 25, tie * 22); h = np.maximum(h, frame * 27)
    return dict(color=c, height=h, rough=.5 + rust * .35 + (1 - m) * .4, metal=m * (1 - rust) * .6, scale=.3, ao=.7)


@materiale
def acciaio_scuro():
    n = 4
    a = np.minimum(grid_dist(n, U), grid_dist(2, V)); i = (np.floor(U * n) + np.floor(V * 2) * n).astype(int)
    brushed = fbm(4, 200, octaves=2, seed=410)
    c = tone(flat(rgb(98, 102, 106)), brushed * .02 + fbm(4, octaves=6, seed=411) * .05) * np.random.default_rng(412).uniform(.92, 1.06, 8)[i][..., None]
    j = smooth(.0022, .0010, a)
    bolt = np.zeros((N, N))
    for x in (.05, .95):
        for y in (.05, .5, .95): bolt = np.maximum(bolt, smooth(.0045, .0036, np.hypot(((U * n) % 1 - x) / n, ((V * 2) % 1 - y * 1.0) / 2 * 1)))
    scr = np.clip(cracks(60, 413, 1, 14, .03) + cracks(10, 414, 1, 50, .02), 0, 1)
    worn = smooth(1.5, 2.3, fbm(9, octaves=7, gain=.66, seed=415) + smooth(.012, 0, a) * .7)
    c = mix(c, rgb(140, 142, 142), np.clip(scr * .35 + worn * .45, 0, .7))
    c = mix(c, rgb(48, 42, 36), np.clip(stains(416) * .35, 0, .5)) * (1 - .6 * j[..., None])
    c = mix(c, rgb(112, 114, 114), bolt * .5)
    return dict(color=c, height=bolt * 5 - j * 5 - scr * .2 + brushed * .03, rough=.46 + stains(416) * .2 - worn * .08 + brushed * .02, metal=.3, size=1024)


@materiale
def segnaletica_gialla():
    base = concrete(430, rgb(128, 125, 118), False, False)
    f = fbm(6, octaves=8, gain=.68, seed=431) + white(432, 1.1) * .25
    paint = 1 - smooth(1.45, 1.75, f)
    p = tone(flat(rgb(190, 150, 52)), fbm(5, octaves=5, seed=433) * .05 + white(434, 1) * .02)
    p = mix(p, rgb(120, 96, 48), np.clip(stains(435) * .4 + cracks(18, 436, 2, 30, .1) * .3, 0, .6))
    c = mix(base[0], p, paint)
    return dict(color=c, height=base[1] * .7 + paint * 1.2, rough=.82 - paint * .22, size=512)


def stamp(count, sizes, seed, squash=(.6, 1), order=True):
    """Sassi ovali sovrapposti: altezza e indice."""
    r = np.random.default_rng(seed)
    h, ids = np.zeros((N, N), np.float32), np.zeros((N, N), np.int32)
    ss = r.uniform(0, 1, count) ** 2.2 * (sizes[1] - sizes[0]) + sizes[0]
    for q, s in enumerate(np.sort(ss)[::-1] if order else ss):
        cx, cy, a, k, base = r.uniform(0, N), r.uniform(0, N), r.uniform(0, np.pi), r.uniform(*squash), r.uniform(-.3, .3) * s
        R = int(s * 1.25) + 2
        xs, ys = np.arange(int(cx) - R, int(cx) + R + 1), np.arange(int(cy) - R, int(cy) + R + 1)
        X, Y = np.meshgrid(xs - cx, ys - cy)
        x, y = (X * np.cos(a) + Y * np.sin(a)) / s, (Y * np.cos(a) - X * np.sin(a)) / (s * k)
        w = 1 + .10 * np.sin(np.arctan2(y, x) * 3 + a * 7) + .06 * np.sin(np.arctan2(y, x) * 5 + a * 3)
        d = 1 - (x * x + y * y) * w * w
        dome = np.where(d > 0, np.maximum(d, 0) ** .42 * s * .75 + base + 1.0, 0)
        ix = np.ix_(ys % N, xs % N)
        keep = dome > h[ix]
        h[ix] = np.where(keep, dome, h[ix]); ids[ix] = np.where(keep, q + 1, ids[ix])
    return h, ids


@materiale
def terra():
    low, mid, fine = fbm(3, octaves=5, seed=450), fbm(12, octaves=7, gain=.68, seed=451), white(452, .8)
    c = mix(flat(rgb(112, 90, 66)), rgb(140, 116, 88), smooth(-1.5, 1.5, low + mid * .4))
    c = tone(c, mid * .06 + fine * .05)
    h1, ids = stamp(1500, (1.5, 7), 453)
    mask = smooth(.3, 1.5, h1) * (fbm(4, octaves=4, seed=454) > -.4)[...]
    r = np.random.default_rng(455)
    c = mix(c, (rgb(136, 122, 104) * r.uniform(.75, 1.15, 1501)[:, None])[ids], mask * .85)
    c = mix(c, rgb(86, 88, 48), smooth(1.3, 2.4, fbm(7, octaves=7, gain=.7, seed=456)) * .4)
    k = cells(420, 457, *warp(.01, 9, 458))[0]
    dry = smooth(.0035, .0008, k[..., 1] - k[..., 0]) * smooth(.3, 1.2, fbm(3, octaves=4, seed=459))
    c = c * (1 - .35 * dry[..., None])
    return dict(color=c, height=low * 7 + mid * 3.2 + fine * .4 + h1 * mask * 2.2 - dry * 5, rough=.95, q=(80, 72, 75))


@materiale
def sabbia():
    u, v = warp(.012, 4, 470)
    low, mid, fine = fbm(3, octaves=5, seed=471), fbm(16, octaves=6, gain=.6, seed=472), white(473, .8)
    ph = (v * 30 + fbm(4, octaves=4, seed=474) * .55 + u * 2) * 2 * np.pi
    ripple = (np.sin(ph) + .28 * np.sin(2 * ph + 1.2)) * smooth(-.9, .9, fbm(3, octaves=4, seed=475))
    c = tone(flat(rgb(198, 172, 130)), low * .035 + mid * .02 + fine * .04 + ripple * .025)
    c = mix(c, rgb(170, 140, 100), smooth(.2, 2.2, fbm(4, octaves=6, seed=476)) * .35)
    grains = (fine > 3.0) * 1.0
    c = c * (1 - .3 * gauss(grains, .8)[..., None])
    h1, ids = stamp(160, (1.5, 5), 477)
    m = smooth(.3, 1.5, h1)
    c = mix(c, rgb(150, 132, 108), m * .7)
    return dict(color=c, height=ripple * 4.0 + low * 9 + mid * 1.6 + fine * .25 + h1 * 2 * m, rough=.93, q=(80, 72, 75))


@materiale
def ghiaia():
    h, ids = stamp(16000, (3.2, 15), 490)
    r = np.random.default_rng(491)
    pal = np.array([rgb(138, 132, 122), rgb(120, 116, 110), rgb(156, 146, 130), rgb(132, 118, 100), rgb(100, 98, 96), rgb(168, 160, 148)])
    c = pal[r.integers(0, 6, 16001)][ids] * r.uniform(.8, 1.12, 16001)[ids][..., None]
    c = tone(c, fbm(50, octaves=4, gain=.7, seed=492) * .05 + white(493, .8) * .03)
    gap = smooth(3.5, .3, h)
    c = mix(c, rgb(78, 68, 56), gap)
    c = mix(c, rgb(122, 108, 88), stains(494) * .32)
    return dict(color=c, height=h * 2.0 + fbm(4, seed=495) * 5, rough=.9, scale=.8, q=(78, 74, 75))


@materiale
def erba():
    r = np.random.default_rng(510)
    n = 46000
    ground = tone(flat(rgb(78, 70, 48)), fbm(16, octaves=6, gain=.7, seed=511) * .12)
    col, hh = (ground * 255).astype(np.float32), np.zeros((N, N), np.float32)
    lush = fbm(4, octaves=5, seed=512); dry = fbm(5, octaves=5, seed=513)
    x, y = r.uniform(0, N, n), r.uniform(0, N, n)
    pal = np.array([rgb(92, 106, 52), rgb(80, 96, 46), rgb(108, 118, 62), rgb(70, 86, 42), rgb(120, 124, 72)]) * 255
    for q in range(n):
        g = lush[int(y[q]) % N, int(x[q]) % N]
        if r.random() > .72 + g * .22: continue
        t = q / n
        a, l = r.uniform(0, 2 * np.pi), r.uniform(7, 19)
        b = a + r.normal(0, .5)
        p = np.array([[0, 0], [np.cos(a) * l * .5, np.sin(a) * l * .5], [np.cos(a) * l * .5 + np.cos(b) * l * .5, np.sin(a) * l * .5 + np.sin(b) * l * .5]])
        k = pal[r.integers(0, 5)] * (.58 + .5 * t) * r.uniform(.88, 1.1)
        if dry[int(y[q]) % N, int(x[q]) % N] + r.normal(0, .5) > 1.3: k = np.array([150, 134, 84]) * (.65 + .4 * t)
        for dx in ([0] + ([N] if x[q] < 24 else []) + ([-N] if x[q] > N - 24 else [])):
            for dy in ([0] + ([N] if y[q] < 24 else []) + ([-N] if y[q] > N - 24 else [])):
                pts = [np.round((p + [x[q] + dx, y[q] + dy]) * 8).astype(np.int32)]
                cv2.polylines(col, pts, False, k.tolist(), 2 if r.random() < .45 else 1, cv2.LINE_AA, 3)
                cv2.polylines(hh, pts, False, float(4 + 14 * t), 2, cv2.LINE_AA, 3)
    return dict(color=mix(col / 255, rgb(116, 106, 66), smooth(.4, 2.4, dry) * .18), height=hh * 1.1 + lush * 6, rough=.9, scale=.8, q=(78, 70, 72), cavity=.45)


@materiale
def neve():
    low, mid, fine = fbm(3, octaves=5, gain=.45, seed=530), fbm(14, octaves=5, gain=.5, seed=531), white(532, 1)
    drift = fbm(3, 7, octaves=5, gain=.45, seed=533)
    c = tone(flat(rgb(226, 230, 236)), low * .012 + drift * .012 + fine * .010)
    c = mix(c, rgb(198, 208, 222), smooth(.3, 2.4, -low - mid * .3) * .4)
    c = mix(c, rgb(168, 160, 148), smooth(1.7, 2.7, fbm(9, octaves=7, gain=.66, seed=534)) * .30)
    return dict(color=c, height=low * 14 + drift * 9 + mid * 2.8 + fine * .35, rough=.72 + mid * .04 - (white(535, .7) > 2.6) * .4, q=(82, 74, 75))


@materiale
def ghiaccio():
    low, mid = fbm(3, octaves=5, seed=550), fbm(8, octaves=7, gain=.62, seed=551)
    c = mix(flat(rgb(122, 152, 172)), rgb(172, 194, 206), smooth(-1.4, 1.6, low + mid * .4))
    k = np.clip(cracks(12, 552, 1, 95, .16) + cracks(26, 553, 1, 40, .2) * .7, 0, 1)
    d, _ = cells(60, 554, *warp(.01, 7, 555)); web = smooth(.0045, .0005, d[..., 1] - d[..., 0])
    c = mix(c, rgb(214, 226, 232), np.clip(k * .65 + web * .35 + gauss(k, 6) * .5, 0, .8))
    bub = cells(1800, 556, k=1)[0].reshape(N, N)
    c = mix(c, rgb(222, 232, 238), smooth(.0022, .001, bub) * .4)
    snow = smooth(.6, 3.2, fbm(5, octaves=7, gain=.6, seed=557)) * .8
    c = mix(c, rgb(222, 227, 234), snow * .85)
    return dict(color=c, height=low * 3 + mid * .5 - k * 1.2 + snow * 4, rough=.13 + snow * .6 + k * .3 + smooth(0, 2, mid) * .15, size=1024, q=(80, 72, 75))


@materiale
def roccia():
    u, v = warp(.010, 5, 570)
    h, c0 = 0, 0
    for q, (n, a) in enumerate([(22, 1.0), (90, .5), (380, .22)]):
        d, i = cells(n, 571 + q, u, v)
        r = np.random.default_rng(580 + q)
        gx, gy, b = r.normal(0, 1, n)[i[..., 0]], r.normal(0, 1, n)[i[..., 0]], r.normal(0, 1, n)[i[..., 0]]
        e = np.clip((d[..., 1] - d[..., 0]) * np.sqrt(n) * 2.2, 0, 1)
        h = h + a * (e ** .6 * 34 + b * 13); c0 = c0 + a * b
    strata = fbm(3, 22, octaves=5, gain=.6, seed=584, u=u, v=v)
    mid, fine = fbm(12, octaves=7, gain=.68, seed=585), white(586, .8)
    h = h + strata * 7 + mid * 6 + fine * .4
    c = mix(flat(rgb(112, 106, 98)), rgb(146, 136, 120), smooth(-1.4, 1.4, c0 + strata * .6))
    c = tone(c, mid * .08 + fine * .04)
    hh = (h - gauss(h, 14)); c = tone(c, np.clip(hh / 40, -.35, .25))
    c = mix(c, rgb(96, 98, 70), smooth(1.0, 2.3, fbm(7, octaves=7, gain=.65, seed=587)) * .35)
    return dict(color=c, height=h, rough=.9, scale=.55)


@materiale
def tegole():
    # Coppi: file verticali di canali, sovrapposti ogni 40 cm.
    cols, rows = 18, 10
    col = np.floor(U * cols).astype(int)
    f = (U * cols) % 1 - .5
    r = np.random.default_rng(600)
    y = (V * rows + r.uniform(-.06, .06, cols)[col]) ; row = np.floor(y).astype(int) % rows
    t = y % 1
    i = col * rows + row
    over = np.abs(f) < .33
    curve = np.where(over, np.sqrt(np.clip(1 - (f / .36) ** 2, 0, 1)) * 52, 6 + 40 * np.clip((np.abs(f) - .33) / .17, 0, 1) * 0)
    n = cols * rows
    pal = np.array([rgb(166, 98, 66), rgb(150, 84, 56), rgb(180, 116, 80), rgb(140, 82, 60), rgb(172, 108, 74), rgb(156, 104, 80)])
    c = pal[r.integers(0, 6, n)][i] * r.uniform(.85, 1.1, n)[i][..., None]
    mid, fine = fbm(20, octaves=6, gain=.68, seed=601), white(602, .9)
    c = tone(c, mid * .07 + fine * .035)
    c = np.where(over[..., None], c, c * .62)
    lip = smooth(.965, 1, t) + smooth(.02, .0, t)
    c = c * (1 - .5 * np.clip(lip, 0, 1)[..., None])
    c = c * (1 - .35 * smooth(.16, .0, t)[..., None])
    c = mix(c, rgb(110, 108, 78), smooth(.8, 2.0, fbm(8, octaves=7, gain=.66, seed=603)) * .5)
    c = mix(c, rgb(66, 56, 48), stains(604) * .3)
    c = c * .8 + c.mean(-1, keepdims=True) * .2
    h = curve + t * 16 + mid * 1.0 + r.normal(0, 2, n)[i]
    return dict(color=c, height=h, rough=.87, scale=.5, ao=.8)


@materiale
def moquette():
    r = white(620, .8); loop = np.abs(np.sin(U * 160 * np.pi)) * np.abs(np.sin(V * 160 * np.pi))
    i = (np.floor(U * 8) + np.floor(V * 8) * 8).astype(int); turn = (np.floor(U * 8) + np.floor(V * 8)) % 2
    rib = np.where(turn == 0, np.sin(U * 256 * np.pi), np.sin(V * 256 * np.pi))
    c = tone(flat(rgb(92, 98, 108)), r * .10 + loop * .06 + rib * .03 + np.random.default_rng(621).normal(0, .025, 64)[i])
    c = tone(c, fbm(5, octaves=6, seed=622) * .05)
    c = mix(c, rgb(70, 62, 54), stains(623) * .14)
    a = np.minimum(grid_dist(8, U), grid_dist(8, V)); j = smooth(.0016, .0004, a)
    return dict(color=c * (1 - .25 * j[..., None]), height=loop * 2 + r * .8 + rib * .6 - j * 2, rough=.97, size=512, orm=256)


@materiale
def cartongesso():
    mid = fbm(40, octaves=4, gain=.6, seed=640)
    c = tone(flat(rgb(204, 201, 192)), fbm(3, octaves=5, seed=641) * .015 + mid * .008)
    a = grid_dist(2, U)
    c = c * (1 - .05 * smooth(.010, .0, a)[..., None])
    seam = smooth(.0012, .0004, a)
    c = mix(c, rgb(150, 142, 126), stains(642) * .16 + smooth(1.6, 2.6, fbm(7, octaves=6, gain=.6, seed=643)) * .22)
    sc = np.clip(cracks(14, 644, 1, 16, .04), 0, 1)
    c = mix(c, rgb(120, 114, 106), sc * .35)
    dent = smooth(2.1, 2.5, fbm(13, octaves=4, seed=645))
    return dict(color=c * (1 - .12 * seam[..., None]), height=mid * .22 - seam * 1.2 - sc * .5 - dent * 3, rough=.78, size=1024, q=(82, 72, 75), orm=256)


LUCI = [(1, 1), (4, 4)]  # pannelli luminosi del controsoffitto, su una griglia di 6 x 6


@materiale
def controsoffitto():
    n = 6
    x, y = np.floor(U * n).astype(int), np.floor(V * n).astype(int)
    a = np.minimum(grid_dist(n, U), grid_dist(n, V))
    lamp = np.zeros((N, N), bool)
    for lx, ly in LUCI: lamp |= (x == lx) & (y == ly)
    bar = smooth(.0040, .0034, a)
    d, i = cells(9000, 660, k=1)
    hole = smooth(.0017, .0009, d.reshape(N, N)) * (np.random.default_rng(661).random(9000)[i.reshape(N, N)] > .35)
    mid = fbm(50, octaves=4, gain=.7, seed=662)
    c = tone(flat(rgb(196, 194, 186)), mid * .02 + np.random.default_rng(663).normal(0, .02, 36)[x + y * n]) * (1 - .30 * hole[..., None])
    wet = smooth(1.7, 2.2, fbm(5, octaves=5, seed=664))
    ring = np.exp(-((fbm(5, octaves=5, seed=664) - 1.75) / .10) ** 2)
    c = mix(c, rgb(166, 142, 104), np.clip(wet * .30 + ring * .35, 0, .6))
    c = c * (1 - .28 * smooth(.010, .004, a)[..., None])
    fx = np.abs((U * n * 4) % 1 - .5)
    panel = tone(flat(rgb(246, 247, 244)), -.10 * smooth(.35, .5, fx))
    c = np.where(lamp[..., None], panel, c)
    c = mix(c, rgb(206, 206, 202), bar)
    glow = lamp * (1 - bar)
    # Il canale metallo dei materiali luminosi dice dove c'e' la luce (vedi lit.frag).
    return dict(color=c, height=bar * 6 - hole * 2.5 * ~lamp + mid * .4 * ~lamp, rough=.9 - glow * .5, metal=glow, size=1024)


@materiale
def vetro():
    s = smooth(.2, 2.4, fbm(5, octaves=7, gain=.6, seed=680))
    c = mix(flat(rgb(148, 170, 172)), rgb(178, 182, 172), s * .5)
    return dict(color=c, height=fbm(4, octaves=3, seed=681) * .5, rough=.06 + s * .16 + drips(682, .10), size=512, orm=512)


@materiale
def legno_scuro():
    # Parquet a correre: listoni orizzontali lungo V, giunti sfalsati.
    n, r = 26, np.random.default_rng(700)
    i = np.floor(U * n).astype(int); off = r.random(n)[i]
    seg = np.floor((V + off) * 3).astype(int) % 3
    c, h, a, _, _ = wood(n, 701, [rgb(96, 64, 42), rgb(84, 56, 38), rgb(108, 74, 50), rgb(76, 50, 34)], 12, 1.1)
    c = c * r.uniform(.84, 1.16, n * 3)[i * 3 + seg][..., None]
    dv = grid_dist(3, (V + off) % 1)
    gap = np.maximum(smooth(.0010, .0004, a), smooth(.0010, .0004, dv))
    c = c * (1 - .7 * gap[..., None])
    worn = smooth(.4, 2.4, fbm(5, octaves=7, gain=.62, seed=702))
    c = mix(c, rgb(128, 100, 74), worn * .16)
    sc = cracks(30, 703, 1, 14, .06)
    c = mix(c, rgb(140, 112, 86), sc * .25)
    return dict(color=c, height=h * .35 - gap * 2.5, rough=.38 + worn * .28 + gap * .3 + h * .02)


@materiale
def gomma():
    # Tappeto di gomma a bolli tondi.
    k = 32
    x, y = (U * k) % 1 - .5, (V * k) % 1 - .5
    b = smooth(.34, .27, np.hypot(x, y))
    a = np.minimum(grid_dist(2, U), grid_dist(2, V)); j = smooth(.0018, .0008, a)
    c = tone(flat(rgb(54, 54, 55)), fbm(6, octaves=6, seed=720) * .06 + white(721, 1) * .04 + b * .05)
    c = mix(c, rgb(110, 102, 90), np.clip(smooth(.1, 2.4, fbm(4, octaves=7, gain=.62, seed=722)) * .2 * (1 - b * .4), 0, .6))
    return dict(color=c * (1 - .5 * j[..., None]), height=b * 5 - j * 4, rough=.78 - b * .14, size=512, scale=.8)


if __name__ == "__main__":
    for name in sys.argv[1:] or M:
        save(name, **M[name]()); print(name, flush=True)
