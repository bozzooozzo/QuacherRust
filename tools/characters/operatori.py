"""Equipaggiamento e schede degli otto operatori. Ogni operatore = (corpo, testa, mani, fascia) come campi separati."""
from corpo import *

def ybox(base, grow, y0, y1, xmax=9, k=.008):
    """Fascia attorno al busto tra y0 e y1."""
    s = base.grow(grow)
    return Shape(lambda p: -smin(smin(-s(p), -(np.abs(p[:, 1] - (y0+y1)/2) - (y1-y0)/2), k), xmax - np.abs(p[:, 0]), k), (s.lo[0], y0-.01, s.lo[2]), (s.hi[0], y1+.01, s.hi[2]))

def pouch(f, c, h, mat, ang=0, bone='=torace', flap=True, r=.007):
    """Tasca con patta; ang = giro attorno al corpo in gradi."""
    R = rot('y', ang); c = A(*c); o = lambda x, y, z: c + R @ A(x, y, z)
    puff = lambda p: .0022 * noise(p, 9, 1)
    f.add(box(c, h, r, R, bend=0).disp(puff, .006), mat, bone, .003)
    if flap:
        f.add(box(o(0, h[1]*.62, .004), (h[0]*1.05, h[1]*.42, h[2]*1.02), r, R), mat, bone, .001)
        f.add(box(o(0, h[1]*.32, h[2]+.004), (.010, h[1]*.22, .003), .002, R), 'plastica', bone, .001)

def mags(f, mat, y=1.150, z=.172, xs=(-.086, 0, .086), bone='=lombi+torace', turn=14):
    for x in xs:
        a = turn * np.sign(x); zz = z - abs(x) * .20
        f.add(box((x, y + .055, zz), (.028, .045, .010), .004, rot('y', a)), 'plastica', bone, .001)
        pouch(f, (x, y, zz), (.037, .062, .017), mat, a, bone, False)
        f.add(box((x, y + .02, zz + .002), (.0385, .008, .0185), .003, rot('y', a)), 'cinghia', bone, .001)

def carrier(f, base, mat, thick=1., low=1.10, plate=True, back=True, g=1.):
    """Portapiastre: guscio aderente, piastre avanti e dietro, spallacci, cummerbund."""
    s = base.grow(max(.020, .020 * thick))
    arm_ = lambda p: np.hypot((np.abs(p[:, 0]) - .235 * g) / .105, (p[:, 1] - 1.43) / .175) - 1
    def body(p):
        v = -smin(-s(p), -np.maximum(low - p[:, 1], p[:, 1] - 1.435 + .9 * np.maximum(.05 - np.abs(p[:, 0]), 0)), .01)
        return -smin(-v, arm_(p) * .08, .012)
    f.add(Shape(body, (s.lo[0], low - .01, s.lo[2]), (s.hi[0], 1.45, s.hi[2])), mat, 'torso', .003)
    zf = .142 + .016 * thick; zb = -.150 - .014 * thick
    if plate:
        f.add(box((0, 1.305, zf - .008), (.128, .118, .014 * thick), .012, rot('x', -5), .10 * -1, 2.6), mat, '=torace', .008)
    if back: f.add(box((0, 1.290, zb + .012), (.130, .140, .014 * thick), .012, rot('x', 4), -.08, -2.2), mat, '=torace', .008)
    st = [(.088, 1.385, zf + .001), (.094, 1.452, .098 + .014 * max(thick - 1, 0)), (.100, 1.502, .040), (.102, 1.520, -.025), (.096, 1.480, -.100), (.088, 1.385, zb + .02)]
    f.add(tube(st, .029, ((0, .8, .6), .52)), mat, 'torso', .006, both=True)
    f.add(ybox(base, .026 * thick, low + .02, low + .115), 'cinghia', 'torso', .002)

def belt(f, base, mat='cinghia', buckle=True, y=.985, grow=.016):
    f.add(ybox(base, grow, y - .021, y + .021, k=.004), mat, '=bacino', .001)
    if buckle: f.add(box((0, y, .143), (.026, .018, .007 + grow - .016), .004), 'plastica', '=bacino', .001)

