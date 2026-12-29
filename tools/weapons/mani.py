"""Mani guantate e avambracci: capsule fuse, lisciate e ridotte. Ogni posa e' una parte del modello `mani`,
modellata lontano dalle altre (SPOSTA) perche' l'occlusione cotta non si sporchi."""
import bpy
from forme import *
import forme
from mathutils import Vector as V

SPOSTA = {"presa": 0, "pugno": 60, "sotto": 120, "granata": 180, "braccio": 240, "stretta": 300}


def capsule(tratti, ox, mat, pelle=(), voxel=.26, liscia=7, facce=2300):
    """tratti: (p, q, raggio p, raggio q[, schiaccia]); fuse in un'unica superficie."""
    bm = bmesh.new()
    for p, q, r0, r1, *k in tratti:
        p, q = V(p), V(q)
        d = q - p
        n = max(2, int(d.length / .5))
        for i in range(n + 1):
            t = i / n
            c = p.lerp(q, t)
            m = Matrix.Translation(B(c.x + ox, c.y, c.z)) @ Matrix.Diagonal((*(k[0] if k else (1, 1, 1)), 1))
            bmesh.ops.create_icosphere(bm, subdivisions=2, radius=r0 + (r1 - r0) * t, matrix=m)
    me = bpy.data.meshes.new("m")
    bm.to_mesh(me)
    bm.free()
    o = bpy.data.objects.new("mano", me)
    bpy.context.collection.objects.link(o)
    bpy.context.view_layer.objects.active = o
    m = o.modifiers.new("r", 'REMESH')
    m.mode, m.voxel_size = 'VOXEL', voxel
    m = o.modifiers.new("s", 'SMOOTH')
    m.factor, m.iterations = .5, liscia
    m = o.modifiers.new("d", 'DECIMATE')
    bpy.context.view_layer.update()
    tot = sum(len(p.vertices) - 2 for p in o.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.polygons)
    m.ratio = min(1, facce / max(tot, 1))
    for m in list(o.modifiers):
        bpy.ops.object.modifier_apply(modifier=m.name)
    me = o.data
    for n in (mat, "pelle"):
        me.materials.append(bpy.data.materials.get(n) or bpy.data.materials.new(n))
    for f in me.polygons:  # polpastrelli, pollice e palmo in pelle
        def dist(s):
            a, b = B(s[0][0] + ox, *s[0][1:]), B(s[1][0] + ox, *s[1][1:])
            t = max(0, min(1, (f.center - a).dot(b - a) / max((b - a).length_squared, 1e-6)))
            return (f.center - a.lerp(b, t)).length - (s[2] + (s[3] - s[2]) * t)
        f.material_index = 1 if min(range(len(tratti)), key=lambda i: dist(tratti[i])) in pelle else 0
    me.use_auto_smooth, me.auto_smooth_angle = True, math.radians(80)
    for p in me.polygons:
        p.use_smooth = True
    PARTI.setdefault(forme._parte, []).append(o)
    return o


def pugno(ox, hx=1.6, hz=2.35, incl=.27, indice=True, lato=1, pollice_su=False):
    """Mano chiusa attorno a un'impugnatura verticale di mezzo spessore hx e mezza profondita' hz."""
    def P(x, y, z):
        return (x * lato, y, z + incl * y)
    t, pelle = [], []
    polso = P(hx + 1.0, -1.6, -hz - 5.6)
    for i, (y, r, l) in enumerate(((2.75, .92, 1.0), (.75, .95, 1.06), (-1.2, .90, 1.0), (-3.0, .80, .86))):
        f = r + .02
        mcp = P(hx + 1.75 - .18 * abs(i - 1), y, -.55 - .25 * abs(i - 1))
        t.append((P(hx + 1.0, y * .55 - .7, -hz - 4.2), mcp, 1.35, r * 1.2))  # metacarpo
        if i == 0 and indice:
            pp, dd, tip = P(hx + 1.0, y + .35, hz + 1.5), P(hx - .3, y + .35, hz + 3.6), P(-.9, y + .3, hz + 3.5)
            t += [(mcp, pp, r * 1.12, r), (pp, dd, r, r * .92), (dd, tip, r * .92, r * .82)]
            pelle.append(len(t) - 1)
            continue
        a = P(hx + f + .1, y - .1, hz * .55 + .9)
        b = P(hx * .55, y - .15, hz + f + .25)
        c = P(-hx * .75, y - .2, hz + f - .1)
        d = P(-hx - f + .1, y - .25, hz * .35 + (l - 1) * 2)
        t += [(mcp, a, r * 1.12, r * 1.03), (a, b, r * 1.05, r), (b, c, r, r * .95), (c, d, r * .95, r * .84)]
        pelle.append(len(t) - 1)
    # palmo, base del pollice, tallone
    t += [(P(hx + .7, .6, -hz * .3), P(hx + .6, -1.6, -hz - 2.4), 1.35, 1.7), (P(hx * .4, -.4, -hz - 1.3), P(hx * .8, -2.4, -hz - 2.2), 1.2, 1.5),
          (P(hx + .9, -1.2, -hz - 3.4), polso, 1.9, 2.05, (1, 1, 1.05)), (P(hx + .8, 1.4, -hz * .7), P(.4, 1.5, -hz - 1.4), 1.2, 1.15)]
    q = [P(hx * .6, .2, -hz - 3.0), P(-hx * .55, 2.0, -hz - 1.6), P(-hx - .95, 2.9 if not pollice_su else 4.2, -hz * .2), P(-hx - .95, 2.9 if not pollice_su else 5.6, hz * .75 + .5)]
    if hx > 2.4:  # granata: il pollice sta sulla leva
        q = [q[0], P(-hx * .6, 2.6, -hz - .9), P(-hx - .7, 3.6, -hz * .1), P(-hx * .7, 4.0, hz * .75)]
        t.append((P(hx + .4, .9, -hz - .8), P(0, .9, -hz - 2.0), 1.0, 1.1))
    pelle += [len(t) + 1, len(t) + 2]
    t += [(q[0], q[1], 1.55, 1.2), (q[1], q[2], 1.15, 1.02), (q[2], q[3], 1.02, .86)]
    capsule(t, ox, "tessuto", pelle)
    for k, (y, r) in enumerate(((2.75, .92), (.75, .95), (-1.2, .90), (-3.0, .80))):
        p = P(hx + 2.55 - .2 * abs(k - 1), y, -.75 - .25 * abs(k - 1))
        loft([(-1.3, -.2, 0, .3, .9, 2.2), (-.9, 0, 0, .75, 1.4, 2.2), (0, .1, 0, .9, 1.55, 2.2), (.8, 0, 0, .75, 1.4, 2.2), (1.2, -.2, 0, .3, .9, 2.2)], "polimero", n=10).data.transform(Matrix.Translation(B(p[0] + ox, p[1], p[2])) @ Matrix.Diagonal((lato, 1, 1, 1)))


