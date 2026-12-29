"""Scheletro comune e corpo vestito: torso, braccia, gambe, stivali, mani, testa."""
from sdf import *

unit = lambda v: np.asarray(v, np.float32) / np.linalg.norm(v)
S = A(.19, 1.435, -.015); D1 = unit((.62, -.784, 0)); E_ = S + D1 * .285
D2 = unit((.52, -.76, .39)); W = E_ + D2 * .255; K = W + D2 * .088
HU = unit(A(0, 0, 1) - D2 * D2[2]); HN = np.cross(D2, HU); HN = HN if HN[0] < 0 else -HN   # lato pollice, verso il palmo
HIP, KNEE, ANK = A(.095, .93, 0), A(.115, .50, .012), A(.128, .095, -.02)
BONES = ['bacino', 'lombi', 'torace', 'collo', 'testa']
JOINT = [A(0, .98, 0), A(0, 1.09, -.005), A(0, 1.24, -.012), A(0, 1.485, -.015), A(0, 1.575, .0)]
PARENT = [-1, 0, 1, 2, 3]
mx = A(-1, 1, 1)
for side in 'RL':
    m = A(1, 1, 1) if side == 'R' else mx; b = len(BONES)
    for name, j, p in [('clavicola', A(.03, 1.45, .0), 2), ('braccio', S, b), ('avambraccio', E_, b + 1), ('polso', E_ + D2 * .13, b + 2), ('mano', W, b + 3), ('dita', K, b + 4),
                       ('coscia', HIP, 0), ('stinco', KNEE, b + 6), ('piede', ANK, b + 7)]:
        BONES.append(name + side); JOINT.append(j * m); PARENT.append(p)
B = {n: i for i, n in enumerate(BONES)}

# ---- pieghe del tessuto: rilievo in metri
def ridge(x): return 1 - np.abs(np.sin(x))
def cloth(amount=1., joints=(), stretch=(15, 5, 15)):
    """Pieghe: onde larghe, tese in diagonale, piu' grinze attorno a `joints` = (punto, direzione, ampiezza, larghezza)."""
    def h(p):
        w = p + noise(p, 3, 1)[:, None] * A(.012, .012, .012)
        big = noise(w, stretch, 0); o = (.0042 * np.maximum(big, -.8) + .0018 * noise(w @ rot('z', 35), (26, 8, 26), 2)) * amount
        for c, d, a, l in joints:
            s = (p - c) @ d; m = np.exp(-(s / l) ** 2)
            o += a * m * (ridge((s + .016 * noise(p, 9, 2)) * np.pi / .034) - .45) * (.65 + .35 * noise(p, 6, 0))
        return o
    return h

def torso_st(g=1., belly=0., chest=1.):
    return [(0, .150*g, .118*g), (.06, .172*g, .124*g, 0, -.004), (.16, .166*g, .118*g, 0, -.002), (.25, .150*g, .108*g + belly, 0, belly*.6), (.36, .160*g, .116*g + belly*.6, 0, 0),
            (.50, .182*g*chest, .130*g*chest, 0, .0), (.58, .186*g, .122*g, 0, -.006), (.645, .150*g, .098*g, 0, -.014), (.68, .100, .078, 0, -.016), (.71, .072, .068, 0, -.014)]

def torso(f, mat, g=1., belly=0., chest=1., folds=1., pants='pantaloni'):
    """Busto vestito da y 0,84 a 1,55; restituisce la forma base per costruirci sopra il giubbotto."""
    base = loft((0, .84, 0), (0, 1.55, 0), torso_st(g, belly, chest), n=2.25)
    h = cloth(folds, [(A(0, 1.12, 0), A(0, 1, 0), .004, .07)], (9, 9, 9))
    # bacino (calzoni) e camicia/giacca sopra
    f.add(Shape(base.fn, base.lo, A(base.hi[0], 1.03, base.hi[2])).keep(lambda p: p[:, 1] - 1.0).disp(cloth(.8), .012), pants, 'torso', .03)
    f.add(base.grow(.005).keep(lambda p: .965 - p[:, 1] + .006 * noise(p, 5)).disp(h, .012), mat, 'torso', .004)
    trap = tube([(.04, 1.525, -.03), (.10, 1.485, -.028), (.175, 1.462, -.02)], .042 * g)
    f.add(trap.disp(cloth(.5 * folds), .01), mat, 'torso', .05, both=True)
    return base

