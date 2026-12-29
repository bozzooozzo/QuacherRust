"""Materiali procedurali: ogni superficie produce colore, ruvidita', metallo, bordi consumati, graffi e sporco."""
import bpy

# colore, ruvidita', metallo, bordo (colore, ruvidita', metallo, quantita'), rilievo (tipo, forza), graffi, sporco
M = {
    "acciaio":   ((.055, .058, .065), .40, .85, ((.42, .42, .43), .30, 1, .9), ("fine", .10), .55, .35),
    "brunito":   ((.034, .035, .040), .32, .85, ((.34, .34, .36), .28, 1, .8), ("fine", .06), .5, .30),
    "cromo":     ((.42, .42, .44), .24, 1, ((.6, .6, .6), .2, 1, .5), ("spazzolato", .12), .6, .5),
    "alluminio": ((.33, .34, .35), .42, .95, ((.6, .6, .6), .3, 1, .8), ("spazzolato", .15), .5, .5),
    "anodizzato": ((.035, .036, .040), .50, .55, ((.36, .36, .37), .35, 1, .85), ("fine", .14), .45, .4),
    "polimero":  ((.024, .025, .027), .62, 0, ((.075, .075, .08), .5, 0, .8), ("grana", .35), .4, .55),
    "polimero_sabbia": ((.23, .175, .11), .62, 0, ((.36, .29, .2), .5, 0, .8), ("grana", .3), .4, .8),
    "polimero_verde": ((.055, .068, .036), .6, 0, ((.13, .15, .09), .5, 0, .8), ("grana", .3), .4, .8),
    "polimero_bianco": ((.52, .51, .47), .5, 0, ((.62, .61, .58), .45, 0, .5), ("grana", .15), .5, .9),
    "gomma":     ((.017, .017, .018), .82, 0, ((.05, .05, .05), .7, 0, .5), ("puntini", .6), .1, .7),
    "noce":      ((.115, .043, .016), .42, 0, ((.24, .115, .05), .55, 0, .7), ("legno", .25), .35, .7),
    "noce_scuro": ((.062, .024, .011), .38, 0, ((.17, .08, .038), .55, 0, .7), ("legno", .22), .35, .7),
    "laminato":  ((.10, .070, .042), .46, 0, ((.2, .15, .1), .55, 0, .6), ("legno", .2), .3, .6),
    "frassino":  ((.33, .19, .088), .55, 0, ((.42, .28, .15), .6, 0, .6), ("legno", .35), .5, 1.0),
    "verde":     ((.050, .062, .034), .55, .1, ((.32, .32, .31), .36, 1, .9), ("grana", .2), .6, .8),
    "giallo":    ((.40, .205, .020), .48, .0, ((.32, .31, .3), .36, 1, .9), ("grana", .15), .6, 1.0),
    "rosso":     ((.22, .018, .012), .48, .0, ((.32, .31, .3), .36, 1, .8), ("grana", .15), .55, .9),
    "arancio":   ((.48, .115, .015), .5, .0, ((.32, .31, .3), .36, 1, .7), ("grana", .15), .5, .9),
    "bianco":    ((.55, .54, .50), .5, 0, ((.5, .49, .46), .5, 0, .4), ("grana", .1), .5, .9),
    "ottone":    ((.50, .29, .085), .28, 1, ((.65, .42, .15), .22, 1, .6), ("fine", .06), .4, .7),
    "rame":      ((.48, .17, .075), .32, 1, ((.62, .28, .14), .25, 1, .6), ("fine", .08), .3, .8),
    "ceramica":  ((.46, .43, .37), .22, 0, ((.6, .58, .53), .3, 0, .3), ("fine", .03), .2, .9),
    "vetro":     ((.012, .020, .030), .06, .3, ((.05, .06, .07), .1, .3, .1), ("fine", .0), .1, .1),
    "nero":      ((.004, .004, .004), .9, 0, ((.004, .004, .004), .9, 0, 0), ("fine", .0), 0, 0),
    "luce_blu":  ((.10, .42, .85), .3, 0, ((.4, .7, .9), .3, 0, .2), ("fine", .0), 0, 0),
    "luce_viola": ((.26, .07, .66), .3, 0, ((.7, .5, .9), .3, 0, .2), ("fine", .0), 0, 0),
    "luce_verde": ((.10, .6, .16), .3, 0, ((.1, .6, .16), .3, 0, 0), ("fine", .0), 0, 0),
    "tessuto":   ((.050, .052, .046), .92, 0, ((.10, .10, .09), .9, 0, .4), ("trama", .7), .0, .7),
    "tessuto_manica": ((.095, .088, .062), .95, 0, ((.15, .14, .10), .95, 0, .3), ("trama", .6), .0, .6),
    "pelle":     ((.030, .028, .026), .55, 0, ((.09, .08, .07), .5, 0, .6), ("cuoio", .5), .25, .5),
    "cordura":   ((.085, .080, .052), .9, 0, ((.16, .15, .11), .9, 0, .5), ("trama", .9), .0, .8),
    "carta":     ((.55, .10, .05), .6, 0, ((.6, .3, .2), .6, 0, .4), ("fine", .1), .3, .5),
}


