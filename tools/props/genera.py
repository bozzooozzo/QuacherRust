"""Costruisce gli arredi, cuoce gli atlanti di texture e scrive assets/gfx/props.

  tools/props/genera.sh [--bozza] [--solo nome,nome] [--obj]

--bozza: texture piccole e pochi campioni; --solo: solo questi arredi (atlante "prova");
--obj: riscrive solo gli .obj, senza cuocere (le uv devono essere rimaste uguali).
"""
import json
import os
import random
import sys
import time
import zlib
from math import ceil

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
from mathutils import Vector
from mathutils.geometry import tessellate_polygon

import materiali
import modelli

QUI = os.path.dirname(os.path.abspath(__file__))
FUORI = os.path.join(QUI, "../../assets/gfx/props")
TMP = os.environ.get("QUACHER_TMP", "/tmp/quacher_props")
arg = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
BOZZA, SOLO_OBJ = "--bozza" in arg, "--obj" in arg
SOLO = arg[arg.index("--solo") + 1].split(",") if "--solo" in arg else None
LATO = 1024 if BOZZA else 2048
MARGINE = 3  # pixel attorno a ogni isola, a 2048


def impacchetta(rett, scala, lato):
    """Skyline: rett = [(id, w, h)] in unita'; restituisce {id: (x, y, ruotato)} o None."""
    voci = []
    for i, w, h in rett:
        a, b = ceil(w * scala) + 2 * MARGINE, ceil(h * scala) + 2 * MARGINE
        voci.append((i, max(a, b), min(a, b), b > a))
    voci.sort(key=lambda v: (-v[2], -v[1]))
    linea, out = [(0, 0, lato)], {}  # (x, y, larghezza)
    for i, w, h, giro in voci:
        meglio = None
        for ww, hh, g in ((w, h, giro), (h, w, not giro)):
            for k in range(len(linea)):
                x = linea[k][0]
                if x + ww > lato: break
                y, resto, j = 0, ww, k
                while resto > 0: y = max(y, linea[j][1]); resto -= linea[j][2]; j += 1
                if y + hh <= lato and (meglio is None or (y + hh, x) < meglio[:2]): meglio = (y + hh, x, y, ww, hh, g)
        if meglio is None: return None
        _, x, y, ww, hh, g = meglio
        out[i] = (x, y, g)
        nuova = []
        for lx, ly, lw in linea:
            if lx + lw <= x or lx >= x + ww: nuova.append((lx, ly, lw)); continue
            if lx < x: nuova.append((lx, ly, x - lx))
            if lx + lw > x + ww: nuova.append((x + ww, ly, lx + lw - x - ww))
        nuova.append((x, y + hh, ww)); nuova.sort()
        linea = [nuova[0]]
        for s in nuova[1:]:
            if s[1] == linea[-1][1]: linea[-1] = (linea[-1][0], s[1], linea[-1][2] + s[2])
            else: linea.append(s)
    return out


class Arredo:
    def __init__(self, nome, atlante, dens, muro, parti):
        self.nome, self.atlante, self.dens, self.muro = nome, atlante, dens, muro
        self.V, self.F = [], []
        for p in parti:
            k = len(self.V)
            self.V += p.V
            for f in p.F: f = f.copia(); f.v = [i + k for i in f.v]; f.campione = getattr(p, "campione", False); self.F.append(f)
        self.F = [t for f in self.F if self.area(f) > 1e-5 for t in self.convesse(f)]
        self.normali()

    def convesse(self, f):
        """Il gioco apre i poligoni a ventaglio: quelli concavi vanno divisi in triangoli qui."""
        p, n = [self.V[i] for i in f.v], self._n
        k = len(p)
        if k < 5 or all((p[i] - p[i - 1]).cross(p[(i + 1) % k] - p[i]).dot(n) > -1e-6 for i in range(k)): return [f]
        out = []
        for j, q in enumerate(tessellate_polygon([p])):
            if (p[q[1]] - p[q[0]]).cross(p[q[2]] - p[q[0]]).dot(n) < 0: q = q[::-1]
            t = f.copia(); t.uid = (f.uid, j)
            t.v, t.uv, t.loc = [[x[i] for i in q] for x in (f.v, f.uv, f.loc)]
            if f.tinta: t.tinta = [f.tinta[i] for i in q]
            out.append(t)
        return out

    def area(self, f):
        n, p = Vector(), [self.V[i] for i in f.v]
        for a, b in zip(p[1:], p[2:]): n += (a - p[0]).cross(b - p[0])
        f_n = n.normalized()
        self._n = f_n
        return n.length / 2

    def normali(self):
        """Normali morbide fino a 50 gradi, pesate per area: le facce grandi restano piatte e gli smussi curvano."""
        dati = []
        for f in self.F: a = self.area(f); dati.append((self._n, a))
        vicini = {}
        for i, f in enumerate(self.F):
            for v in f.v: vicini.setdefault(v, []).append(i)
        for i, f in enumerate(self.F):
            if f.normale: continue
            f.normale = [sum((dati[j][0] * dati[j][1] ** 1.5 for j in vicini[v] if dati[j][0].dot(dati[i][0]) > .64), Vector()).normalized() for v in f.v]

    def triangoli(self): return sum(len(f.v) - 2 for f in self.F if not f.campione)