def arm(f, mat, g=1., folds=1., rolled=False, skin='pelle'):
    """Braccio destro + specchio. Con `rolled` le maniche si fermano al gomito."""
    j = [(E_, D1, .0055, .07), (W, D2, .0045, .055), (S + D1 * .05, D1, .003, .06)]
    h = cloth(.9 * folds, j)
    f.add(ell(S + A(.006, -.018, 0), (.064*g, .072*g, .068*g)).disp(h), mat, 'arm_R', .05, both=True)
    f.add(loft(S, E_, [(-.045, .036*g, .044*g), (-.01, .053*g, .060*g), (.05, .061*g, .067*g), (.13, .056*g, .062*g), (.21, .050*g, .055*g), (.30, .049*g, .052*g)], (0, 0, 1), .035).disp(h), mat, 'arm_R', .05, both=True)
    fore = [(-.015, .050*g, .051*g), (.05, .053*g, .052*g), (.12, .049*g, .047*g), (.20, .042*g, .040*g), (.262, .038, .036)]
    if rolled:
        f.add(loft(E_, W, [(-.015, .043, .044), (.05, .046, .043), (.11, .041, .037), (.19, .031, .027), (.27, .028, .023)], (0, 0, 1)), skin, 'arm_R', .012, both=True)
        f.add(loft(E_, W, [(-.02, .052*g, .053*g), (.02, .056*g, .055*g), (.055, .055*g, .054*g)], (0, 0, 1), .01).disp(cloth(1.2, [(E_ + D2 * .035, D2, .004, .05)])), mat, 'arm_R', .02, both=True)
    else:
        f.add(loft(E_, W, fore, (0, 0, 1)).disp(h), mat, 'arm_R', .035, both=True)
        c = W - D2 * .012
        f.add(cap(c - D2 * .016, c + D2 * .008, .040).disp(cloth(.4), .004), mat, 'arm_R', .008, both=True)

def leg(f, mat, g=1., folds=1., boot='cuoio', high=.27, blouse=True, cargo=True):
    a, b = A(.095, .95, 0), A(.128, .06, -.012); L = np.linalg.norm(b - a); d = (b - a) / L
    y = lambda v: (.95 - v) / .89 * L
    st = [(y(.97), .098*g, .112*g, -.004, -.006), (y(.88), .101*g, .114*g, -.004, -.004), (y(.78), .094*g, .103*g, -.002, .002), (y(.64), .081*g, .088*g, 0, .008), (y(.54), .074*g, .078*g, 0, .010),
          (y(.47), .070*g, .073*g, 0, .008), (y(.38), .070*g, .076*g, 0, -.010), (y(.30), .067*g, .072*g, 0, -.012)]
    st += [(y(high), .066, .070, 0, -.010), (y(high - .035), .050, .052, 0, -.008)] if blouse else [(y(.2), .062*g, .066*g, 0, -.006), (y(.10), .060*g, .068*g, 0, .0)]
    j = [(KNEE + A(0, .01, 0), A(0, 1, 0), .0065, .075), (A(.12, high + .05, 0), A(0, 1, 0), .0075 if blouse else .004, .06), (A(.1, .86, 0), unit((.25, 1, .3)), .004, .07)]
    f.add(loft(a, b, st).disp(cloth(1.15 * folds, j)), mat, 'leg_R', .035, both=True)
    if cargo:
        R = rot('y', 90) @ rot('z', 2)
        f.add(box((.192*g, .70, .0), (.062, .078, .010), .008, R).disp(cloth(.6), .006), mat, 'leg_R', .012, both=True)
        f.add(box((.199*g, .765, .0), (.066, .024, .010), .006, R), mat, 'leg_R', .004, both=True)
    # stivale: gambale, tomaia, punta, suola con tacco
    f.add(loft((.128, .32, -.022), (.128, .05, -.018), [(.32-high-.01, .050, .055), (.12, .047, .053), (.19, .044, .054, 0, .004), (.245, .044, .062, 0, .008)]), boot, 'leg_R', .015, both=True)
    f.add(loft((.130, .055, -.085), (.136, .048, .205), [(0, .034, .040), (.06, .041, .058), (.12, .043, .052), (.19, .049, .036, 0, 0), (.245, .047, .031), (.285, .036, .024)], (1, 0, 0), .03), boot, 'leg_R', .03, both=True)
    f.add(cap((.129, .13, .035), (.133, .085, .085), .030), boot, 'leg_R', .04, both=True)
    def sole(p):
        q = p - A(.133, 0, .06); w = .046 + .007 * smooth(-.06, .07, q[:, 2]) - .010 * smooth(-.09, -.05, -q[:, 2]) * 0
        r = np.hypot(np.abs(q[:, 0]) / w, 0) ; e = np.abs(q[:, 2] - .002) / .152
        o = ((r ** 2.6 + e ** 5) ** (1 / 2.6) - 1) * w
        t = np.maximum(np.maximum(q[:, 1] - .030, .0 - q[:, 1]), .008 * smooth(-.03, -.022, q[:, 2]) * (1 - smooth(.0, .02, q[:, 2])) - q[:, 1])
        return -smin(-o, -t, .008)
    f.add(Shape(sole, (.07, -.002, -.10), (.195, .034, .22)), 'gomma', 'leg_R', .003, both=True)

