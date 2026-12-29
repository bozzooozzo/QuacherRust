"""Colori, rilievo fine, ruvidita' e metallo di ogni materiale. Tutto e' dipinto in 3D, quindi senza cuciture."""
from corpo import *

C = lambda h: np.array([int(h[i:i+2], 16) for i in (0, 2, 4)], np.float32) / 255
def mix(a, b, t): return a + (b - a) * np.clip(t, 0, 1)[:, None]
def fill(p, c): return np.repeat(c[None], len(p), 0)

def camo(p, style, cs):
    c = [C(x) for x in cs]; edge = lambda n, t: np.clip((n - t) * 9 + .5, 0, 1)
    if style == 'bosco':      # macchie frastagliate e rametti scuri
        w = p + .012 * np.stack([noise(p, 16, i) for i in range(3)], 1)
        o = fill(p, c[0]); o = mix(o, c[1], edge(noise(w, (6, 9, 6), 0), .25)); o = mix(o, c[2], edge(noise(w + 3, (7, 11, 7), 1), .75))
        return mix(o, c[3], edge(-np.abs(noise(w, (5, 8, 5), 2)), -.10))
    if style == 'dune':       # pennellate orizzontali
        w = p + .010 * np.stack([noise(p, 13, i) for i in range(3)], 1)
        o = fill(p, c[0]); o = mix(o, c[1], edge(noise(w, (4, 17, 4), 0), .45)); return mix(o, c[2], edge(noise(w + 5, (5, 21, 5), 1), 1.0))
    if style == 'schegge':    # chiazze squadrate sparse
        q = np.floor(p / .011) * .011
        o = fill(p, c[0]); o = mix(o, c[1], edge(noise(q, (5, 8, 5), 0), .65)); return mix(o, c[2], edge(noise(q + 4, (7, 9, 7), 1), 1.05))
    if style == 'quadri':     # flanella: trama a scacchi lungo gli assi del corpo
        u = np.where(np.abs(p[:, 0]) > .2, (np.abs(p[:, 0]) * .62 - p[:, 1] * .78) + p[:, 2] * .3, p[:, 1]); v = np.where(np.abs(p[:, 0]) > .2, p[:, 2] + .3 * p[:, 0], p[:, 0] * np.where(np.abs(p[:, 2]) > .05, 1, .3) + p[:, 2] * .7)
        s = lambda x, a, b: smooth(b, b - .1, np.abs((x / a) % 1 - .5) * 2)
        o = fill(p, c[0]); o = mix(o, c[1], .55 * s(u, .062, .52)); o = mix(o, c[1], .55 * s(v, .062, .52)); return mix(mix(o, c[2], .6 * s(u + .016, .062, .1)), c[2], .6 * s(v + .016, .062, .1))
    return fill(p, c[0])

def seams(p):
    """Distanza da cuciture verosimili: fianchi di gambe e maniche, spalle."""
    leg = np.where(p[:, 1] < .92, np.abs(p[:, 2] + .012), 1); arm = np.where(np.abs(p[:, 0]) > .22, np.abs(p[:, 2] + .03 - .5 * np.maximum(np.abs(p[:, 0]) - .36, 0)), 1)
    q = p * np.sign(p[:, :1]) * A(1, 0, 0) + p * A(0, 1, 1); arm_hole = np.where(p[:, 1] > 1.2, np.abs((q - S) @ D1 - .028), 1)
    return np.minimum(np.minimum(leg, arm), arm_hole)

def molle(p):
    y = (p[:, 1] / .036) % 1; t = np.minimum((p[:, 0] / .036) % 1, 1 - (p[:, 0] / .036) % 1) * .036
    return smooth(.10, .17, y) * smooth(.80, .73, y), t