def carica():
    out = []
    for nome, (atlante, dens, muro, fn) in modelli.ARREDI.items():
        if SOLO and nome not in SOLO: continue
        random.seed(zlib.crc32(nome.encode()))
        out.append(Arredo(nome, "prova" if SOLO else atlante, dens, muro, fn()))
        a = out[-1]
        lo, hi = [[f(a.V[k][i] for x in a.F if not x.campione for k in x.v) for i in range(3)] for f in (min, max)]
        print(f"{nome:18s} tri {a.triangoli():5d}  " + "  ".join(f"{x}[{l:.1f} {h:.1f}]" for x, l, h in zip("xyz", lo, hi)))
    return out


def srotola(arredi):
    """Assegna le uv definitive (0..1) nell'atlante; si cuoce solo la prima copia di ogni parte."""
    isole, prime, dove = {}, {}, {}
    for a in arredi:
        for f in a.F:
            if f.fisso: continue
            f_primo = f.uid not in prime
            if f_primo: prime[f.uid] = f
            f.primo = f_primo
            d = isole.setdefault(f.isola, [1e9, 1e9, -1e9, -1e9, a.dens])
            for u, v in f.uv: d[0], d[1], d[2], d[3] = min(d[0], u), min(d[1], v), max(d[2], u), max(d[3], v)
    rett = [(i, (d[2] - d[0]) * d[4], (d[3] - d[1]) * d[4]) for i, d in isole.items()]
    lo, hi, ok = .5, 80.0, None
    for _ in range(9):
        s = (lo * hi) ** .5
        p = impacchetta(rett, s, 2048)
        if p: lo, ok, scala = s, p, s
        else: hi = s
    aree = {a.nome: sum((isole[i][2] - isole[i][0]) * (isole[i][3] - isole[i][1]) * a.dens ** 2 for i in {f.isola for f in a.F if not f.fisso and f.primo}) for a in arredi}
    print(f"  {len(isole)} isole, {scala:.2f} pixel per unita', pieno {sum(aree.values()) * (scala / 2048) ** 2:.0%}; quota: " + ", ".join(f"{n} {v / sum(aree.values()):.0%}" for n, v in sorted(aree.items(), key=lambda x: -x[1])))
    for a in arredi:
        for f in a.F:
            if f.fisso: continue
            x, y, giro = ok[f.isola]
            d = isole[f.isola]
            q = [((u - d[0]) * d[4] * scala + MARGINE, (v - d[1]) * d[4] * scala + MARGINE) for u, v in f.uv]
            f.uv = [((x + (v if giro else u)) / 2048, (y + (u if giro else v)) / 2048) for u, v in q]