def hand_pt(d, u, n): return W + D2 * d + HU * u + HN * n
HR = np.stack([D2, HU, HN], 1)
def hand(f, mat, right, knuckles=None, cuff=True):
    """Mano guantata chiusa a pugno morbido attorno a un'impugnatura; la destra ha l'indice sul grilletto."""
    m = (lambda s: s) if right else (lambda s: s.mirror()); sd = 'R' if right else 'L'
    add = lambda s, b, k, n=mat: f.add(m(s), n, b + sd, k)
    add(loft(hand_pt(-.01, 0, 0), hand_pt(.09, 0, 0), [(-.02, .029, .023), (.012, .029, .022), (.04, .038, .020, -.001), (.075, .043, .018), (.108, .040, .013)], HU, .016, 2.4), '=mano', .012)
    add(ell(hand_pt(.036, .024, .014), (.032, .020, .018), HR), '=mano', .018)   # muscolo del pollice
    add(ell(hand_pt(.040, -.024, .010), (.036, .016, .015), HR), '=mano', .016)
    for i, (u, l, r) in enumerate([(.032, 1., .0098), (.0108, 1.08, .0102), (-.0105, 1.02, .0098), (-.031, .84, .0088)]):
        ang = [62, 148, 212] if (i or not right) else [28, 62, 92]
        ln = [.043 * l, .027 * l, .021 * l]; q = np.array([.090 - abs(i - 1) * .004, -.001]); pts = [q]
        for a, le in zip(ang, ln): q = q + le * np.array([np.cos(np.radians(a)), np.sin(np.radians(a))]); pts.append(q)
        for s in range(3):
            c = [hand_pt(pts[t][0], u * (1 - .05 * t), pts[t][1]) for t in (s, s + 1)]
            add(cap(c[0], c[1], r * (1.06 - .06 * s), r * (1.0 - .06 * s)), '=dita', .010 if s == 0 else .004)
        if knuckles: add(ell(hand_pt(pts[0][0] - .002, u, pts[0][1] - .010), (.012, .0095, .007), HR), '=mano', .003, knuckles)
    t = [hand_pt(.018, .030, .012), hand_pt(.048, .047, .026), hand_pt(.076, .044, .041), hand_pt(.095, .032, .050)]
    for s, r in enumerate([.0135, .0120, .0108]): add(cap(t[s], t[s+1], r, r * .92), '=mano', .010 if s == 0 else .004)
    if cuff:
        add(loft(W, K, [(-.055, .033, .029), (-.03, .032, .028), (-.005, .031, .025), (.008, .030, .024)], HU, .006), '=polso', .006)
        add(loft(W, K, [(-.020, .0335, .029), (.000, .0325, .0265)], HU, .004), '=polso', .002, 'velcro')