def height(kind, p, bone):
    """Rilievo fine in metri, sommato alla forma."""
    if kind in ('tessuto', 'quadri', 'jeans'):
        s = seams(p); return .00022 * noise(p, 55, 1) + .00012 * noise(p, 90, 0) - .0011 * np.exp(-(s / .0016) ** 2) + .0006 * np.exp(-((s - .006) / .0035) ** 2)
    if kind == 'cordura':
        w, t = molle(p); m = w * ((np.abs(p[:, 2]) > .10) & (bone != 'x')) * (np.abs(p[:, 0]) < .125)
        return .00016 * noise(p, 80, 1) + .0016 * m * (1 - .8 * np.exp(-(t / .0022) ** 2))
    if kind == 'maglia': return .00035 * np.sin(p[:, 1] * 2 * np.pi / .0075) + .0002 * noise(p, 60)
    if kind == 'cinghia': return .00025 * np.sin((p[:, 0] + p[:, 1] + p[:, 2]) * 2 * np.pi / .006)
    if kind == 'cuoio':
        x = np.abs(p[:, 0]) - .128; f = smooth(.0, .02, p[:, 2] - .012) * smooth(.085, .11, p[:, 1]) * (p[:, 1] < .3); z = (p[:, 1] / .021) % 1
        lace = np.exp(-((np.abs((z + x * 11) % 1 - .5)) / .10) ** 2) + np.exp(-((np.abs((z - x * 11) % 1 - .5)) / .10) ** 2)
        return .0003 * noise(p, 45) - .0002 * np.abs(noise(p, 28, 1)) + .0024 * f * np.minimum(lace, 1) * smooth(.026, .021, np.abs(x)) - .0014 * f * np.exp(-((np.abs(x) - .028) / .002) ** 2)
    if kind == 'gomma': return np.where(p[:, 1] < .05, .0016 * np.sign(np.sin(p[:, 2] * 2 * np.pi / .017)) * smooth(.022, .010, p[:, 1]), 0) + .0001 * noise(p, 60)
    if kind == 'capelli': return .0011 * noise(p, (60, 9, 45)) + .0006 * noise(p, (90, 14, 90), 1)
    if kind == 'pelle': return .00012 * noise(p, 70) + .0001 * noise(p, 40, 1)
    if kind == 'guanto': return .0002 * noise(p, 70) + .0001 * noise(p, 95, 2)
    if kind == 'plastica': return .00005 * noise(p, 95)
    return np.zeros(len(p), np.float32)

