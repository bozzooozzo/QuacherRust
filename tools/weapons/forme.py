"""Forme di base per modellare in Blender. Unita' cm; X destra, Y alto, Z avanti; origine nel palmo."""
import bpy, bmesh, math
from mathutils import Vector, Matrix

CM = 0.31  # unita' di gioco per centimetro
PARTI = {}  # nome parte -> oggetti; "" = corpo
_parte = ""


def B(x, y, z):  # spazio dell'arma -> Blender (che esporta guardando verso -Y)
    return Vector((-x, -z, y))


def parte(nome):
    global _parte
    _parte = nome


def pulisci():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    PARTI.clear()
    parte("")


def _obj(bm, mat, bevel=0.0, seg=1, angolo=32, liscia=45):
    """Chiude una forma: normali in fuori, smusso, ombreggiatura; `mat` e' il nome in materiali.py."""
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel > 0:
        lati = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle(0) > math.radians(angolo)]
        bmesh.ops.bevel(bm, geom=lati, offset=bevel, segments=seg, profile=0.5, affect='EDGES', clamp_overlap=True)
    me = bpy.data.meshes.new("m")
    bm.to_mesh(me)
    bm.free()
    o = bpy.data.objects.new("o", me)
    bpy.context.collection.objects.link(o)
    me.materials.append(bpy.data.materials.get(mat) or bpy.data.materials.new(mat))
    me.use_auto_smooth = True
    me.auto_smooth_angle = math.radians(liscia)
    for p in me.polygons:
        p.use_smooth = True
    PARTI.setdefault(_parte, []).append(o)
    return o


def ruota(o, asse, gradi, centro=(0, 0, 0)):
    """Ruota attorno a un asse dell'arma ('x','y','z') passante per `centro`."""
    c = B(*centro)
    v = {'x': (1, 0, 0), 'y': (0, 0, 1), 'z': (0, 1, 0)}[asse]
    o.data.transform(Matrix.Translation(c) @ Matrix.Rotation(math.radians(gradi), 4, Vector(v)) @ Matrix.Translation(-c))
    return o


def box(c, s, mat, bevel=0.12, seg=1, su=1.0, avanti=1.0, rot=None):
    """Scatola; `su` rastrema la faccia superiore, `avanti` quella anteriore."""
    bm = bmesh.new()
    v = {}
    for i in (-1, 1):
        for j in (-1, 1):
            for k in (-1, 1):
                t = su if j > 0 else 1.0
                a = avanti if k > 0 else 1.0
                v[i, j, k] = bm.verts.new(B(c[0] + i * s[0] / 2 * t * a, c[1] + j * s[1] / 2 * a, c[2] + k * s[2] / 2 * t))
    for f in ([(-1, -1, -1), (-1, -1, 1), (-1, 1, 1), (-1, 1, -1)], [(1, -1, -1), (1, -1, 1), (1, 1, 1), (1, 1, -1)],
              [(-1, -1, -1), (1, -1, -1), (1, -1, 1), (-1, -1, 1)], [(-1, 1, -1), (1, 1, -1), (1, 1, 1), (-1, 1, 1)],
              [(-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1)], [(-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1)]):
        bm.faces.new([v[p] for p in f])
    o = _obj(bm, mat, bevel, seg)
    if rot:
        ruota(o, rot[0], rot[1], c)
    return o


def prof(punti, largo, mat, x=0.0, bevel=0.15, seg=1, asse='x', dove=0.0, liscia=45):
    """Profilo estruso. asse 'x': punti (z, y); asse 'z': punti (x, y) estrusi da `dove`; asse 'y': punti (x, z)."""
    bm = bmesh.new()

    def P(a, b, t):
        if asse == 'x':
            return B(x + t, b, a)
        if asse == 'z':
            return B(x + a, b, dove + t)
        return B(x + a, dove + t, b)
    f = [bm.verts.new(P(a, b, -largo / 2)) for a, b in punti]
    g = [bm.verts.new(P(a, b, largo / 2)) for a, b in punti]
    n = len(punti)
    bm.faces.new(f)
    bm.faces.new(g)
    for i in range(n):
        bm.faces.new([f[i], f[(i + 1) % n], g[(i + 1) % n], g[i]])
    return _obj(bm, mat, bevel, seg, liscia=liscia)


