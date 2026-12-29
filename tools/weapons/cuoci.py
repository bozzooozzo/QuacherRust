"""Costruisce un modello, stende le UV, cuoce le texture ed esporta l'OBJ.
blender -b --python cuoci.py -- <nome,...|tutte> [vista|bozza|finale|ritratto]   (uscita in $ARMI_OUT, poi impacchetta.py)"""
import bpy, bmesh, sys, os, math, random
qui = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, qui)
sys.dont_write_bytecode = True
import forme, materiali, modelli, oggetti, mani
from mathutils import Vector

FUORI = os.environ.get("ARMI_OUT", "/tmp/quacher_armi")
os.makedirs(FUORI, exist_ok=True)
nomi, modo = sys.argv[sys.argv.index("--") + 1].split(","), (sys.argv[sys.argv.index("--") + 2:] or ["vista"])[0]
TUTTI = {n: getattr(modelli, n) for n in modelli.ARMI} | oggetti.OGGETTI
if nomi == ["tutte"]:
    nomi = list(TUTTI)


def cycles(campioni):
    s = bpy.context.scene
    s.render.engine = 'CYCLES'
    s.cycles.device = 'CPU'
    s.cycles.samples = campioni
    s.cycles.use_adaptive_sampling = s.cycles.use_denoising = False
    s.render.threads_mode = 'FIXED'
    s.render.threads = 2
    s.view_settings.view_transform = 'Standard'
    s.render.bake.margin = 6


def unisci():
    """Un oggetto per parte, tutti con le stesse UV."""
    fatti = {}
    for p, lista in forme.PARTI.items():
        lista = [o for o in lista if o.name in bpy.data.objects]
        if not lista:
            continue
        bpy.ops.object.select_all(action='DESELECT')
        for o in lista:
            o.select_set(True)
        bpy.context.view_layer.objects.active = lista[0]
        if len(lista) > 1:
            bpy.ops.object.join()
        o = lista[0]
        o.name = p or "corpo"
        o.data.use_auto_smooth = True
        o.data.auto_smooth_angle = math.radians(46)
        fatti[p] = o
    return fatti


def stendi(parti, margine):
    bpy.ops.object.select_all(action='DESELECT')
    for o in parti.values():
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.smart_project(angle_limit=math.radians(58), island_margin=0.0, scale_to_bounds=False)
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode='OBJECT')
    # Il fianco destro, il sotto e l'interno si vedono poco: isole piu' piccole.
    for o in parti.values():
        bm = bmesh.new()
        bm.from_mesh(o.data)
        uv = bm.loops.layers.uv.active
        viste = set()
        for f in bm.faces:
            if f.index in viste:
                continue
            isola, coda = [], [f]
            viste.add(f.index)
            while coda:
                g = coda.pop()
                isola.append(g)
                for l in g.loops:
                    l2 = l.link_loop_radial_next
                    h = l2.face
                    if h.index not in viste and (l[uv].uv - l2.link_loop_next[uv].uv).length < 1e-5 and (l.link_loop_next[uv].uv - l2[uv].uv).length < 1e-5:
                        viste.add(h.index)
                        coda.append(h)
            n = sum((g.normal * g.calc_area() for g in isola), Vector())
            n = n.normalized() if n.length > 1e-6 else n
            k = .62 if n.x < -.75 or n.z < -.75 or n.y < -.8 else 1.0  # destra, sotto, davanti
            if all(o.data.materials[g.material_index].name.startswith(("nero", "luce")) for g in isola):
                k = .2
            for g in isola:
                for l in g.loops:
                    l[uv].uv = l[uv].uv * k
        bm.to_mesh(o.data)
        bm.free()
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method='FRACTION', margin=margine)
    bpy.ops.object.mode_set(mode='OBJECT')


def cifre(lettera, *numeri, dec=2):
    """Riga OBJ corta: 0.50 -> .5"""
    def c(x):
        t = f"{x:.{dec}f}".rstrip("0").rstrip(".")
        t = t.replace("0.", ".", 1) if t.startswith(("0.", "-0.")) else t
        return "0" if t in ("", "-0") else t
    return " ".join([lettera, *map(c, numeri)])


def esporta(nome, parti, atlante):
    """OBJ in unita' di gioco (Y alto, +Z avanti), un file per parte."""
    tot = 0
    for p, o in parti.items():
        me = o.data
        me.calc_loop_triangles()
        me.calc_normals_split()
        v, vt, vn, righe = [], {}, {}, []
        dx = mani.SPOSTA.get(p, 0) if nome == "mani" else 0
        for q in me.vertices:
            v.append(cifre("v", (q.co.x + dx) * forme.CM, q.co.z * forme.CM, -q.co.y * forme.CM))
        uv = me.uv_layers.active.data
        for t in me.loop_triangles:
            if t.area < 1e-5:
                continue
            c = []
            for vi, li, no in zip(t.vertices, t.loops, t.split_normals):
                a = vt.setdefault(cifre("vt", *uv[li].uv, dec=4), len(vt) + 1)
                b = vn.setdefault(cifre("vn", no[0], no[2], -no[1]), len(vn) + 1)
                c.append("%d/%d/%d" % (vi + 1, a, b))
            righe.append("f " + " ".join(c))
        tot += len(righe)
        with open(f"{FUORI}/{nome}{'_' + p if p else ''}.obj", "w") as f:
            f.write("\n".join(v + list(vt) + list(vn) + [f"usemtl {atlante}"] + righe) + "\n")
    print("TRIANGOLI", nome, tot, {p or "corpo": len(o.data.loop_triangles) for p, o in parti.items()}, flush=True)


