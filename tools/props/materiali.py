"""Materiali procedurali (nodi Cycles) da cuocere negli atlanti: usura sugli spigoli, sporco nelle cavita'.

Un materiale e' la stringa "tipo colore opzione=valore ..." usata nei modelli, ad esempio
"vernice 5a6b3c ruggine=.6 decal=cassonetto". Colori in sRGB esadecimale.
"""
import os

import bpy

DISEGNI = {}  # nome -> [(faccia, file, x0, y0, largh, alt)], riempito da disegni.py


def lin(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return (*[x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in c], 1)


class Nodi:
    def __init__(self, tree):
        self.t, self.cache = tree, {}

    def n(self, tipo, uscita=0, ingressi=None, **prop):
        x = self.t.nodes.new("ShaderNode" + tipo)
        for k, v in prop.items(): setattr(x, k, v)
        for k, v in (ingressi or {}).items():
            s = x.inputs[k]
            if isinstance(v, bpy.types.NodeSocket): self.t.links.new(v, s)
            elif v is not None: s.default_value = v
        return x.outputs[uscita]

    def m(self, op, a, b=None, clamp=False):
        return self.n("Math", 0, {0: a, 1: b}, operation=op, use_clamp=clamp)

    def add(self, *x):
        r = x[0]
        for y in x[1:]: r = self.m("ADD", r, y)
        return r

    def mul(self, *x):
        r = x[0]
        for y in x[1:]: r = self.m("MULTIPLY", r, y)
        return r

    def soglia(self, v, a, b, c=0.0, d=1.0):
        """Passaggio morbido: v da a a b diventa da c a d."""
        return self.n("MapRange", 0, {0: v, 1: a, 2: b, 3: c, 4: d}, interpolation_type="SMOOTHSTEP")

    def mix(self, f, a, b, modo="MIX"):
        x = self.t.nodes.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", modo
        for i, v in ((0, f), (6, a), (7, b)):
            if isinstance(v, str): v = lin(v)
            if isinstance(v, bpy.types.NodeSocket): self.t.links.new(v, x.inputs[i])
            else: x.inputs[i].default_value = v
        return x.outputs[2]

    def lerp(self, f, a, b): return self.add(self.mul(self.m("SUBTRACT", 1.0, f), a), self.mul(f, b))

    # -- coordinate e maschere comuni
    @property
    def ogg(self):
        if "ogg" not in self.cache: self.cache["ogg"] = self.n("TexCoord", "Object")  # x, -z, y del gioco
        return self.cache["ogg"]

    @property
    def rnd(self):
        if "rnd" not in self.cache: self.cache["rnd"] = self.n("Attribute", "Fac", attribute_name="rnd")
        return self.cache["rnd"]

    @property
    def loc(self):
        if "loc" not in self.cache:
            v = self.n("Attribute", "Vector", attribute_name="loc")
            self.cache["loc"] = self.n("VectorMath", 0, {0: v, 1: self.n("CombineXYZ", 0, {0: self.mul(self.rnd, 731.0), 1: self.mul(self.rnd, 97.0), 2: self.mul(self.rnd, 53.0)})}, operation="ADD")
        return self.cache["loc"]

    def scala(self, v, s): return self.n("Mapping", 0, {"Vector": v, "Scale": s if isinstance(s, tuple) else (s, s, s)})

    def rumore(self, v, s, dett=4.0, ruvido=.55, dist=0.0):
        return self.n("TexNoise", "Fac", {"Vector": self.scala(v, s), "Scale": 1.0, "Detail": dett, "Roughness": ruvido, "Distortion": dist})

    def ao(self, dist, dentro=False, camp=6):
        k = ("ao", dist, dentro)
        if k not in self.cache: self.cache[k] = self.n("AmbientOcclusion", "AO", {"Distance": dist}, inside=dentro, samples=camp, only_local=dentro)
        return self.cache[k]

    def spigolo(self, dist=1.2):
        """1 sugli spigoli vivi, 0 in mezzo alle facce."""
        return self.soglia(self.ao(dist, True), .98, .45)

    @property
    def cavo(self):
        if "cavo" not in self.cache: self.cache["cavo"] = self.soglia(self.ao(9.0), .95, .25)
        return self.cache["cavo"]

    @property
    def quota(self):
        if "quota" not in self.cache: self.cache["quota"] = self.n("SeparateXYZ", 2, {0: self.ogg})
        return self.cache["quota"]


def _sporco(k, forza, terra=9.0):
    """Polvere e colature: cavita', base dell'oggetto, strisce verticali."""
    strisce = k.soglia(k.rumore(k.ogg, (.55, .55, .035), 5, .6), .5, .78)
    macchie = k.soglia(k.rumore(k.ogg, .09, 6, .65), .42, .72)
    base = k.mul(k.soglia(k.quota, terra, 0.0), k.soglia(k.rumore(k.ogg, .5, 5), .25, .6))
    s = k.add(k.mul(k.cavo, .75), k.mul(strisce, .32), k.mul(macchie, .28), k.mul(base, .6))
    return k.m("MULTIPLY", s, forza, clamp=True)


def vernice(k, colore="808080", usura=.5, ruggine=.5, sporco=.6, lucido=.42, sotto="6f706e", spig=1.1, scheggia=.7, liscio=0.0):
    """Lamiera verniciata: schegge sugli spigoli, ruggine che cola, sporco."""
    n = k.rumore(k.ogg, scheggia, 8, .68)
    grande = k.rumore(k.ogg, .06, 3)
    m = k.add(k.mul(k.spigolo(spig), .62), k.mul(k.add(n, -.5), 1.5), k.mul(k.add(grande, -.5), .8))
    scheg = k.mul(k.soglia(m, 1.12 - usura * .9, 1.2 - usura * .9), min(1, usura * 6))
    alone = k.soglia(m, .72 - usura * .5, 1.25 - usura * .75)
    col = k.mix(k.soglia(k.rumore(k.ogg, .05, 5), .3, .7), _luce(colore, .82), _luce(colore, 1.12))
    col = k.mix(k.mul(k.soglia(k.rumore(k.ogg, 2.2, 4, .7), .55, .75), .22), col, _luce(colore, 1.45))
    r1 = k.rumore(k.ogg, 1.3, 7, .7)
    rug = k.mix(k.soglia(r1, .3, .7), "3a2115", "8a4b22")
    col = k.mix(k.mul(alone, ruggine * .55), col, "7a4a28")
    nudo = k.mix(k.soglia(k.add(r1, ruggine - .5), .4, .55), sotto, rug)
    col = k.mix(scheg, col, nudo)
    sp = _sporco(k, sporco)
    col = k.mix(k.mul(sp, .75), col, k.mix(k.rumore(k.ogg, .3, 3), "2b2620", "5e5342"))
    ruv = k.lerp(sp, k.lerp(k.rumore(k.ogg, .8, 4), lucido - .08, lucido + .12), .85)
    ruv = k.lerp(scheg, ruv, .62)
    met = k.mul(scheg, k.soglia(k.add(r1, ruggine - .5), .55, .4), .9)
    alt = k.add(k.mul(scheg, -.10), k.mul(k.rumore(k.ogg, .25, 3), .12 * (1 - liscio)), k.mul(k.rumore(k.ogg, 3.0, 2), .012))
    return col, ruv, met, alt


def _luce(h, f):
    return "".join("%02x" % min(255, int(int(h[i:i + 2], 16) * f)) for i in (0, 2, 4))


def ruggine(k, colore="7a4526", sporco=.5, resti="", quanto=.35):
    n, g = k.rumore(k.ogg, .35, 9, .7), k.rumore(k.ogg, 2.0, 6, .7)
    col = k.mix(k.soglia(n, .3, .7), _luce(colore, .45), colore)
    col = k.mix(k.mul(k.soglia(g, .5, .75), .6), col, "a8683a")
    alt = k.add(k.mul(n, .35), k.mul(g, .12))
    if resti:
        r = k.soglia(k.add(k.rumore(k.ogg, .16, 9, .66), k.mul(k.spigolo(1.5), -.12)), .62 - quanto * .35, .64 - quanto * .35)
        col, alt = k.mix(r, col, k.mix(k.soglia(g, .3, .8), _luce(resti, .7), resti)), k.add(alt, k.mul(r, .16))
    col = k.mix(_sporco(k, sporco), col, "2a1d15")
    return col, k.lerp(g, .72, .95), k.mul(k.soglia(k.spigolo(1.0), .5, 1), .3), alt


def acciaio(k, colore="8d9094", ruv=.38, sporco=.4, zinco=0.0, verso=0):
    """Metallo nudo: satinato lungo `loc`, oppure zincato a fiori."""
    f = k.rumore(k.loc, (.03, 1.6, 1.6), 5, .6)
    col = k.mix(f, _luce(colore, .85), _luce(colore, 1.12))
    r = k.lerp(f, ruv - .07, ruv + .1)
    if zinco:
        v = k.n("TexVoronoi", "Color", {"Vector": k.scala(k.ogg, 1.0), "Scale": .9})
        fiori = k.n("SeparateXYZ", 0, {0: v})
        col = k.mix(k.mul(fiori, zinco), col, _luce(colore, .72)); r = k.add(r, k.mul(fiori, zinco * .15))
    col = k.mix(k.mul(k.spigolo(.8), .5), col, _luce(colore, 1.35))
    sp = _sporco(k, sporco)
    col = k.mix(k.mul(sp, .7), col, "3a332a")
    return col, k.lerp(sp, r, .8), k.lerp(sp, .95, .25), k.mul(k.rumore(k.ogg, .2, 3), .1)


def legno(k, colore="9a7448", vernice="", usura=.5, sporco=.6, lucido=.72, vena=1.0, grigio=.35):
    v = k.loc
    storto = k.rumore(v, (.03, .12, .12), 3)
    fib = k.rumore(v, (.035, 2.6, 2.6), 7, .62, .4)
    v2 = k.n("SeparateXYZ", 1, {0: v})
    anelli = k.m("SINE", k.add(k.mul(v2, 1.7 * vena), k.mul(storto, 26.0)))
    anelli = k.soglia(anelli, -1.0, 1.0)
    tono = k.lerp(k.rnd, .78, 1.16)
    col = k.mix(k.add(k.mul(anelli, .45), k.mul(fib, .55)), _luce(colore, .62), _luce(colore, 1.2))
    col = k.mix(1.0, col, k.n("CombineXYZ", 0, {0: tono, 1: tono, 2: tono}), "MULTIPLY")
    col = k.mix(k.mul(k.soglia(k.rumore(k.ogg, .08, 6), .4, .7), grigio), col, "8b8478")
    crepe = k.soglia(fib, .36, .29)
    col = k.mix(k.mul(crepe, .7), col, "2a1c10")
    alt, ruv = k.add(k.mul(fib, .16), k.mul(crepe, -.18)), k.lerp(fib, lucido - .1, lucido + .1)
    if vernice:
        n = k.rumore(v, (.16, .9, .9), 8, .68)
        m = k.add(k.mul(k.spigolo(1.0), .55), k.mul(k.add(n, -.5), 1.7))
        via = k.mul(k.soglia(m, 1.1 - usura * .95, 1.2 - usura * .95), min(1, usura * 6))
        vn = k.mix(k.soglia(k.rumore(k.ogg, .12, 5), .3, .7), _luce(vernice, .84), _luce(vernice, 1.1))
        vn = k.mix(k.mul(k.soglia(fib, .5, .3), .3), vn, _luce(vernice, .6))
        col, ruv = k.mix(via, vn, k.mix(.45, col, _luce(colore, .8))), k.lerp(via, .5, .85)
        alt = k.add(k.mul(alt, k.lerp(via, .4, 1.0)), k.mul(via, -.12))
    else: col = k.mix(k.mul(k.spigolo(1.0), .4), col, _luce(colore, 1.35))
    sp = _sporco(k, sporco)
    return k.mix(k.mul(sp, .75), col, "33271b"), k.lerp(sp, ruv, .92), 0.0, alt


def plastica(k, colore="2f3a34", ruv=.5, sporco=.5, grana=.03):
    col = k.mix(k.soglia(k.rumore(k.ogg, .07, 6), .3, .7), _luce(colore, .85), _luce(colore, 1.15))
    graffi = k.soglia(k.rumore(k.ogg, (.12, 2.6, 2.6), 6, .7), .62, .7)
    col = k.mix(k.add(k.mul(k.spigolo(1.0), .35), k.mul(graffi, .18)), col, _luce(colore, 1.9))
    sp = _sporco(k, sporco)
    return k.mix(k.mul(sp, .6), col, "6a5f4e"), k.lerp(sp, k.lerp(graffi, ruv, ruv + .15), .88), 0.0, k.add(k.mul(k.rumore(k.ogg, 4.0, 2), grana), k.mul(graffi, -.03))


def gomma(k, colore="1c1c1d", sporco=.6): return plastica(k, colore, .8, sporco, .05)


def stoffa(k, colore="6d6f5c", trama=2.4, pieghe=1.0, sporco=.5, colore2="", passo=16.0, asse="X"):
    p = k.n("SeparateXYZ", "XYZ".index(asse), {0: k.ogg})
    base = colore
    if colore2:
        riga = k.soglia(k.m("SINE", k.mul(p, 6.2832 / passo)), -.06, .06)
        base = k.mix(riga, colore, colore2)
    c = k.mix(k.mul(k.soglia(k.rumore(k.ogg, .1, 6), .3, .75), .35), base, "a89c84" if colore2 else _luce(colore, .72))
    xyz = [k.n("SeparateXYZ", i, {0: k.loc}) for i in range(3)]
    tela = k.m("MAXIMUM", k.m("SINE", k.mul(k.add(xyz[0], xyz[2]), trama * 3.14)), k.m("SINE", k.mul(k.add(xyz[1], xyz[2]), trama * 3.14)))
    c = k.mix(k.mul(k.soglia(tela, .8, -.2), .16), c, "17150f")
    pi_ = k.rumore(k.ogg, (.16, .16, .08), 4, .55, 1.2)
    sp = _sporco(k, sporco)
    return k.mix(k.mul(sp, .65), c, "3b3326"), .93, 0.0, k.add(k.mul(tela, .03), k.mul(pi_, 1.3 * pieghe))


def pelle(k, colore="4a3527", sporco=.4):
    v = k.n("TexVoronoi", "Distance", {"Vector": k.scala(k.ogg, 1.6), "Scale": 1.0})
    pieghe = k.rumore(k.ogg, (.14, .14, .2), 5, .55, 1.5)
    c = k.mix(k.soglia(pieghe, .3, .7), _luce(colore, .88), _luce(colore, 1.08))
    c = k.mix(k.add(k.mul(k.spigolo(2.0), .4), k.mul(k.soglia(k.rumore(k.ogg, .8, 7, .7), .6, .7), .3)), c, _luce(colore, 1.7))
    sp = _sporco(k, sporco)
    return k.mix(k.mul(sp, .5), c, "1d1712"), k.lerp(pieghe, .42, .62), 0.0, k.add(k.mul(v, -.05), k.mul(pieghe, .7))


def pietra(k, colore="b3a283", grana=1.0, sporco=.7, conci=0.0, vena=""):
    """Cemento, pietra, terracotta. conci = altezza dei filari (0 = monolitico)."""
    n, g = k.rumore(k.ogg, .07, 8, .62), k.rumore(k.ogg, .9, 7, .7)
    c = k.mix(k.soglia(n, .3, .7), _luce(colore, .8), _luce(colore, 1.12))
    c = k.mix(k.mul(k.soglia(g, .5, .72), .35), c, _luce(colore, .62))
    buchi = k.soglia(k.rumore(k.ogg, .55, 5, .6), .36, .3)
    c = k.mix(k.mul(buchi, .6 * grana), c, _luce(colore, .45))
    m = k.add(k.mul(k.spigolo(1.6), .6), k.mul(k.add(g, -.5), 1.6))
    rotto = k.soglia(m, .5, .72)
    c = k.mix(k.mul(rotto, .5), c, _luce(colore, 1.28))
    alt = k.add(k.mul(g, .22 * grana), k.mul(buchi, -.3 * grana), k.mul(rotto, -.5), k.mul(n, .5 * grana))
    if vena:
        ve = k.soglia(k.m("ABSOLUTE", k.add(k.rumore(k.ogg, .06, 7, .6, 1.4), -.5)), .035, .0)
        c = k.mix(k.mul(ve, .6), c, vena)
    if conci:
        q = k.m("FRACT", k.m("DIVIDE", k.quota, conci))
        giunto = k.soglia(k.m("ABSOLUTE", k.add(q, -.5)), .5 - .7 / conci, .5 - .25 / conci)
        c, alt = k.mix(k.mul(giunto, .65), c, _luce(colore, .4)), k.add(alt, k.mul(giunto, -.7))
    sp = _sporco(k, sporco, 14.0)
    return k.mix(k.mul(sp, .6), c, "3c352a"), k.lerp(g, .78, .96), 0.0, alt


def vetro(k, colore="10161a", sporco=.5):
    sp = k.add(k.mul(k.cavo, .5), k.mul(k.soglia(k.rumore(k.ogg, .12, 7, .7), .45, .8), .35), k.mul(k.soglia(k.rumore(k.ogg, (.4, .4, .03), 5), .55, .8), .25))
    sp = k.m("MULTIPLY", sp, sporco, clamp=True)
    c = k.mix(k.soglia(k.rumore(k.ogg, .035, 2), .35, .65), _luce(colore, .6), _luce(colore, 1.7))
    return k.mix(sp, c, "77705f"), k.lerp(sp, .08, .6), 0.0, 0.0


def ceramica(k, colore="e6e4dc", sporco=.35):
    sp = _sporco(k, sporco)
    return k.mix(k.mul(sp, .6), colore, "7a6648"), k.lerp(sp, .14, .6), 0.0, 0.0


def corteccia(k, colore="5d4a38", passo=1.0, sporco=.3, anelli=0.0):
    s = k.scala(k.ogg, (.75 * passo, .75 * passo, .12 * passo))
    v = k.n("TexVoronoi", "Distance", {"Vector": s, "Scale": .8}, feature="DISTANCE_TO_EDGE")
    n = k.rumore(k.ogg, (.6, .6, .12), 7, .65, .5)
    sol = k.soglia(k.add(v, k.mul(k.add(n, -.5), .3)), .16, .0)
    if anelli:  # palma: cicatrici delle foglie
        q = k.m("FRACT", k.add(k.mul(k.quota, 1 / anelli), k.mul(k.rumore(k.ogg, .1, 2), .8)))
        sol = k.soglia(q, .75, .98)
    c = k.mix(n, _luce(colore, .65), _luce(colore, 1.35))
    c = k.mix(k.mul(sol, .8), c, _luce(colore, .3))
    c = k.mix(k.mul(k.soglia(k.rumore(k.ogg, .07, 5), .55, .7), .35), c, "6e7355")
    return k.mix(k.mul(k.cavo, .7), c, "17120c"), .94, 0.0, k.add(k.mul(sol, -1.1), k.mul(n, .5))


def terra(k, colore="3b2a1c"):
    n = k.rumore(k.ogg, 1.1, 8, .7)
    return k.mix(n, _luce(colore, .4), _luce(colore, 1.5)), .97, 0.0, k.mul(n, 1.0)


def cartone(k, colore="a5835a", sporco=.4):
    n = k.rumore(k.ogg, .2, 6)
    c = k.mix(n, _luce(colore, .85), _luce(colore, 1.1))
    c = k.mix(k.mul(k.spigolo(1.0), .4), c, _luce(colore, 1.3))
    return k.mix(k.mul(_sporco(k, sporco), .6), c, "4a3823"), .9, 0.0, k.add(k.mul(n, .3), k.mul(k.m("SINE", k.mul(k.n("SeparateXYZ", 0, {0: k.loc}), 5.0)), .01))


def tinta(k, colore="ffffff", ruv=.5, met=0.0, sporco=.3):
    """Colore quasi unito: lampade, plastiche piccole, frutta."""
    c = k.mix(k.rumore(k.ogg, .6, 3), _luce(colore, .85), _luce(colore, 1.12))
    return k.mix(k.mul(_sporco(k, sporco), .6), c, "2c261e"), ruv, met, k.mul(k.rumore(k.ogg, 1.0, 3), .05)


TIPI = {f.__name__: f for f in (vernice, ruggine, acciaio, legno, plastica, gomma, stoffa, pelle, pietra, vetro, ceramica, corteccia, terra, cartone, tinta)}
NORMALI = {"+z": (1, -1), "-z": (1, 1), "+x": (0, 1), "-x": (0, -1), "+y": (2, 1)}


def _disegno(k, nome, uscite, cartella):
    """Sovrappone le immagini proiettate (colore+alfa, altezza/ruvidita'/metallo)."""
    col, ruv, met, alt = uscite
    sep = [k.n("SeparateXYZ", i, {0: k.ogg}) for i in range(3)]
    norm = k.n("NewGeometry", "Normal")
    nn = [k.n("SeparateXYZ", i, {0: norm}) for i in range(3)]
    for faccia, file, x0, y0, w, h in DISEGNI[nome]:
        asse, segno = NORMALI[faccia]
        # coordinate Blender: x = x, y = -z, z = y del gioco
        oriz = {"+z": sep[0], "-z": k.mul(sep[0], -1.0), "+x": sep[1], "-x": k.mul(sep[1], -1.0), "+y": sep[0]}[faccia]
        vert = k.mul(sep[1], 1.0) if faccia == "+y" else sep[2]
        u, v = k.m("DIVIDE", k.add(oriz, -x0), w), k.m("DIVIDE", k.add(vert, -y0), h)
        uv = k.n("CombineXYZ", 0, {0: u, 1: v})
        def img(suff, dati):
            i = bpy.data.images.load(os.path.join(cartella, file + suff + ".png"), check_existing=True)
            if dati: i.colorspace_settings.name = "Non-Color"
            x = k.t.nodes.new("ShaderNodeTexImage"); x.image, x.extension = i, "CLIP"
            k.t.links.new(uv, x.inputs[0]); return x
        c, p = img("_c", False), img("_p", True)
        guarda = k.m("GREATER_THAN", k.mul(nn[asse], float(segno)), .35)
        a = k.mul(c.outputs[1], guarda)
        pp = [k.n("SeparateXYZ", i, {0: p.outputs[0]}) for i in range(3)]
        usa = k.mul(p.outputs[1], guarda)
        # il disegno resta sotto lo sporco: meta' della variazione del fondo passa
        velo = k.m("MULTIPLY", _sporco(k, .5), .55, clamp=True)
        col = k.mix(a, col, k.mix(velo, c.outputs[0], "3a3226"))
        ruv, met = k.lerp(a, ruv, k.lerp(velo, pp[1], .85)), k.lerp(a, met, pp[2])
        alt = k.add(alt, k.mul(usa, k.add(pp[0], -.5), 4.0))
    return col, ruv, met, alt


def crea(testo, cartella):
    """Materiale Blender per la stringa; la fase di cottura si sceglie con `fase`."""
    parole = testo.split()
    opz, pos = {}, []
    for w in parole[1:]:
        if "=" in w:
            a, b = w.split("=")
            try: opz[a] = float(b)
            except ValueError: opz[a] = b
        else: pos.append(w)
    if pos: opz["colore"] = pos[0]
    decal, tondo = opz.pop("decal", None), opz.pop("tondo", .55)
    m = bpy.data.materials.new(testo[:60]); m.use_nodes = True
    t = m.node_tree; t.nodes.clear()
    k = Nodi(t)
    usc = TIPI[parole[0]](k, **opz)
    if decal: usc = _disegno(k, decal, usc, cartella)
    col, ruv, met, alt = usc
    if isinstance(col, str): col = k.mix(0.0, col, col)
    smusso = k.n("Bevel", 0, {"Radius": tondo}, samples=6)
    nor = k.n("Bump", 0, {"Strength": 1.0, "Distance": 1.0, "Height": alt, "Normal": smusso}) if not isinstance(alt, float) else smusso
    ao = k.m("MULTIPLY", k.soglia(k.ao(26.0, camp=8), 0.0, .92), 1.0, clamp=True)
    # la vernice si scurisce un poco anche nel colore: gli angoli restano leggibili in piena ombra
    colore = k.mix(k.mul(k.m("SUBTRACT", 1.0, ao), .45), col, "0c0a08")
    orm = k.n("CombineXYZ", 0, {0: ao, 1: ruv, 2: met})
    em = {"a": k.n("Emission", 0, {0: colore}), "orm": k.n("Emission", 0, {0: orm})}
    em["n"] = k.n("BsdfDiffuse", 0, {"Normal": nor})
    m["quacher"] = True
    fine = t.nodes.new("ShaderNodeOutputMaterial")
    immagine = t.nodes.new("ShaderNodeTexImage"); immagine.name = "bersaglio"
    t.nodes.active = immagine
    def fase(quale, img):
        immagine.image = img
        t.links.new(em[quale], fine.inputs[0])
    return m, fase