def oggetto(a, x, mats):
    """Mesh Blender dell'arredo, spostata di x per non fare ombra alle altre."""
    V = [(v.x, -v.z, v.y) for v in a.V]
    F = [f for f in a.F if not f.fisso]
    me = bpy.data.meshes.new(a.nome)
    me.from_pydata(V, [], [f.v for f in F])
    nomi = sorted({f.mat for f in F})
    for n in nomi: me.materials.append(mats[n][0])
    me.polygons.foreach_set("material_index", [nomi.index(f.mat) for f in F])
    me.polygons.foreach_set("use_smooth", [True] * len(F))
    uv = me.uv_layers.new(name="uv")
    uv.data.foreach_set("uv", [c for f in F for uv in f.uv for c in (uv if f.primo else (-1, -1))])
    loc = me.attributes.new("loc", "FLOAT_VECTOR", "CORNER")
    loc.data.foreach_set("vector", [c for f in F for p in f.loc for c in p])
    rnd = me.attributes.new("rnd", "FLOAT", "FACE")
    rnd.data.foreach_set("value", [f.rnd for f in F])
    me.use_auto_smooth = True
    me.normals_split_custom_set([(n[0], -n[2], n[1]) for f in F for n in f.normale])
    o = bpy.data.objects.new(a.nome, me)
    o.location = (x, 0, 0)
    bpy.context.collection.objects.link(o)
    # pavimento (o muro) che fa ombra alla base
    r = 400
    q = [(-r, .15, -r), (r, .15, -r), (r, .15, r), (-r, .15, r)] if a.muro else [(-r, -r, -.15), (r, -r, -.15), (r, r, -.15), (-r, r, -.15)]
    pm = bpy.data.meshes.new("piano"); pm.from_pydata(q, [], [(0, 1, 2, 3)])
    p = bpy.data.objects.new("piano", pm); p.location = (x, 0, 0)
    bpy.context.collection.objects.link(p)
    return o


def cuoci(atlante, arredi):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.use_denoising = False
    sc.render.threads_mode, sc.render.threads = "FIXED", 2
    testi = {f.mat for a in arredi for f in a.F if not f.fisso}
    mats = {t: materiali.crea(t, TMP) for t in sorted(testi)}
    ogg = [oggetto(a, i * 1000.0, mats) for i, a in enumerate(arredi)]
    for o in bpy.data.objects: o.select_set(False)
    for o in ogg: o.select_set(True)
    bpy.context.view_layer.objects.active = ogg[0]
    bk = sc.render.bake
    bk.margin, bk.use_clear = 4, True
    for quale, tipo, camp in (("a", "EMIT", 8), ("orm", "EMIT", 8), ("n", "NORMAL", 8)):
        t0 = time.time()
        lato = LATO if quale == "a" else LATO // 2
        img = bpy.data.images.new(quale, lato, lato, alpha=False)
        img.colorspace_settings.name = "sRGB" if quale == "a" else "Non-Color"
        img.generated_color = (.5, .5, 1, 1) if quale == "n" else (.3, .3, .3, 1)
        sc.cycles.samples = 3 if BOZZA else camp
        for m, fase in mats.values(): fase(quale, img)
        bpy.ops.object.bake(type=tipo, margin=4, use_clear=False)
        img.filepath_raw = os.path.join(TMP, f"{atlante}_{quale}.png"); img.file_format = "PNG"; img.save()
        print(f"  {atlante}_{quale}: {time.time() - t0:.0f} s", flush=True)


def num(x, d):
    s = f"{x:.{d}f}".rstrip("0").rstrip(".") if d else str(round(x))
    return "0" if s in ("-0", "") else s.replace("0.", ".", 1) if s.startswith("0.") else s.replace("-0.", "-.", 1) if s.startswith("-0.") else s


def scrivi(a):
    """OBJ compatto. Il colore dei vertici (solo dove serve) segue la posizione: `v x y z r g b`."""
    righe, tab = [], {"v": {}, "vt": {}, "vn": {}}
    def idx(tipo, testo): return tab[tipo].setdefault(testo, len(tab[tipo]) + 1)
    facce = {}
    for f in a.F:
        if f.campione: continue
        c = []
        for k, i in enumerate(f.v):
            p = " ".join(num(x, 2) for x in a.V[i])
            if f.tinta: p += " " + " ".join(num(x, 2) for x in f.tinta[k])
            c.append("/".join(str(idx(t, s)) for t, s in (("v", p), ("vt", " ".join(num(x, 4) for x in f.uv[k])), ("vn", " ".join(num(x, 2) for x in f.normale[k])))))
        facce.setdefault(f.mat if f.fisso else a.atlante, []).append("f " + " ".join(c))
    for t in tab: righe += [f"{t} {s}" for s in tab[t]]
    for m, l in facce.items(): righe += [f"usemtl {m}"] + l
    with open(os.path.join(FUORI, a.nome + ".obj"), "w") as o: o.write("\n".join(righe) + "\n")


materiali.DISEGNI.update(json.load(open(os.path.join(TMP, "disegni.json"))))
tutti = carica()
for atl in sorted({a.atlante for a in tutti}):
    gruppo = [a for a in tutti if a.atlante == atl]
    print("==", atl, len(gruppo))
    srotola(gruppo)
    for a in gruppo: scrivi(a)
    if not SOLO_OBJ: cuoci(atl, gruppo)