def paint(kind, cs, p, n, wear, cav, look):
    """-> colore sRGB, ruvidita', metallo. wear = spigoli, cav = incavi (0..1)."""
    k = len(p); R = np.full(k, .85, np.float32); M = np.zeros(k, np.float32); lum = 1 + .05 * noise(p, 30) + .05 * noise(p, 5, 1)
    if kind in ('tessuto', 'quadri', 'jeans'):
        c = camo(p, cs[0], cs[1]); s = seams(p); c = c * (1 - .18 * np.exp(-(s / .002) ** 2))[:, None]
        if kind == 'jeans': c = mix(c, C('8ea3b8'), .45 * smooth(.02, .09, p[:, 2]) * smooth(.95, .7, p[:, 1]) * smooth(.36, .5, p[:, 1]) + .5 * wear)
        c = mix(c, c * 1.22 + .03, .7 * wear); dust = smooth(.42, .22, p[:, 1]) * (.45 + .2 * noise(p, 8)); c = mix(c, C('8a7d68'), .42 * dust); R[:] = .88
    elif kind == 'cordura':
        c = camo(p, 'x', cs[1]); w, t = molle(p); m = w * (np.abs(p[:, 2]) > .10) * (np.abs(p[:, 0]) < .125); c = c * (1 + .10 * m)[:, None]; c = mix(c, c * 1.35 + .04, .55 * wear); R[:] = .80
    elif kind == 'pelle':
        base = C(cs[1][0]); c = fill(p, base); y, z, x = p[:, 1], p[:, 2], np.abs(p[:, 0]); f = smooth(.03, .06, z) * (y > 1.5)
        red = np.exp(-(((p - A(0, 1.626, .115)) / A(.020, .016, .03)) ** 2).sum(1)) + .8 * np.exp(-(((np.stack([x, y, z], 1) - A(.043, 1.625, .08)) / A(.022, .018, .04)) ** 2).sum(1)) + np.exp(-(((np.stack([x, y], 1) - A(.080, 1.645)) / A(.012, .035)) ** 2).sum(1))
        c = c * (1 - np.array([.0, .11, .11], np.float32) * np.clip(red, 0, 1)[:, None])
        stub = f * smooth(1.612, 1.590, y - .35 * np.maximum(x - .03, 0)) * cs[2].get('barba', .5); c = mix(c, base * np.array([.60, .60, .66], np.float32), .55 * stub * (.8 + .3 * noise(p, 95)))
        brow = f * smooth(.0046, .0022, np.abs(y - 1.6735 - .12 * np.minimum(x - .03, 0) + .35 * np.maximum(x - .042, 0))) * smooth(.010, .015, x) * smooth(.056, .050, x)
        c = mix(c, C(cs[2].get('peli', '2a2019')), .85 * brow * (.85 + .2 * noise(p, (95, 40, 60))))
        lid = f * np.exp(-(((np.stack([x, y], 1) - A(.0315, 1.6525)) / A(.020, .0095)) ** 2).sum(1)); c = c * (1 - .30 * lid)[:, None]
        if cs[2].get('eta'): c = c * (1 - .16 * f * np.exp(-((np.abs(y - 1.69) % .011 - .0055) / .0014) ** 2) * (y > 1.68))[:, None]
        if cs[2].get('trucco'): c = mix(c, C('1c1e1a'), .8 * smooth(.022, .015, np.abs(y - 1.652)) * (y > 1.5))
        R[:] = .52; R += .1 * noise(p, 30)
    elif kind == 'labbra': c = fill(p, C(cs[1][0]) * np.array([.84, .68, .65], np.float32)); R[:] = .45; c = c * np.where(np.abs(p[:, 1] - 1.5898) < .0012, .45, 1)[:, None]
    elif kind == 'occhio':
        x = np.abs(p[:, 0]) - .0308; r = np.hypot(x - look[0], p[:, 1] - 1.6525 - look[1]); c = fill(p, C('cfc8c0')); c = mix(c, C(cs[1][0]), smooth(.0064, .0056, r)); c = mix(c, C('0a0a0a'), smooth(.0030, .0024, r))
        c = c * smooth(1.6615, 1.655, p[:, 1])[:, None] ** .6; R[:] = .12
    elif kind == 'capelli': c = fill(p, C(cs[1][0])); c = c * (1 + .22 * noise(p, (70, 10, 50)))[:, None]; R[:] = .62
    elif kind == 'maglia': c = fill(p, C(cs[1][0])); c = c * (1 + .08 * np.sin(p[:, 1] * 2 * np.pi / .0075))[:, None]; R[:] = .92
    elif kind == 'cuoio': c = fill(p, C(cs[1][0])); c = mix(c, C(cs[1][1]), .5 * wear + .25 * np.maximum(noise(p, 14), 0)); c = mix(c, C('8a7d68'), .35 * smooth(.12, .03, p[:, 1])); R[:] = .55; R += .10 * noise(p, 20)
    elif kind == 'gomma': c = fill(p, C(cs[1][0])); c = mix(c, c * 1.5 + .05, .4 * wear); c = mix(c, C('6d6252'), np.where(p[:, 1] < .05, .35, 0)); R[:] = .78
    elif kind == 'plastica': c = fill(p, C(cs[1][0])); c = mix(c, c * 1.5 + .06, .6 * wear); R[:] = .55; R += .06 * noise(p, 25)
    elif kind == 'elmetto': c = camo(p, cs[0], cs[1]); c = mix(c, c * .55, .8 * np.maximum(noise(p, 60) - 2.0, 0)); c = mix(c, c * 1.3 + .04, .5 * wear); R[:] = .72
    elif kind == 'lente': c = mix(fill(p, C(cs[1][0])), C(cs[1][1]), smooth(1.63, 1.68, p[:, 1])); R[:] = .08; M[:] = .55
    elif kind == 'cinghia': c = fill(p, C(cs[1][0])); c = mix(c, c * 1.4 + .03, .5 * wear); R[:] = .75
    elif kind == 'metallo': c = fill(p, C(cs[1][0])); R[:] = .38; M[:] = 1
    else: c = fill(p, C(cs[1][0])); c = mix(c, c * 1.3 + .03, .5 * wear); R[:] = .82
    c = c * lum[:, None] * (1 - .35 * cav)[:, None]
    return np.clip(c, .012, .93), np.clip(R, .05, 1), M

# materiale del campo -> (tipo, (disegno, colori, opzioni))
def table(**k):
    t = dict(gomma=('gomma', 'x', ['26272a']), plastica=('plastica', 'x', ['2b2d30']), cinghia=('cinghia', 'x', ['3a3b34']), cuoio=('cuoio', 'x', ['4a3526', '7d6147']), guanto=('guanto', 'x', ['35373a']),
             velcro=('cinghia', 'x', ['1f2022']), capelli=('capelli', 'x', ['2e2119']), barba=('capelli', 'x', ['2e2119']), fascia=('maglia', 'x', ['e6e6e6']), occhio=('occhio', 'x', ['5a4630']), lente=('lente', 'x', ['15181c', '3b4650']), basco=('maglia', 'x', ['5c1f2b']))
    t.update(k); return {n: (v[0], (v[1], v[2], v[3] if len(v) > 3 else {})) for n, v in t.items()}