def holster(f, mat, g=1.):
    """Fondina alla coscia destra con pistola."""
    R = rot('x', 6); x = .222 * g
    f.add(box((x - .012, .80, .005), (.010, .085, .050), .008, R), mat, '=cosciaR', .004)
    f.add(box((x + .010, .790, .010), (.017, .075, .028), .009, R, .15), 'plastica', '=cosciaR', .002)
    f.add(box((x + .012, .882, -.012), (.013, .040, .020), .007, rot('x', 20)), 'gomma', '=cosciaR', .002)
    f.add(box((x - .004, .935, .01), (.006, .06, .016), .003, rot('z', 10)), 'cinghia', '=bacino+cosciaR', .001)
    for y in (.845, .755):
        r = .101 * g if y > .8 else .092 * g
        f.add(Shape(lambda p, y=y, r=r: np.maximum(np.abs(np.hypot(p[:, 0] - .100, (p[:, 2]) / 1.11) - r - .010) - .004, np.abs(p[:, 1] - y - .15*(p[:,0]-.1)) - .013), (-.02, y - .04, -.14), (.23, y + .04, .14)), 'cinghia', '=cosciaR', .001)

def knees(f, mat='plastica'):
    for sd, m in (('R', lambda s: s), ('L', lambda s: s.mirror())):
        b = f'=coscia{sd}+stinco{sd}'
        f.add(m(ell((.116, .515, .040), (.060, .082, .064)).keep(lambda p: .058 - p[:, 2], .01)), mat, b, .003)
        f.add(m(ell((.116, .520, .058), (.040, .050, .056)).keep(lambda p: .07 - p[:, 2], .01)), mat, b, .004)
        for y in (.555, .468): f.add(m(ell((.115, y, .006), (.0785, .014, .0875))), 'cinghia', b, .002)

def radio(f, mat, x=-.128, z=-.115, top=1.60):
    pouch(f, (x, 1.33, z), (.028, .06, .02), mat, 200, '=torace', False)
    f.add(box((x, 1.40, z), (.020, .028, .014), .004), 'plastica', '=torace', .001)
    f.add(cap((x - .010, 1.42, z - .004), (x - .014, top, z - .012), .0052, .0045), 'gomma', '=torace', .002)

def pack(f, mat, h=(.118, .165, .055), y=1.285, z=-.225):
    f.add(box((0, y, z), h, .035, taper=-.08).disp(lambda p: .004 * noise(p, 6), .01), mat, '=torace', .01)
    f.add(box((0, y - h[1] * .35, z - h[2] - .008), (h[0] * .78, h[1] * .48, .020), .014).disp(lambda p: .003 * noise(p, 8), .008), mat, '=torace', .004)
    for x in (-.075, .075):
        f.add(box((x, y, z - h[2] * .6), (.011, h[1] * 1.01, h[2] * .52), .004), 'cinghia', '=torace', .001)
    f.add(tube([(.088, 1.44, -.17), (.104, 1.515, -.06), (.108, 1.500, .04), (.108, 1.40, .135), (.125, 1.27, .13), (.165, 1.18, .02), (.13, 1.16, -.16)], .023, ((0, .5, .86), .55)), 'cinghia', 'torso', .003, both=True)