def scena_vista(parti, nome, w, h, campioni, trequarti=True, file=None, sagoma=False):
    s = bpy.context.scene
    cycles(campioni)
    s.render.film_transparent = True
    pts = [o.matrix_world @ v.co for o in parti.values() for v in o.data.vertices]
    lo, hi = [Vector(f(p[i] for p in pts) for i in range(3)) for f in (min, max)]
    c, d = (lo + hi) / 2, hi - lo
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    s.collection.objects.link(cam)
    s.camera = cam
    # vista dal fianco sinistro dell'arma, canna verso sinistra... specchiata: canna a destra dal fianco destro
    dir_ = Vector((-1, -.55, .38)).normalized() if trequarti else Vector((-1, 0, 0))
    if "VISTA" in os.environ:
        dir_ = forme.B(*map(float, os.environ["VISTA"].split(","))).normalized()
    cam.data.type = 'ORTHO'
    cam.rotation_euler = (-dir_).to_track_quat('-Z', 'Y').to_euler()
    bpy.context.view_layer.update()
    inv = cam.rotation_euler.to_matrix().transposed()
    q = [inv @ (p - c) for p in pts]
    x0, x1, y0, y1 = min(p.x for p in q), max(p.x for p in q), min(p.y for p in q), max(p.y for p in q)
    cam.location = c + cam.rotation_euler.to_matrix() @ Vector(((x0 + x1) / 2, (y0 + y1) / 2, 300))
    cam.data.ortho_scale = max(x1 - x0, (y1 - y0) * w / h) * 1.04
    cam.data.clip_end = 1000
    m = s.world or bpy.data.worlds.new("w")
    s.world = m
    m.use_nodes = True
    m.node_tree.nodes["Background"].inputs[0].default_value = (.5, .55, .62, 1)
    m.node_tree.nodes["Background"].inputs[1].default_value = .55
    def area(pos, forza, dim, colore):
        l = bpy.data.lights.new("l", 'AREA')
        l.energy, l.size, l.color = forza, dim, colore
        o = bpy.data.objects.new("l", l)
        o.location = c + Vector(pos) * d.length
        o.rotation_euler = (c - o.location).to_track_quat('-Z', 'Y').to_euler()
        s.collection.objects.link(o)
    k = d.length ** 2
    area((-.8, -.7, 1.2), 14 * k, d.length * .5, (1, .95, .88))
    area((-.9, 1.0, .25), 9 * k, d.length * .25, (.8, .9, 1))
    area((.7, .2, .9), 9 * k, d.length * .3, (1, .9, .8))
    s.render.resolution_x, s.render.resolution_y = w, h
    s.render.image_settings.file_format = 'PNG'
    s.render.filepath = file or f"{FUORI}/vista_{nome}.png"
    bpy.ops.render.render(write_still=True)


for nome in nomi:
    forme.pulisci()
    scritte = TUTTI[nome]() or []
    parti = unisci()
    vetro = parti.pop("vetro", None)
    if "PARTE" in os.environ:  # guarda una parte sola
        for p in [p for p in parti if p != os.environ["PARTE"]]:
            bpy.data.objects.remove(parti.pop(p))
    scr = [(f"{FUORI}/scritte/{''.join(ch if ch.isalnum() else '_' for ch in t)}.png", *r) for t, *r in scritte]
    passi = [materiali.costruisci(m, scr, usura=oggetti.USURA.get(nome, 1.0), raggio=oggetti.RAGGIO.get(nome, .07)) for m in bpy.data.materials if m.users]
    if modo in ("vista", "ritratto", "sagoma"):
        for p in passi:
            p('vista')
        if modo == "vista":
            tri = sum(len(p.vertices) - 2 for o in parti.values() for p in o.data.polygons)
            print("TRIANGOLI", nome, tri, flush=True)
            scena_vista(parti, nome + os.environ.get("PARTE", "") + os.environ.get("NOTA", ""), 900, 450, 14)
        else:
            if vetro:
                vetro.hide_render = True
            w, h = (512, 256) if modo == "ritratto" else (512, 512)
            scena_vista(parti, nome, w * 2, h * 2, 40 if modo == "ritratto" else 6, modo == "ritratto", f"{FUORI}/{modo}_{nome}.png")
        continue
    lato = oggetti.LATO.get(nome, 1024) if modo == "finale" else 512
    stendi(parti, 5 / lato)
    esporta(nome, parti, nome)
    if vetro:
        esporta(nome + "_vetro", {"": vetro}, "vetro") if vetro.data.uv_layers else None
    cycles(24 if modo == "finale" else 4)
    bpy.ops.object.select_all(action='DESELECT')
    for o in parti.values():
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
    for tipo in ('a', 'orm', 'n'):
        img = bpy.data.images.new(tipo, lato, lato, alpha=False)
        img.colorspace_settings.name = 'sRGB' if tipo == 'a' else 'Non-Color'
        for m, p in zip([m for m in bpy.data.materials if m.users], passi):
            p(tipo)
            n = m.node_tree.nodes.new("ShaderNodeTexImage")
            n.image = img
            m.node_tree.nodes.active = n
        bpy.context.scene.cycles.samples = (24 if tipo != 'n' else 16) if modo == "finale" else 4
        bpy.ops.object.bake(type='NORMAL' if tipo == 'n' else 'EMIT', use_clear=True, margin=6)
        img.filepath_raw = f"{FUORI}/{nome}_{tipo}.png"
        img.file_format = 'PNG'
        img.save()
    print("FATTO", nome, flush=True)