def giro(profilo, mat, x=0.0, y=0.0, z=0.0, lati=16, asse='z', fase=0.0, liscia=40, bevel=0.0):
    """Solido di rivoluzione: profilo [(lungo l'asse, raggio)]; raggio 0 = punta chiusa."""
    bm = bmesh.new()
    anelli = []
    for t, r in profilo:
        an = []
        for k in range(lati if r > 1e-6 else 1):
            a = math.tau * (k + fase) / lati
            u, w = r * math.cos(a), r * math.sin(a)
            p = {'z': (x + u, y + w, z + t), 'x': (x + t, y + u, z + w), 'y': (x + u, y + t, z + w)}[asse]
            an.append(bm.verts.new(B(*p)))
        anelli.append(an)
    for a, b in zip(anelli, anelli[1:]):
        for k in range(lati):
            q = (k + 1) % lati
            if len(a) == 1 and len(b) == 1:
                continue
            if len(a) == 1:
                bm.faces.new([a[0], b[k], b[q]])
            elif len(b) == 1:
                bm.faces.new([a[k], a[q], b[0]])
            else:
                bm.faces.new([a[k], a[q], b[q], b[k]])
    for a in (anelli[0], anelli[-1]):
        if len(a) > 1 and profilo[0] != profilo[-1]:
            bm.faces.new(a)
    return _obj(bm, mat, bevel, liscia=liscia)


def cil(z0, z1, r, mat, x=0.0, y=0.0, z=0.0, lati=16, asse='z', smusso=0.1, r2=None, fase=0.0):
    """Cilindro con bordi smussati, lungo l'asse da z0 a z1."""
    r2 = r if r2 is None else r2
    s = min(smusso, abs(z1 - z0) / 2.1, r * 0.9, r2 * 0.9)
    pr = [(z0, r - s), (z0 + s, r), (z1 - s, r2), (z1, r2 - s)] if s > 0 else [(z0, r), (z1, r2)]
    return giro(pr, mat, x, y, z, lati, asse, fase)


def canna(z0, z1, r, foro, mat, x=0.0, y=0.0, lati=16, prof_foro=3.0):
    """Tubo con bocca forata (interno nero grazie all'occlusione)."""
    s = 0.08
    giro([(z0, r), (z1 - s, r), (z1, r - s), (z1, foro + s / 2), (z1 - s, foro)], mat, x, y, 0, lati)
    return giro([(z1 - 0.05, foro), (z1 - prof_foro, foro), (z1 - prof_foro, 0)], "nero", x, y, 0, lati)


def sezione(cx, cy, w, h, e=2.6, n=16):
    """Contorno superellittico; e=2 ellisse, 4+ quasi rettangolo."""
    out = []
    for k in range(n):
        a = math.tau * (k + 0.5) / n
        c, s = math.cos(a), math.sin(a)
        out.append((cx + w / 2 * math.copysign(abs(c) ** (2 / e), c), cy + h / 2 * math.copysign(abs(s) ** (2 / e), s)))
    return out


def loft(sez, mat, asse='z', e=2.6, n=16, liscia=60, bevel=0.0):
    """Corpo morbido per sezioni. asse 'z': (z, x, y, largo, alto[, e]); asse 'y': (y, x, z, largo, lungo[, e])."""
    bm = bmesh.new()
    anelli = []
    for s in sez:
        t, a, b, w, h = s[:5]
        pts = sezione(a, b, w, h, s[5] if len(s) > 5 else e, n)
        anelli.append([bm.verts.new(B(u, v, t) if asse == 'z' else B(u, t, v)) for u, v in pts])
    for a, b in zip(anelli, anelli[1:]):
        for k in range(n):
            bm.faces.new([a[k], a[(k + 1) % n], b[(k + 1) % n], b[k]])
    bm.faces.new(anelli[0])
    bm.faces.new(anelli[-1])
    return _obj(bm, mat, bevel, liscia=liscia)


def morbida(p, k=3):
    """Curva che passa per i punti (Catmull-Rom), `k` tratti ciascuno."""
    q = [Vector(a) for a in p]
    q = [q[0] * 2 - q[1]] + q + [q[-1] * 2 - q[-2]]
    out = []
    for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
        for i in range(k):
            t = i / k
            out.append(tuple(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)))
    return out + [tuple(p[-1])]


def tubo(punti, r, mat, lati=8, piatto=1.0, chiuso=False):
    """Tondino o fascetta lungo una linea spezzata (x, y, z); cavi e cinghie diventano curvi. `piatto` allarga lungo X."""
    if mat in ("gomma", "cordura", "rosso") and not chiuso:
        punti = morbida(punti)
    ps = [B(*p) for p in punti]
    bm = bmesh.new()
    anelli = []
    n = len(ps)
    su = None
    for i, p in enumerate(ps):
        d = (ps[(i + 1) % n] - ps[i - 1]) if chiuso else (ps[min(i + 1, n - 1)] - ps[max(i - 1, 0)])
        d.normalize()
        if su is None:
            su = Vector((1, 0, 0)) if abs(d.x) < 0.9 else Vector((0, 0, 1))
        u = (su - d * su.dot(d)).normalized()
        w = d.cross(u)
        anelli.append([bm.verts.new(p + u * r * piatto * math.cos(math.tau * (k + .5) / lati) + w * r * math.sin(math.tau * (k + .5) / lati)) for k in range(lati)])
        su = u
    coppie = list(zip(anelli, anelli[1:])) + ([(anelli[-1], anelli[0])] if chiuso else [])
    for a, b in coppie:
        for k in range(lati):
            bm.faces.new([a[k], a[(k + 1) % lati], b[(k + 1) % lati], b[k]])
    if not chiuso:
        bm.faces.new(anelli[0])
        bm.faces.new(anelli[-1])
    return _obj(bm, mat, liscia=50)