# ---- copricapi
def helmet(f, mat='elmetto', cut=.045, brim=0., r=1., rails=True, mount=True):
    c = (0, 1.688, -.006); d = ell(c, (.111 * r, .117 * r, .132 * r))
    line = lambda p: 1.690 - cut * smooth(.075, .02, np.abs(p[:, 2] + .012)) * 0 + cut * (smooth(.09, .05, p[:, 2]) * smooth(-.11, -.06, p[:, 2])) - .055 * smooth(-.05, -.10, p[:, 2]) + .010 * smooth(.05, .12, p[:, 2])
    f.add(d.keep(lambda p: line(p) - p[:, 1], .012), mat, '=testa', .0)
    f.add(d.grow(.0035).keep(lambda p: np.abs(p[:, 1] - line(p) - .004) - .006, .003), 'gomma', '=testa', .002)
    if brim: f.add(ell((0, 1.712, .10), (.085, .010, .045 + brim), rot('x', 12)), mat, '=testa', .012)
    if rails:
        f.add(box((.108 * r, 1.727, -.012), (.007, .011, .052), .003), 'plastica', '=testa', .002, both=True)
        f.add(box((.113 * r, 1.727, -.012), (.005, .004, .046), .002), 'gomma', '=testa', .001, both=True)
    if mount:
        f.add(box((0, 1.752, .110 * r), (.021, .024, .010), .004, rot('x', -28)), 'plastica', '=testa', .002)
    f.add(tube([(.080, 1.70, .03), (.074, 1.62, .03), (.045, 1.555, .055), (0, 1.533, .072), (-.045, 1.555, .055), (-.074, 1.62, .03), (-.080, 1.70, .03)], .0075, ((0, .5, .86), .5)), 'cinghia', '=testa', .001)

def headset(f, band=False, mic=True):
    f.add(box((.088, 1.645, -.006), (.018, .036, .027), .014), 'plastica', '=testa', .003, both=True)
    f.add(box((.105, 1.645, -.006), (.005, .024, .017), .006), 'gomma', '=testa', .002, both=True)
    if mic: f.add(tube([(-.100, 1.625, .012), (-.088, 1.590, .065), (-.045, 1.578, .108), (-.02, 1.580, .114)], .0042), 'gomma', '=testa', .001)
    if band: f.add(tube([(.094, 1.67, -.006), (.090, 1.74, -.006), (.05, 1.79, -.006), (0, 1.800, -.006), (-.05, 1.79, -.006), (-.090, 1.74, -.006), (-.094, 1.67, -.006)], .009, ((0, 0, 1), 1.9)), 'gomma', '=testa', .001)

def shades(f):
    for m in (lambda s: s, lambda s: s.mirror()):
        f.add(m(box((.034, 1.651, .1015), (.0285, .0195, .0035), .012, rot('y', 14) @ rot('x', 4))), 'lente', '=testa', .001)
        f.add(m(tube([(.064, 1.660, .090), (.074, 1.660, .05), (.080, 1.655, -.005)], .0036)), 'plastica', '=testa', .001)
    f.add(tube([(-.062, 1.669, .0935), (-.03, 1.671, .1050), (0, 1.667, .1085), (.03, 1.671, .1050), (.062, 1.669, .0935)], .0036), 'plastica', '=testa', .002)

def goggles(f, y=1.655, z=.0, strap=True, r=0.):
    """Maschera avvolgente: telaio, lente e fascia."""
    def ring(p, dx, dy, dz):
        q = p - A(0, y, 0); zc = .098 + z - 6.2 * q[:, 0] ** 2 * (1 + 0 * dz)
        nose = .014 * np.exp(-(q[:, 0] / .016) ** 2) * (q[:, 1] < 0)
        a = ((np.abs(q[:, 0]) / dx) ** 3.2 + (np.abs(q[:, 1] - nose * .5) / (dy - nose * .5)) ** 3.2) ** (1 / 3.2)
        return np.maximum((a - 1) * dy, np.abs(q[:, 2] - zc - .004) - dz)
    L, H = (-.095, y - .05, .02), (.095, y + .05, .14 + z)
    f.add(Shape(lambda p: ring(p, .084, .040, .015) - .003, L, H), 'gomma', '=testa', .002)
    f.add(Shape(lambda p: ring(p, .074, .030, .019) - .002, L, H), 'lente', '=testa', .0)
    if strap:
        s = ell((0, 1.688, -.006), (.0885 + r, .125, .108 + r))
        f.add(s.keep(lambda p: np.maximum(np.abs(p[:, 1] - y - .02 - .08 * (.09 - p[:, 2]) * .3) - .015, p[:, 2] - .075), .004), 'cinghia', '=testa', .001)