class Nodi:
    def __init__(self, mat):
        mat.use_nodes = True
        self.t = mat.node_tree
        self.t.nodes.clear()

    def n(self, tipo, **k):
        nodo = self.t.nodes.new(tipo)
        for a, v in k.items():
            setattr(nodo, a, v)
        return nodo

    def metti(self, presa, v):
        if isinstance(v, bpy.types.NodeSocket):
            self.t.links.new(v, presa)
        elif isinstance(v, (tuple, list)):
            presa.default_value = (*v, 1) if len(v) == 3 and len(presa.default_value) == 4 else v
        else:
            presa.default_value = v

    def mat(self, op, a, b=0.0, c=0.0, blocca=True):
        m = self.n("ShaderNodeMath", operation=op, use_clamp=blocca)
        for i, v in enumerate((a, b, c)):
            self.metti(m.inputs[i], v)
        return m.outputs[0]

    def mix(self, f, a, b, modo='MIX'):
        m = self.n("ShaderNodeMixRGB", blend_type=modo)
        for i, v in enumerate((f, a, b)):
            self.metti(m.inputs[i], v)
        return m.outputs[0]

    def rumore(self, coord, scala, dettaglio=4, stira=None, tipo="ShaderNodeTexNoise"):
        if stira:
            mp = self.n("ShaderNodeMapping")
            self.metti(mp.inputs[0], coord)
            mp.inputs['Scale'].default_value = stira
            coord = mp.outputs[0]
        r = self.n(tipo)
        self.metti(r.inputs['Vector'], coord)
        r.inputs['Scale'].default_value = scala
        if 'Detail' in r.inputs:
            r.inputs['Detail'].default_value = dettaglio
        return r.outputs[0]

    def soglia(self, v, a, b):
        m = self.n("ShaderNodeMapRange", clamp=True)
        for i, x in enumerate((v, a, b)):
            self.metti(m.inputs[i], x)
        return m.outputs[0]