def presa():
    pugno(SPOSTA["presa"])


def chiusa():
    pugno(SPOSTA["pugno"], 1.6, 2.0, 0, False, -1)


def granata():
    pugno(SPOSTA["granata"], 2.75, 2.75, 0, False, 1)


def stretta():
    pugno(SPOSTA["stretta"], 1.3, 1.75, 0, False, 1)


def sotto():
    """Mano sinistra aperta sotto l'astina: palmo in basso, dita sul fianco destro, pollice sul sinistro."""
    ox = SPOSTA["sotto"]
    t = []
    for i, (z, r) in enumerate(((3.7, .92), (1.6, .96), (-.5, .92), (-2.4, .82))):
        mcp = (1.5 - .25 * abs(i - 1), -3.9, z)
        a, b, c = (3.55, -2.5, z + .75), (3.7, -.1, z + 1.1), (3.1, 1.7 - .3 * abs(i - 1), z + 1.2)
        t += [((-1.5, -4.6, z * .45 - 3.6), mcp, 1.35, r * 1.2), (mcp, a, r * 1.15, r * 1.02), (a, b, r * 1.02, r * .95), (b, c, r * .95, r * .84)]
    t += [((-.6, -4.4, 2.4), (-1.0, -4.6, -2.8), 1.35, 1.7), ((-1.2, -4.8, -3.4), (-1.6, -5.4, -7.2), 1.9, 2.05),
          ((-1.8, -4.4, -3.6), (-3.3, -3.0, -.7), 1.55, 1.2), ((-3.3, -3.0, -.7), (-3.75, -.8, 1.7), 1.15, 1.02), ((-3.75, -.8, 1.7), (-3.45, .7, 3.9), 1.02, .86),
          ((-1.4, -4.1, 1.8), (-2.9, -3.4, -.6), 1.1, 1.1)]
    capsule(t, ox, "tessuto", (3, 7, 11, 15, 16, 19, 20))


def braccio():
    """Avambraccio: parte dal polso (origine) e va all'indietro."""
    ox = SPOSTA["braccio"]
    loft([(2.4, ox, 0, 3.9, 3.9, 2.2), (.6, ox, 0, 4.5, 4.3, 2.2), (-2.2, ox, 0, 5.2, 4.9, 2.2), (-5.2, ox, 0, 5.9, 5.6, 2.2), (-5.6, ox, 0, 5.4, 5.1, 2.2)], "tessuto", n=20)
    giro([(-1.9, 2.4), (-1.8, 2.72), (.0, 2.55), (.1, 2.2)], "gomma", ox, 0, 0, 20)
    box((ox, 2.55, -.9), (2.6, .5, 2.2), "pelle", .15)
    s = []
    import random
    random.seed(4)
    for i in range(15):  # manica con pieghe
        z = -4.6 - i * 1.9
        w = 6.3 + i * .22 + (.55 if i % 3 == 1 else -.12 if i % 3 == 2 else .1) * (1 if i < 9 else .5)
        s.append((z, ox + random.uniform(-.16, .16), random.uniform(-.18, .12), w, w * .95, 2.2))
    s.insert(0, (-4.55, ox, 0, 5.5, 5.2, 2.2))
    loft(s, "tessuto_manica", n=22, liscia=80)


def mani():
    for nome, f in (("presa", presa), ("pugno", chiusa), ("sotto", sotto), ("granata", granata), ("braccio", braccio), ("stretta", stretta)):
        parte(nome)
        f()
    parte("")
    return []


MANI = {"mani": mani}