def nods(f):
    """Visore notturno binoculare alzato."""
    f.add(box((0, 1.790, .122), (.012, .030, .012), .004, rot('x', -20)), 'plastica', '=testa', .002)
    f.add(box((0, 1.822, .128), (.050, .014, .016), .006, rot('x', -25)), 'plastica', '=testa', .003)
    for s in (1, -1):
        a, b = A(.034*s, 1.818, .120), A(.036*s, 1.868, .160)
        f.add(cap(a, b, .0185, .0170), 'plastica', '=testa', .003); f.add(cap(b, b + (b - a) * .10, .0195), 'gomma', '=testa', .001)
        f.add(cap(b + (b - a) * .30, b + (b - a) * .32, .0125), 'lente', '=testa', .0)

def balaclava(f, mat='maglia', half=False):
    """Passamontagna: tessuto sul volto con apertura per gli occhi (dipinta in rilievo)."""
    g = Field(); face(g); f.add(Shape(lambda p: g.eval(p), (-.09, 1.52, -.11), (.09, 1.78, .125)), 'pelle', '=testa', 0)
    f.add(ell((.0315, 1.6525, .0775), (.0137, .0127, .0127)), 'occhio', '=testa', 0, both=True)
    slot = lambda p: ((np.abs(p[:, 0]) / .060) ** 3 + (np.abs(p[:, 1] - 1.657) / (.019 - .009 * np.exp(-(p[:, 0] / .014) ** 2) * (p[:, 1] < 1.657))) ** 3) ** (1/3) - 1
    if half: slot = lambda p: 60 * (1.632 - p[:, 1] + .016 * np.exp(-(p[:, 0] / .014) ** 2))
    fill = ell((0, 1.606, .082), (.030, .040, .032)); tip = cap((0, 1.640, .100), (0, 1.612, .104), .011, .012)
    cover = Shape(lambda p: -smin(-(smin(smin(g.eval(p), fill(p), .02), tip(p), .02) - .0050 - .0012 * noise(p, 14)), np.where((p[:, 2] > 0) | half, slot(p) * .02, .5), .004), (-.1, 1.52, -.12), (.1, 1.79, .135))
    f.add(cover, mat, '=testa', .0)
    f.add(loft((0, 1.46, -.022), (0, 1.60, -.004), [(0, .073, .070), (.05, .066, .066), (.14, .064, .068)]).disp(cloth(.6, [(A(0, 1.53, 0), A(0, 1, 0), .003, .04)]), .008), mat, 'neck', .025)

# ---- schede
def gloves(mat='guanto', knuckles='gomma'):
    out = []
    for r in (True, False): f = Field(); hand(f, mat, r, knuckles); out.append(f)
    return out

def band(g=1.):
    f = Field(); c = S + D1 * .135; r = .064 * g
    f.add(loft(S, E_, [(.105, r*1.05, r*1.14), (.135, r*1.03, r*1.13), (.165, r*1.0, r*1.09)], (0, 0, 1), .004).disp(lambda p: .0015 * noise(p, 10), .004).mirror(), 'fascia', '=braccioL', 0)
    return f

def collar(f, mat, r=.078, h=.045, y=1.505, folds=1.):
    f.add(loft((0, y - .03, -.018), (0, y + h, -.010), [(0, r * 1.18, r * 1.10), (.035, r, r * .98), (.03 + h, r * .96, r * .97)], k=.010).disp(cloth(.5 * folds)), mat, 'neck', .02)

def shorthair(f, cut=1.):
    d = ell((0, 1.690, -.010), (.0795, .0905, .1000))
    f.add(d.keep(lambda p: np.maximum(1.695 - .05 * smooth(.03, -.02, p[:, 2]) - .03 * smooth(-.03, -.09, p[:, 2]) - p[:, 1], p[:, 2] - .080 + .0 * p[:, 1] - .25 * (p[:, 1] - 1.70)), .006).disp(lambda p: .0012 * noise(p, (40, 12, 40)), .004), 'capelli', '=testa', .002)