def costruisci(mat, scritte=(), usura=1.0, raggio=0.07):
    """Riempie `mat` e restituisce le prese (colore, orm, normale) per la cottura.
    scritte: (immagine, lato -1/1, z, y, larghezza cm, altezza cm, colore, solo_su)."""
    nome = mat.name.split(".")[0]
    col, ruv, met, (bc, br, bm_, bq), (rilievo, forza), graffi, sporco = M[nome]
    N = Nodi(mat)
    co = N.n("ShaderNodeTexCoord").outputs['Object']
    geo = N.n("ShaderNodeNewGeometry")
    grande = N.rumore(co, .22, 3)
    medio = N.rumore(co, 1.1, 5)
    fine = N.rumore(co, 9, 3)

    def ao(dist, dentro=False):
        a = N.n("ShaderNodeAmbientOcclusion", inside=dentro, samples=6)
        a.inputs['Distance'].default_value = dist
        return a.outputs['AO']
    luce = ao(7)
    stretto = ao(1.1)
    bordo = N.mat('SUBTRACT', 1, ao(.15, True))
    # bordi: netti dove si tocca l'arma, spezzati dal rumore
    zona = N.soglia(grande, .38, .62)
    b = N.mat('MULTIPLY', bordo, N.mat('ADD', N.mat('MULTIPLY', medio, 1.5), N.mat('MULTIPLY', zona, .8), blocca=False), blocca=False)
    b = N.mat('MULTIPLY', N.soglia(b, .42, .66), bq * usura)
    # graffi: rumore molto stirato in due direzioni
    g = 0.0
    if graffi:
        g1 = N.soglia(N.rumore(co, 1.0, 2, (7, .35, 5)), .665, .70)
        g2 = N.soglia(N.rumore(co, 1.0, 2, (5, 1.2, 9)), .69, .72)
        g = N.mat('MULTIPLY', N.mat('MULTIPLY', N.mat('MAXIMUM', g1, g2), N.soglia(medio, .42, .6)), graffi * .7 * usura)
    cava = N.mat('MULTIPLY', N.mat('SUBTRACT', 1, N.soglia(stretto, .25, .85)), sporco)
    velo = N.mat('MULTIPLY', N.soglia(medio, .48, .72), sporco * .18)

    base = N.mix(N.soglia(grande, .3, .7), [c * .82 for c in col], [min(c * 1.16, 1) for c in col])
    alto = None
    if rilievo == "legno":
        onda = N.rumore(co, 1.0, 6, (2.2, .10, 2.2))
        vena = N.rumore(co, 3.2, 4, (3.0, .12, 3.0))
        if nome == "laminato":  # strati incollati
            w = N.n("ShaderNodeTexWave", bands_direction='X', wave_profile='SAW')
            N.metti(w.inputs[0], co)
            w.inputs['Scale'].default_value, w.inputs['Distortion'].default_value, w.inputs['Detail Scale'].default_value = .55, .5, .3
            base = N.mix(N.soglia(w.outputs[1], .45, .55), base, [c * k for c, k in zip(col, (.42, .46, .55))])
        base = N.mix(N.soglia(onda, .35, .65), N.mix(1, base, (.55, .5, .46), 'MULTIPLY'), base)
        base = N.mix(N.mat('MULTIPLY', N.soglia(vena, .55, .72), .55), base, [c * .32 for c in col])
        alto = N.mat('SUBTRACT', 1, N.soglia(vena, .52, .75))
    elif rilievo in ("grana", "fine"):
        alto = N.rumore(co, 26 if rilievo == "grana" else 40, 2)
    elif rilievo == "spazzolato":
        alto = N.rumore(co, 6, 3, (6, .25, 6))
    elif rilievo == "puntini":
        v = N.n("ShaderNodeTexVoronoi", feature='F1')
        N.metti(v.inputs[0], co)
        v.inputs['Scale'].default_value = 5.5
        v.inputs['Randomness'].default_value = .15
        alto = N.mat('SUBTRACT', 1, N.soglia(v.outputs[0], .2, .48))
    elif rilievo == "cuoio":
        v = N.n("ShaderNodeTexVoronoi", feature='DISTANCE_TO_EDGE')
        N.metti(v.inputs[0], co)
        v.inputs['Scale'].default_value = 5
        alto = N.soglia(v.outputs[0], 0, .1)
    elif rilievo == "trama":
        t = []
        for d in ('X', 'Z', 'Y'):
            w = N.n("ShaderNodeTexWave", bands_direction=d)
            N.metti(w.inputs[0], co)
            w.inputs['Scale'].default_value = 2.1
            t.append(w.outputs[1])
        alto = N.mat('MULTIPLY', N.mat('ADD', N.mat('ADD', *t[:2], blocca=False), t[2], blocca=False), .33)
        base = N.mix(alto, N.mix(1, base, (.72, .72, .72), 'MULTIPLY'), base)

    c = N.mix(cava, base, [x * .25 + y for x, y in zip(col, (.010, .008, .005))])
    c = N.mix(velo, c, (.075, .064, .048) if met < .5 else (.05, .043, .035))
    c = N.mix(g, c, [min(x * .8 + y * .35, 1) for x, y in zip(col, bc)])
    c = N.mix(b, c, bc)
    r = N.mat('ADD', ruv - .09, N.mat('MULTIPLY', medio, .18))
    r = N.mix(cava, r, (.85, .85, .85))
    r = N.mix(velo, r, (.8, .8, .8))
    r = N.mix(b, r, (br,) * 3)
    r = N.mix(g, r, (br + .08,) * 3)
    m = N.mix(b, (met,) * 3, (bm_,) * 3)
    m = N.mix(N.mat('ADD', cava, velo), m, (met * .35,) * 3)

    sep = N.n("ShaderNodeSeparateXYZ")
    N.metti(sep.inputs[0], co)
    norm = N.n("ShaderNodeSeparateXYZ")
    N.metti(norm.inputs[0], geo.outputs['True Normal'])
    for img, lato, z, y, w, h, colore, solo in scritte:
        if solo and nome not in solo:
            continue
        # x blender = -x arma, y blender = -z arma, z blender = y arma. lato 0 = dall'alto.
        verso = 1 if lato > 0 else -1
        u = N.mat('ADD', N.mat('MULTIPLY', N.mat('ADD', sep.outputs[1], z, blocca=False), -verso / w, blocca=False), .5, blocca=False)
        if lato:
            v = N.mat('ADD', N.mat('MULTIPLY', N.mat('SUBTRACT', sep.outputs[2], y, blocca=False), 1 / h, blocca=False), .5, blocca=False)
        else:
            v = N.mat('ADD', N.mat('MULTIPLY', N.mat('ADD', sep.outputs[0], y, blocca=False), 1 / h, blocca=False), .5, blocca=False)
        cx = N.n("ShaderNodeCombineXYZ")
        N.metti(cx.inputs[0], u)
        N.metti(cx.inputs[1], v)
        t = N.n("ShaderNodeTexImage", extension='CLIP')
        t.image = bpy.data.images.load(img, check_existing=True)
        N.metti(t.inputs[0], cx.outputs[0])
        faccia = N.soglia(N.mat('MULTIPLY', norm.outputs[0], -lato, blocca=False) if lato else norm.outputs[2], .7, .8)
        a = N.mat('MULTIPLY', N.mat('MULTIPLY', t.outputs['Alpha'], faccia), N.mat('SUBTRACT', 1, N.mat('MULTIPLY', N.soglia(medio, .55, .68), .75)))
        a = N.mat('MULTIPLY', a, N.mat('SUBTRACT', 1, b))
        c = N.mix(a, c, t.outputs['Color'] if colore is None else colore)
        m = N.mix(a, m, (0, 0, 0))
        r = N.mix(a, r, (.55,) * 3)

    # un po' di occlusione anche nel colore: il gioco non ha ombre proprie sull'arma
    c = N.mix(1, c, N.mix(luce, (.42, .42, .42), (1, 1, 1)), 'MULTIPLY')
    orm = N.n("ShaderNodeCombineColor")
    for i, v in enumerate((luce, r, m)):
        N.metti(orm.inputs[i], v)
    smusso = N.n("ShaderNodeBevel", samples=6)
    smusso.inputs['Radius'].default_value = raggio
    bump = N.n("ShaderNodeBump")
    bump.inputs['Strength'].default_value = forza
    bump.inputs['Distance'].default_value = .03
    N.metti(bump.inputs['Height'], alto if alto is not None else 0.0)
    N.metti(bump.inputs['Normal'], smusso.outputs[0])
    uscita = N.n("ShaderNodeOutputMaterial")
    em = N.n("ShaderNodeEmission")
    pr = N.n("ShaderNodeBsdfPrincipled")
    N.metti(pr.inputs['Base Color'], c)
    N.metti(pr.inputs['Roughness'], r)
    N.metti(pr.inputs['Metallic'], m)
    N.metti(pr.inputs['Normal'], bump.outputs[0])
    if nome.startswith("luce"):
        N.metti(pr.inputs['Emission Color'], col)
        pr.inputs['Emission Strength'].default_value = 2.5

    def passo(p):
        if p == 'a':
            N.metti(em.inputs[0], c)
        elif p == 'orm':
            N.metti(em.inputs[0], orm.outputs[0])
        N.t.links.new((pr if p in ('n', 'vista') else em).outputs[0], uscita.inputs[0])
    return passo