def face(f, skin='pelle', fem=False, k=1.):
    """Testa scoperta, occhi a y 1,652."""
    j = .9 if fem else 1.; g = Field()
    def add(s, kk, both=False): g.add(s, 'x', '=testa', kk, both)
    add(ell((0, 1.688, -.006), (.0755*k, .086, .096)), 0)
    add(ell((0, 1.655, .020), (.066*k, .075, .076)), .03)
    add(ell((0, 1.605, .036), (.054*k*j, .060, .056)), .03)
    add(cap((.060*k*j, 1.612, -.004), (.026*j, 1.556, .066), .016*j, .014), .035, True)
    add(ell((0, 1.553, .074), (.021*j, .015, .016)), .025)
    add(cap((.012, 1.6735, .0935), (.046*k, 1.672, .070), .0095 if fem else .0115, .010), .016, True)
    add(ell((.047*k, 1.628, .066), (.019, .016, .019)), .028, True)
    add(ell((0, 1.596, .083), (.026, .020, .015)), .018)
    sock = ell((.0315, 1.6525, .102), (.0185, .0105, .017)); sm = sock.mirror()
    f.add(Shape(lambda p: -smin(smin(-g.eval(p), sock(p), .010), sm(p), .010), (-.1, 1.52, -.12), (.1, 1.79, .13)), skin, '=testa', 0)
    add = lambda s, kk, both=False, n=skin: f.add(s, n, '=testa', kk, both)
    add(ell((.0315, 1.6525, .0775), (.0135, .0125, .0125)), 0, True, 'occhio')
    add(tube([(.0165, 1.6515, .0885), (.024, 1.6590, .0915), (.034, 1.6600, .0905), (.0465, 1.6535, .0805)], .0034), .003, True)
    add(tube([(.0165, 1.6505, .0885), (.026, 1.6455, .0910), (.036, 1.6455, .0890), (.0465, 1.6520, .0805)], .0030), .003, True)
    add(cap((0, 1.668, .092), (0, 1.630, .1125), .0072, .0085), .012)
    add(ell((0, 1.6255, .1140), (.0098, .0085, .0095)), .008)
    add(ell((.0115, 1.6225, .1030), (.0072, .0070, .0095)), .007, True)
    add(tube([(.0215, 1.5915, .0905), (.010, 1.5948, .0962), (.003, 1.5942, .0980), (-.003, 1.5942, .0980), (-.010, 1.5948, .0962), (-.0215, 1.5915, .0905)], .0036), .005, n='labbra')
    add(tube([(.0205, 1.5895, .0900), (.009, 1.5848, .0955), (-.009, 1.5848, .0955), (-.0205, 1.5895, .0900)], .0040), .005, n='labbra')
    ear(f, skin, k)

def ear(f, skin, k=1.):
    R = rot('y', 20) @ rot('x', -10)
    e = ell((.079*k, 1.643, -.008), (.009, .031, .019), R).cut(ell((.090*k, 1.646, -.004), (.010, .020, .010), R), .005)
    f.add(e, skin, '=testa', .006, both=True)

def neck(f, mat='pelle', r=.058, bone='neck'):
    f.add(loft((0, 1.47, -.022), (0, 1.60, -.004), [(0, r*1.12, r*1.08), (.05, r, r), (.14, r*.98, r*1.02)]), mat, bone, .02)

def dome(r=.0, low=0.):
    """Superficie della testa gonfiata di r: base per passamontagna e cappucci."""
    a = [ell((0, 1.688, -.006), (.0775, .088, .098)), ell((0, 1.640, .022), (.068, .090, .080)), ell((0, 1.60, .036), (.056, .062, .064))]
    def fn(p): return smin(smin(a[0](p), a[1](p), .03), a[2](p), .03) - r
    return Shape(fn, (-.08 - r, 1.53 - r, -.105 - r), (.08 + r, 1.777 + r, .105 + r))