def beard(f, full=1.):
    b0, b1 = ell((0, 1.588, .040), (.062, .052, .066)), ell((0, 1.560, .062), (.034, .024, .032)); b = Shape(lambda p: smin(b0(p), b1(p), .02), b0.lo - .01, b0.hi + .01)
    m = lambda p: np.maximum.reduce([p[:, 1] - 1.606 - .55 * np.maximum(np.abs(p[:, 0]) - .028, 0) , .000 - p[:, 2] + .004, -(((p[:, 0] / .021) ** 2 + ((p[:, 1] - 1.5905) / .0070) ** 2) ** .5 - 1) * .008])
    f.add(b.grow(.004 * full).keep(m, .006).disp(lambda p: .0020 * noise(p, (34, 14, 34)), .004), 'barba', '=testa', .003)
    f.add(tube([(.030, 1.598, .088), (.012, 1.6045, .1035), (0, 1.6060, .1060), (-.012, 1.6045, .1035), (-.030, 1.598, .088)], .0062), 'barba', '=testa', .004)

def faro():
    f = Field(); t = torso(f, 'giacca'); arm(f, 'giacca'); leg(f, 'pantaloni'); carrier(f, t, 'gilet'); mags(f, 'gilet'); belt(f, t); radio(f, 'gilet')
    pouch(f, (.185, 1.00, .02), (.045, .055, .025), 'gilet', 84, '=bacino'); pouch(f, (-.185, .995, -.02), (.05, .06, .028), 'gilet', -92, '=bacino'); pouch(f, (.0, 1.00, -.155), (.07, .055, .028), 'gilet', 180, '=bacino'); knees(f); collar(f, 'giacca')
    h = Field(); neck(h); face(h); helmet(h); headset(h)
    return f, h, *gloves(), band()

def masso():
    g = 1.12; f = Field(); t = torso(f, 'giacca', g, .01); arm(f, 'giacca', g); leg(f, 'pantaloni', 1.08); carrier(f, t, 'gilet', 1.9, g=1.08); mags(f, 'gilet', z=.205); belt(f, t); knees(f)
    f.add(loft((0, 1.47, -.018), (0, 1.60, -.006), [(0, .135, .130), (.05, .118, .118), (.085, .114, .116)], k=.012).cut(loft((0, 1.50, -.018), (0, 1.65, -.006), [(0, .100, .100), (.12, .102, .104)])), 'gilet', '=torace+collo', .01)
    for sd, m in (('R', lambda s: s), ('L', lambda s: s.mirror())):
        c = S + A(.030, -.045, 0); d = ell(c, (.086, .122, .108), rot('z', 14)).keep(lambda p: S[0] - .022 - p[:, 0], .012)
        f.add(m(d), 'gilet', f'=clavicola{sd}+braccio{sd}', .006)
        f.add(m(ell(c + A(.012, -.075, 0), (.080, .062, .098), rot('z', 14)).keep(lambda p: S[0] - .01 - p[:, 0], .012)), 'gilet', f'=braccio{sd}', .004)
    pouch(f, (-.195, .99, .0), (.055, .07, .035), 'gilet', -90, '=bacino'); pouch(f, (.195, .99, .0), (.055, .07, .035), 'gilet', 90, '=bacino'); pouch(f, (.0, 1.00, -.165), (.08, .06, .035), 'gilet', 180, '=bacino')
    h = Field(); balaclava(h); helmet(h, cut=-.045, r=1.06, rails=False, mount=False, brim=.004)
    return f, h, *gloves(), band(g)