def arco(c, r, a0, a1, n=8, x=0.0):
    """Punti (x, y, z) su un arco nel piano verticale YZ; angoli in gradi, 0 = avanti, 90 = su."""
    return [(x, c[1] + r * math.sin(math.radians(a0 + (a1 - a0) * i / n)), c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def slitta(z0, z1, y, mat, x=0.0, largo=2.1, alto=0.55, passo=1.0, rot=0, centro=None):
    """Slitta a pettine (dente 0,52, passo 1 cm)."""
    pts = [(z0, y), (z0, y + alto)]
    z = z0
    while z + passo <= z1 + 1e-3:
        pts += [(z + 0.52, y + alto), (z + 0.56, y + alto * 0.45), (z + passo - 0.04, y + alto * 0.45), (z + passo, y + alto)]
        z += passo
    pts += [(z1, y + alto), (z1, y)]
    pul = []
    for p in pts:
        if not pul or abs(p[0] - pul[-1][0]) + abs(p[1] - pul[-1][1]) > 0.02:
            pul.append(p)
    o = prof(pul, largo, mat, x=x, bevel=0)
    if rot:
        ruota(o, 'z', rot, (centro[0], centro[1], 0))
    return o


def vite(x, y, z, lato=1, r=0.35, mat="acciaio", asse='x', sporge=0.12):
    """Vite a brugola su un fianco (lato -1 sinistra, 1 destra) o in alto."""
    b = {'x': x, 'y': y, 'z': z}[asse]
    c = [x, y, z]
    c['xyz'.index(asse)] = b
    pr = [(-0.1 * lato, r), (sporge * lato * 0.6, r), (sporge * lato, r * 0.82), (sporge * lato, r * 0.5), (-0.02 * lato, r * 0.45), (-0.02 * lato, 0)]
    return giro(pr, mat, c[0], c[1], c[2], 8, asse)


def taglia(o, *taglierini):
    """Sottrae forme da `o` (feritoie, finestre)."""
    bpy.context.view_layer.objects.active = o
    for t in taglierini:
        m = o.modifiers.new("b", 'BOOLEAN')
        m.operation, m.solver, m.object = 'DIFFERENCE', 'EXACT', t
        bpy.ops.object.modifier_apply(modifier=m.name)
        for lista in PARTI.values():
            if t in lista:
                lista.remove(t)
        bpy.data.objects.remove(t)
    return o


def specchia(f):
    """Chiama f(lato) per i due fianchi."""
    return [f(-1), f(1)]


def paragrilletto(z0, z1, y, giu, mat="acciaio", r=0.22):
    """Ponticello tra z0 (dietro) e z1 (davanti), attaccato a quota y."""
    tubo([(0, y + .3, z0), (0, y - giu * .7, z0 + .1), (0, y - giu, z0 + .9), (0, y - giu, z1 - 1.1), (0, y - giu * .75, z1 - .3), (0, y + .3, z1)], r, mat, 6, piatto=2.6)


def grilletto(z, y, mat="acciaio", lungo=2.6):
    prof([(z - .35, y + .3), (z + .45, y + .3), (z + .3, y - lungo * .4), (z + .55, y - lungo * .8), (z + .75, y - lungo), (z + .3, y - lungo), (z - .05, y - lungo * .75), (z - .25, y - lungo * .35)], 0.7, mat, bevel=0.08)


def impugnatura(y_alto, z, mat="gomma", lungo=9.5, inclina=2.6, largo=2.9, prof_=4.6):
    """Impugnatura a pistola anatomica: dal castello (y_alto) in giu', inclinata all'indietro."""
    s = []
    for t, dw, dl, dz in ((0, 0.0, 0.9, .1), (.08, .05, .3, 0), (.25, .15, -.2, -.05), (.42, .3, .1, .05), (.6, .2, -.1, 0), (.8, .25, .1, .05), (.95, .3, .45, 0), (1, 0, .1, 0)):
        s.append((y_alto - lungo * t, 0, z - inclina * t + dz, largo + dw, prof_ + dl, 2.7))
    return loft(s, mat, asse='y', n=14)