bosco = ['6a6d47', '464e2f', '8b7a55', '2b2c20']; dune = ['b59f78', '8f7650', 'd2c09a']; neve = ['c9ced2', '9aa3aa', '727c84']
PELLE = ['c99a7c', '8f6347', 'b98a68', 'd8ab8f', 'c99a7c', 'd4a488', 'c08f6f', 'c39577']
def skin(i, **o): return dict(pelle=('pelle', 'x', [PELLE[i]], o), labbra=('labbra', 'x', [PELLE[i]]))
TAVOLE = [
    table(giacca=('tessuto', 'bosco', bosco), pantaloni=('tessuto', 'bosco', bosco), gilet=('cordura', 'x', ['5d6143']), elmetto=('elmetto', 'x', ['5a5f42']), guanto=('guanto', 'x', ['4c4a38']), **skin(0, barba=.6)),
    table(giacca=('tessuto', 'x', ['5b6169']), pantaloni=('tessuto', 'x', ['50565e']), gilet=('cordura', 'x', ['3b4047']), elmetto=('elmetto', 'x', ['474c53']), maglia=('maglia', 'x', ['2a2c30']), cuoio=('cuoio', 'x', ['2a2b2d', '55565a']), cinghia=('cinghia', 'x', ['2c2f33']), **skin(1)),
    table(giacca=('tessuto', 'dune', dune), pantaloni=('tessuto', 'dune', dune), gilet=('cordura', 'x', ['8a7650']), sciarpa=('tessuto', 'x', ['c9b78f']), cinghia=('cinghia', 'x', ['6b5b3e']), cuoio=('cuoio', 'x', ['8c6c48', 'b59a72']), guanto=('guanto', 'x', ['7c6a4a']), capelli=('capelli', 'x', ['2b2019']), barba=('capelli', 'x', ['33261d']), lente=('lente', 'x', ['1a1512', '5a4630']), **skin(2, barba=1.)),
    table(giacca=('tessuto', 'bosco', ['3f4a36', '2f3a2b', '59603f', '20261d']), pantaloni=('tessuto', 'x', ['5a5342']), gilet=('cordura', 'x', ['4d4a37']), maglia=('maglia', 'x', ['3b3f33']), capelli=('capelli', 'x', ['5a3626']), occhio=('occhio', 'x', ['4d6a4a']), **skin(3, barba=0, peli='4a2f1e', trucco=False)),
    table(giacca=('tessuto', 'x', ['34373d']), pantaloni=('tessuto', 'x', ['31343a']), gilet=('cordura', 'x', ['25272b']), elmetto=('elmetto', 'x', ['2c2f34']), maglia=('maglia', 'x', ['212327']), cuoio=('cuoio', 'x', ['222326', '47484c']), cinghia=('cinghia', 'x', ['1e2023']), guanto=('guanto', 'x', ['26282b']), lente=('lente', 'x', ['0c2a1c', '1d5a3a']), **skin(4)),
    table(giacca=('tessuto', 'schegge', neve), pantaloni=('tessuto', 'x', ['a9b0b5']), gilet=('cordura', 'x', ['7d868d']), zaino=('cordura', 'x', ['8d969b']), elmetto=('elmetto', 'schegge', neve), maglia=('maglia', 'x', ['5f676e']), cinghia=('cinghia', 'x', ['5a6167']), cuoio=('cuoio', 'x', ['4b4c4d', '85878a']), guanto=('guanto', 'x', ['4a5056']), lente=('lente', 'x', ['3a2412', 'b0703a']), **skin(5)),
    table(giacca=('tessuto', 'x', ['2f3c55']), pantaloni=('tessuto', 'x', ['73777a']), gilet=('cordura', 'x', ['2c2e32']), capelli=('capelli', 'x', ['2e2119']), barba=('capelli', 'x', ['3a2a1e']), cinghia=('cinghia', 'x', ['25272a']), **skin(6, barba=.8, eta=True, peli='2e2119')),
    table(giacca=('quadri', 'quadri', ['8c3f2a', '4a2720', 'c9a56a']), pantaloni=('jeans', 'x', ['4d6380']), gilet=('cordura', 'x', ['6b5338']), zaino=('cordura', 'x', ['5b5b45']), cappello=('tessuto', 'x', ['4d5136']), capelli=('capelli', 'x', ['6e6963']), barba=('capelli', 'x', ['8a847c']), cuoio=('cuoio', 'x', ['5a3a24', '94704e']), guanto=('guanto', 'x', ['6b5136']), **skin(7, barba=1., eta=True, peli='6b655e')),
]