def duna():
    f = Field(); t = torso(f, 'giacca', .95); arm(f, 'giacca', .94, 1.2); leg(f, 'pantaloni', .95, 1.2)
    f.add(ybox(t, .013, 1.115, 1.215), 'gilet', 'torso', .003); mags(f, 'gilet', 1.165, .152, (-.105, -.036, .036, .105) , turn=20)
    f.add(tube([(.085, 1.21, .135), (.098, 1.40, .118), (.104, 1.500, .03), (.08, 1.46, -.10), (-.03, 1.30, -.142), (-.09, 1.19, -.120)], .019, ((0, .4, .9), .4)), 'cinghia', 'torso', .003, both=True); belt(f, t)
    f.add(cap((-.200, .955, -.05), (-.198, 1.035, -.05), .045), 'gilet', '=bacino', .003); f.add(cap((-.198, 1.07, -.05), (-.198, 1.088, -.05), .017), 'plastica', '=bacino', .002)
    pouch(f, (.182, .99, -.01), (.045, .06, .026), 'gilet', 90, '=bacino'); knees(f, 'gilet')
    # sciarpa: anelli gonfi e lembo sul petto
    w = lambda p: .007 * noise(p, (5, 16, 5)) + .004 * ridge((p[:, 1] + .3 * p[:, 0] + .03 * noise(p, 5)) * 160)
    f.add(loft((0, 1.46, -.01), (0, 1.60, .0), [(0, .128, .112), (.045, .125, .118), (.09, .100, .100), (.115, .088, .092)], k=.02).disp(w, .02), 'sciarpa', '=torace+collo', .012)
    f.add(ell((.02, 1.405, .115), (.082, .085, .024), rot('z', 12)).disp(w, .02), 'sciarpa', '=torace', .02)
    h = Field(); neck(h); face(h); shades(h); shorthair(h); beard(h, .3)
    brim = Shape(lambda p: np.maximum(np.abs(p[:, 1] - 1.712 + .012 * smooth(.06, .16, np.hypot(p[:, 0], p[:, 2])) - .75 * p[:, 0] ** 2 + .004 * noise(p, 5)) - .004, np.hypot(p[:, 0] / .148, (p[:, 2] + .004) / .168) * .15 - .15), (-.17, 1.67, -.19), (.17, 1.79, .18))
    h.add(brim, 'giacca', '=testa', .004); h.add(loft((0, 1.70, -.006), (0, 1.80, -.010), [(0, .090, .108), (.04, .088, .105), (.070, .082, .098), (.082, .074, .088)], k=.026).disp(lambda p: .002 * noise(p, 8)), 'giacca', '=testa', .008)
    h.add(loft((0, 1.713, -.006), (0, 1.737, -.007), [(0, .0925, .1105), (.024, .0915, .1095)], k=.003), 'cinghia', '=testa', .001)
    return f, h, *gloves(knuckles=None), band(.95)

def edera():
    g = .90; f = Field(); t = torso(f, 'giacca', g, -.004, .97); arm(f, 'giacca', .88); leg(f, 'pantaloni', .95, .9)
    f.add(ell((.068, 1.345, .082), (.066, .070, .058)), 'giacca', 'torso', .06, both=True)
    f.add(loft((0, .84, 0), (0, 1.06, 0), [(0, .213, .150), (.10, .206, .146), (.17, .178, .132), (.22, .158, .122)], k=.01).disp(cloth(1.2), .02), 'giacca', 'torso', .02)
    f.add(ybox(t, .018, 1.12, 1.235), 'gilet', 'torso', .004); mags(f, 'gilet', 1.17, .148, (-.075, 0, .075)); belt(f, t, y=1.045, buckle=False, grow=.030); pack(f, 'gilet', (.098, .135, .042), 1.31, -.195)
    pouch(f, (.170, 1.05, .0), (.04, .05, .022), 'gilet', 90, '=bacino'); holster(f, 'gilet', .95)
    f.add(loft((0, 1.44, -.02), (0, 1.56, -.01), [(0, .125, .108), (.05, .112, .108), (.10, .100, .104)], k=.02).disp(cloth(1.3)), 'giacca', '=torace+collo', .02)
    h = Field(); balaclava(h, half=True); shorthair(h)
    h.add(ell((.012, 1.722, .052), (.066, .034, .056), rot('z', -12)).disp(lambda p: .003 * noise(p, (45, 14, 45))), 'capelli', '=testa', .004)
    d = ell((0, 1.688, -.018), (.116, .122, .136)); low = ell((0, 1.615, .000), (.106, .100, .122)); tip = ell((0, 1.735, -.100), (.060, .060, .062))
    op = lambda p: ((p[:, 0] / (.088 - .25 * np.maximum(1.62 - p[:, 1], 0))) ** 2 + ((p[:, 1] - 1.660) / .106) ** 2) ** .5 - 1
    pleat = lambda p: .003 * noise(p, 7) + .0045 * ridge((p[:, 2] * .9 + .35 * np.abs(p[:, 1] - 1.70) + .02 * noise(p, 5)) * 52) * smooth(.05, -.05, p[:, 2])
    hood = Shape(lambda p: -smin(-(smin(smin(d(p), low(p), .05), tip(p), .06) - pleat(p)), np.where(p[:, 2] > .015, op(p) * .07, .3), .014), (-.14, 1.49, -.18), (.14, 1.83, .15))
    rim = Shape(lambda p: np.hypot(op(p) * .075, np.minimum(smin(d(p), low(p), .05) + .004, .3)) - .0085, (-.11, 1.52, .0), (.11, 1.78, .16)).keep(lambda p: .02 - p[:, 2])
    h.add(hood, 'giacca', '=testa', .004); h.add(rim, 'giacca', '=testa', .006)
    h.add(loft((0, 1.50, -.03), (0, 1.62, -.03), [(0, .122, .116), (.06, .114, .112), (.12, .100, .100)], k=.02).disp(cloth(1.3)).cut(loft((0, 1.45, .02), (0, 1.70, .02), [(0, .07, .12), (.25, .07, .12)]), .01), 'giacca', 'neck', .02)
    return f, h, *gloves(knuckles=None), band(.88)

def ombra():
    f = Field(); t = torso(f, 'giacca', .98); arm(f, 'giacca', .96, .8); leg(f, 'pantaloni', .97, .8); carrier(f, t, 'gilet', .7, 1.13); mags(f, 'gilet', 1.17, .160); belt(f, t); holster(f, 'gilet', .98); knees(f); radio(f, 'gilet', .128)
    pouch(f, (-.180, .99, .0), (.05, .06, .025), 'gilet', -90, '=bacino'); pouch(f, (.0, .995, -.150), (.075, .05, .025), 'gilet', 180, '=bacino')
    h = Field(); balaclava(h); helmet(h); nods(h); headset(h)
    return f, h, *gloves(), band(.96)

def brina():
    g = 1.06; f = Field(); t = torso(f, 'giacca', g, .012, 1.03, 1.2); arm(f, 'giacca', 1.14, 1.2); leg(f, 'pantaloni', 1.05, 1.1); carrier(f, t, 'gilet', .9, 1.14, g=1.1); mags(f, 'gilet', 1.18, .180); belt(f, t, y=1.03, grow=.034); pack(f, 'zaino', (.125, .175, .058), 1.30, -.235)
    f.add(loft((0, .80, 0), (0, 1.06, 0), [(0, .236, .174), (.12, .228, .168), (.20, .194, .146), (.26, .176, .136)], k=.012).disp(cloth(1.3), .02), 'giacca', 'torso', .02)
    f.add(tube([(.10, 1.50, .045), (.125, 1.515, -.04), (.07, 1.53, -.115), (0, 1.53, -.135), (-.07, 1.53, -.115), (-.125, 1.515, -.04), (-.10, 1.50, .045)], .036).disp(cloth(1.4)), 'giacca', '=torace', .03)
    collar(f, 'giacca', .088, .06); knees(f, 'gilet')
    h = Field(); balaclava(h); helmet(h, cut=-.01, rails=False); goggles(h, r=.030, z=.014)
    return f, h, *gloves(), band(1.13)

def corsaro():
    f = Field(); t = torso(f, 'giacca', 1.03, 0, 1.03, .7); arm(f, 'giacca', 1.0, .7, rolled=True); leg(f, 'pantaloni'); carrier(f, t, 'gilet', .8, 1.13); mags(f, 'gilet', 1.17, .170, (-.05, .05)); belt(f, t); holster(f, 'gilet')
    pouch(f, (.095, 1.31, .155), (.03, .045, .014), 'gilet', 12); pouch(f, (-.18, .99, 0), (.05, .06, .028), 'gilet', -90, '=bacino'); radio(f, 'gilet'); collar(f, 'giacca', .074, .02)
    h = Field(); neck(h, r=.061); face(h); shorthair(h); beard(h); headset(h)
    crown, fall, base = ell((.016, 1.752, -.016), (.106, .040, .118), rot('z', -10)), ell((.082, 1.722, -.016), (.036, .040, .078), rot('z', -18)), ell((0, 1.716, -.006), (.0885, .034, .1065))
    h.add(Shape(lambda p: smin(smin(crown(p), fall(p), .035), base(p).clip(-.03), .03) - .003 * noise(p, 7), (-.12, 1.66, -.17), (.16, 1.82, .14)).keep(lambda p: 1.704 - .45 * np.maximum(p[:, 0] - .07, 0) - p[:, 1], .006), 'basco', '=testa', .002)
    h.add(ell((0, 1.7085, -.006), (.0885, .008, .1075)), 'cuoio', '=testa', .001)
    return f, h, *gloves(), band(1.)

def ruggine():
    f = Field(); t = torso(f, 'giacca', .97, .012, 1., 1.1); arm(f, 'giacca', .98, 1.2); leg(f, 'pantaloni', .97, 1., 'cuoio', .20, False, False)
    f.add(loft((0, .84, 0), (0, 1.04, 0), [(0, .220, .158), (.10, .214, .152), (.16, .180, .134), (.2, .160, .124)], k=.01).disp(cloth(1.1), .02), 'giacca', 'torso', .02)
    v = t.grow(.017); arm_ = lambda p: np.hypot((np.abs(p[:, 0]) - .235) / .100, (p[:, 1] - 1.42) / .165) - 1
    vest = Shape(lambda p: -smin(smin(-v(p), -np.maximum(1.02 - p[:, 1], p[:, 1] - 1.505), .008), np.minimum(arm_(p) * .08, np.where(p[:, 2] > 0, np.abs(p[:, 0]) - .012 - .30 * np.maximum(p[:, 1] - 1.28, 0), .3)), .008) - .002 * noise(p, 6), (v.lo[0], 1.0, v.lo[2]), (v.hi[0], 1.52, v.hi[2]))
    f.add(vest, 'gilet', 'torso', .003)
    for x in (-.092, .092): pouch(f, (x, 1.11, .128), (.045, .050, .016), 'gilet', 20 * np.sign(x), '=lombi', True); pouch(f, (x, 1.32, .140), (.036, .040, .012), 'gilet', 14 * np.sign(x), '=torace')
    f.add(tube([(.115, 1.05, .125), (.02, 1.22, .165), (-.09, 1.42, .125), (-.112, 1.515, .01), (-.07, 1.42, -.135), (.06, 1.18, -.150), (.14, 1.05, -.09)], .021, ((0, .3, .95), .34)), 'cuoio', 'torso', .002)
    pack(f, 'zaino', (.115, .150, .055), 1.29, -.215); pouch(f, (.17, 1.0, .05), (.05, .06, .03), 'cuoio', 65, '=bacino'); collar(f, 'giacca', .078, .012)
    h = Field(); neck(h, r=.054); face(h); shorthair(h); beard(h, 1.6)
    h.add(ell((0, 1.704, -.008), (.0865, .087, .106)).keep(lambda p: 1.702 - .02 * smooth(.02, -.08, p[:, 2]) - p[:, 1], .006), 'cappello', '=testa', .001)
    h.add(Shape(lambda p: np.maximum(np.abs(p[:, 1] - 1.712 + 9 * p[:, 0] ** 2 * .8 + .22 * (p[:, 2] - .09)) - .0045, np.hypot(p[:, 0] / .080, (p[:, 2] - .085) / .088) * .08 - .08), (-.09, 1.62, .03), (.09, 1.74, .18)).keep(lambda p: .06 - p[:, 2]), 'cappello', '=testa', .004)
    h.add(ell((0, 1.792, -.008), (.008, .005, .008)), 'cappello', '=testa', .002)
    return f, h, *gloves(knuckles=None), band(.98)

OPERATORI = [faro, masso, duna, edera, ombra, brina, corsaro, ruggine]
