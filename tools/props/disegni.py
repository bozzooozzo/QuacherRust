"""Disegni piatti (linee delle porte, fanali, scritte, griglie) proiettati sui modelli durante la cottura,
piu' le texture con trasparenza: fogliame e rete."""
import json
import os
import random
import sys
from math import cos, pi, radians, sin

import numpy as np
from PIL import Image, ImageDraw, ImageFont

FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-Bold.ttf"
SS = 2


def rgb(h): return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


class Tavola:
    """Foglio in unita' di gioco (y in alto): strato colore+alfa e strato altezza/ruvidita'/metallo."""

    def __init__(self, nome, x0, y0, w, h, px=9):
        self.nome, self.x0, self.y0, self.w, self.h, self.k = nome, x0, y0, w, h, px * SS
        dim = (int(w * self.k), int(h * self.k))
        self.c, self.p = Image.new("RGBA", dim, (0, 0, 0, 0)), Image.new("RGBA", dim, (128, 128, 0, 0))
        self.dc, self.dp = ImageDraw.Draw(self.c), ImageDraw.Draw(self.p)

    def P(self, pts): return [((x - self.x0) * self.k, (self.y0 + self.h - y) * self.k) for x, y in pts]

    def poli(self, pts, col=None, ruv=.5, met=0.0, alt=0.0, alfa=1.0):
        """col None = cambia solo l'altezza. alt in unita' (-0.5..0.5)."""
        q = self.P(pts)
        if col: self.dc.polygon(q, fill=(*rgb(col), int(255 * alfa)))
        self.dp.polygon(q, fill=(int(127.5 + 255 * max(-.5, min(.5, alt / 4))), int(255 * ruv), int(255 * met), 255))

    def ret(self, x, y, w, h, col=None, r=0.0, **k):
        n = 5
        if r:
            pts = []
            for cx, cy, g in ((x + w - r, y + r, -90), (x + w - r, y + h - r, 0), (x + r, y + h - r, 90), (x + r, y + r, 180)):
                pts += [(cx + r * cos(radians(g + 90 * i / n)), cy + r * sin(radians(g + 90 * i / n))) for i in range(n + 1)]
        else: pts = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
        self.poli(pts, col, **k)

    def cerchio(self, x, y, r, col=None, **k): self.poli([(x + r * cos(2 * pi * i / 48), y + r * sin(2 * pi * i / 48)) for i in range(48)], col, **k)

    def linea(self, pts, sp, col=None, ruv=.7, met=0.0, alt=0.0, alfa=1.0):
        q, w = self.P(pts), max(1, round(sp * self.k))
        if col: self.dc.line(q, fill=(*rgb(col), int(255 * alfa)), width=w, joint="curve")
        self.dp.line(q, fill=(int(127.5 + 255 * alt / 4), int(255 * ruv), int(255 * met), 255), width=w, joint="curve")

    def fessura(self, pts, sp=.45): self.linea(pts, sp, "0d0c0b", alt=-.5, alfa=.9)

    def testo(self, x, y, s, alt, col, alfa=.85, centro=True):
        f = ImageFont.truetype(FONT, int(alt * self.k * 1.35))
        q = self.P([(x, y)])[0]
        self.dc.text(q, s, font=f, fill=(*rgb(col), int(255 * alfa)), anchor="mm" if centro else "lm")

    def consuma(self, quanto=.35, scala=1.0, seme=1):
        """Toglie colore a macchie, come una vernice a stampo vecchia."""
        r = np.random.default_rng(seme)
        w, h = self.c.size
        t = np.zeros((h, w), np.float32)
        for o, a in ((26, .5), (9, .3), (3, .2)):
            o = max(1, int(o * scala * SS))
            g = Image.fromarray((r.random((h // o + 2, w // o + 2)) * 255).astype("uint8")).resize((w, h), Image.BICUBIC)
            t += np.asarray(g, np.float32) / 255 * a
        k = np.clip((t - quanto) / .05, 0, 1)
        a = np.asarray(self.c).copy(); a[..., 3] = (a[..., 3] * k).astype("uint8"); self.c = Image.fromarray(a); self.dc = ImageDraw.Draw(self.c)

    def salva(self, cartella):
        dim = (self.c.width // SS, self.c.height // SS)
        # i bordi trasparenti devono avere il colore giusto: media con alfa premoltiplicata
        a = np.asarray(self.c, np.float32); a = np.dstack([a[..., :3] * a[..., 3:] / 255, a[..., 3]])
        s = np.dstack([np.asarray(Image.fromarray(a[..., i]).resize(dim, Image.BOX)) for i in range(4)])
        s[..., :3] = s[..., :3] / np.maximum(s[..., 3:], 1) * 255
        Image.fromarray(np.clip(s, 0, 255).astype("uint8"), "RGBA").save(os.path.join(cartella, self.nome + "_c.png"))
        self.p.resize(dim, Image.BOX).save(os.path.join(cartella, self.nome + "_p.png"))


def genera(cartella, D, fuori):
    def su(nome, *facce):
        for f, t in facce:
            t.salva(cartella); D.setdefault(nome, []).append((f, t.nome, t.x0, t.y0, t.w, t.h))
    casse(su); veicoli(su); esterni(su); interni(su)
    fogliame(fuori); rete(fuori)


def casse(su):
    # assi della cassa: tre versioni, una per direzione
    r, facce = random.Random(2), []
    for f in ("+z", "-z", "+x", "-x", "+y"):
        t = Tavola("cassa" + f[1] + ("a" if f[0] == "+" else "b"), -21, 0 if f != "+y" else -21, 42, 44 if f != "+y" else 42)
        for i in range(6):
            x = -21 + 7 * i
            t.ret(x, t.y0, 7, 44, "1c1108" if r.random() < .5 else "d8b98a", alfa=r.uniform(.03, .2), ruv=.8, alt=r.uniform(-.12, .12))
            t.fessura([(x, t.y0), (x, t.y0 + 44)], .5)
            for y in (t.y0 + 2.5, t.y0 + 41): t.cerchio(x + 2, y, .28, "2b2622", ruv=.6, met=.6); t.cerchio(x + 5, y, .28, "2b2622", ruv=.6, met=.6)
        facce.append((f, t))
    su("cassa", *facce)
    t = Tavola("militare", -22, 0, 44, 24)
    t.testo(0, 12.6, "LOTTO 47-B", 2.6, "d6cfa8"); t.testo(0, 8.6, "N. 0318   KG 32", 1.7, "d6cfa8"); t.ret(-20.5, 5, 1.2, 9, "c9a53a", alfa=.8)
    t.consuma(.29)
    t.fessura([(-22, 9), (22, 9)], .25)
    u = Tavola("militare2", -22, -11, 44, 24); u.testo(0, 2, "47-B", 4.5, "d6cfa8"); u.consuma(.38, seme=4)
    su("militare", ("+z", t), ("-z", t), ("+y", u))
    t = Tavola("barile", -10, 0, 20, 30)
    t.ret(-5, 12, 10, 6.4, "d8cfb6", alfa=.92, r=.3, ruv=.7); t.ret(-4.6, 15.8, 9.2, 2.2, "b5512b"); t.testo(0, 16.9, "OLIO", 1.5, "efe8d6")
    for i, l in enumerate((7.6, 6.2, 7.0)): t.ret(-4.3, 14.6 - i * .9, l, .35, "4a443a", alfa=.8)
    t.consuma(.27, .6)
    su("barile", ("+z", t))
    t = Tavola("bidone", -10, 0, 20, 34); t.ret(-5, 17, 10, 5, "c9c4b2", alfa=.8, r=.4); t.testo(0, 19.5, "14", 3, "2f3337"); t.consuma(.36, .6, 3)
    su("bidone", ("+z", t))
    t = Tavola("cassonetto", -22, 6, 44, 30)
    for i in range(5):
        for s in (-1, 1):
            x = s * (3 + 3.6 * i)
            t.poli([(x - 1.5, 9), (x + .3, 9), (x + 2.3, 12), (x + .5, 12)], "d9d4c4", alfa=.85)
    t.consuma(.35)
    su("cassonetto", ("+z", t), ("-z", t))
    # container
    def fianco(nome):
        t = Tavola(nome, -94, 0, 188, 80, 7)
        t.testo(-62, 66, "QCHU 418207 6", 5, "e3e0d6"); t.testo(-46, 58.5, "22G1", 4, "e3e0d6"); t.testo(12, 39, "TERRENO", 21, "e3e0d6", .8)
        t.consuma(.17, 1.6, len(nome)); return t
    po = Tavola("cont_porta", -38, 0, 76, 80, 8)
    po.testo(18, 70, "QCHU 418207 6", 3, "e3e0d6"); po.testo(25, 65.6, "22G1", 2.6, "e3e0d6")
    for i, s in enumerate(("P.MAX  30480 KG", "TARA    2230 KG", "NETTO  28250 KG", "VOL    33.2 M3")): po.testo(18, 59.5 - 2.8 * i, s, 1.6, "e3e0d6")
    po.poli([(-27, 58), (-20, 58), (-23.5, 64)], "d9b23a"); po.testo(-23.5, 59.9, "!", 3, "1b1a18"); po.consuma(.24, 1.2, 9)
    ff = fianco("cont_fianco")
    su("container", ("+x", ff), ("-x", ff), ("+z", po))
    # vagone
    t = Tavola("vagone", -156, 30, 312, 76, 5)
    for y in range(40, 102, 8): t.fessura([(-156, y), (156, y)], .35)
    t.ret(-119, 60, 26, 26, "1d1916", alfa=.55); t.testo(-106, 80, "33 47 218 0", 3, "ded8c8"); t.testo(-106, 73.5, "318-4  Gs", 3, "ded8c8"); t.testo(-106, 67, "TARA 13 400", 2.4, "ded8c8")
    t.testo(106, 80, "P 26,8 t", 4, "ded8c8", .75); t.testo(106, 73, "L 10,0 m", 4, "ded8c8", .75)
    t.consuma(.24, 2, 5)
    for x in (-105, 105): t.ret(x - 9, 90, 18, 7, "15120f", ruv=.8, alt=-.5); [t.ret(x - 8.5, 90.6 + 1.6 * i, 17, .8, "4a3227", ruv=.7, alt=.3) for i in range(4)]
    u = Tavola("vagone2", -45, 30, 90, 90, 6)
    for y in range(40, 118, 8): u.fessura([(-45, y), (45, y)], .35)
    su("vagone", ("+x", t), ("-x", t), ("+z", u), ("-z", u))


def veicoli(su):
    VT, GO = "0c1114", "141414"
    vk = dict(ruv=.07, alt=-.12)
    # ---- auto: fianco (orizzontale = -z), davanti, dietro, sopra
    t = Tavola("auto_l", -68, 0, 136, 48)
    Z = lambda pts: [(-z, y) for z, y in pts]
    guar = lambda pts: t.linea(Z(pts + pts[:1]), 1.1, GO, ruv=.7, alt=-.1)
    a = [(23.5, 30.2), (6.5, 41.3), (-6.2, 42.3), (-6.2, 30.6)]
    b = [(-9.2, 30.7), (-9.2, 42.3), (-31, 41.4), (-33.6, 31.6)]
    c = [(-36, 31.8), (-33.6, 41), (-44, 40), (-51, 33.6), (-50, 32.6)]
    for q in (a, b, c): t.poli(Z(q), VT, **vk); guar(q)
    t.linea(Z([(-6.2, 30.6), (-9.2, 30.6)]), .1, GO)
    t.poli(Z([(-6.4, 30), (-9, 30), (-9, 43), (-6.4, 43)]), GO, ruv=.5)
    # porte
    t.fessura(Z([(25, 29), (26.5, 24), (25.5, 10.2), (22, 8.6), (-5, 8.6), (-7.6, 10), (-7.6, 43.6)]))
    t.fessura(Z([(-7.6, 10), (-10, 8.6), (-24, 8.6), (-28, 13), (-31.5, 21), (-35, 26), (-35.2, 32), (-32.6, 43)]))
    t.linea(Z([(25, 29), (5.5, 43), (-14, 44), (-32.6, 43)]), .35, "0d0c0b", alt=-.3, alfa=.8)
    t.fessura(Z([(29, 26.6), (30, 22), (31, 21)]))  # parafango / cofano
    t.linea(Z([(58, 23.5), (29, 27.2)]), .4, "0d0c0b", alt=-.4, alfa=.85)
    t.linea(Z([(24, 19.5), (-30, 20.5)]), 1.6, None, alt=.12)
    t.ret(-24, 5, 52, 3.4, "17181a", ruv=.75, alt=.15)  # sottoporta
    t.fessura(Z([(-50.6, 22), (-50.6, 30)])); t.fessura(Z([(-52.4, 8), (-52.4, 17), (-60, 19)]))
    t.fessura(Z([(-39, 24), (-44, 24), (-44, 28.6), (-39, 28.6), (-39, 24)]), .3)
    t.fessura(Z([(53.4, 7), (53.4, 18), (56, 20)]))
    t.poli(Z([(58, 19.4), (52, 22.4), (54, 23.6), (66, 22), (66, 19)]), "7f878b", ruv=.12, met=.3)
    t.poli(Z([(-54, 24), (-56, 30.6), (-66, 30.6), (-66, 24)]), "6d1512", ruv=.18); t.poli(Z([(-59, 26), (-59.4, 27.2), (-66, 27.2), (-66, 26)]), "a08a7c", ruv=.18)
    t.poli(Z([(53, 6), (53, 9), (68, 9), (68, 6)]), "17181a", ruv=.75); t.poli(Z([(-52.4, 6), (-52.4, 10.5), (-68, 10.5), (-68, 6)]), "17181a", ruv=.75)
    t.poli(Z([(50.6, 16.6), (48.6, 16.6), (48.6, 17.6), (50.6, 17.6)]), "b86a1e", ruv=.2)
    f = Tavola("auto_f", -28, 0, 56, 48)
    f.poli([(-22.2, 29.4), (22.2, 29.4), (17.2, 42.6), (-17.2, 42.6)], VT, **vk)
    f.linea([(-22.2, 29.4), (-17.2, 42.6), (17.2, 42.6), (22.2, 29.4)], 1.0, GO, ruv=.7); f.ret(-23, 28.2, 46, 1.6, GO, ruv=.8)
    f.poli([(-5, 40.4), (5, 40.4), (4.4, 42.3), (-4.4, 42.3)], "1d2224", ruv=.2)
    f.ret(-13, 18.6, 26, 3.0, "0b0b0c", r=1, ruv=.6, alt=-.5)
    for i in range(3): f.linea([(-12.4, 19.3 + .85 * i), (12.4, 19.3 + .85 * i)], .22, "4a4c4e", ruv=.3, met=.8, alt=.2)
    f.cerchio(0, 20.1, 1.5, "b9bcbe", ruv=.2, met=.9, alt=.3); f.cerchio(0, 20.1, 1.0, "3b3d3f", ruv=.3, alt=.2)
    f.poli([(-15.5, 7.4), (15.5, 7.4), (13.4, 11.6), (-13.4, 11.6)], "0b0b0c", ruv=.7, alt=-.5)
    for x in np.arange(-13, 13.1, 1.3): f.linea([(x, 7.6), (x, 11.4)], .2, "2b2c2d", alt=.1)
    f.ret(-28, 5, 56, 2.2, "17181a", ruv=.75)
    for s in (-1, 1):
        q = [(s * 13.6, 18.8), (s * 22.6, 19.4), (s * 23, 23), (s * 20, 23.2), (s * 14, 21.6)]
        f.poli(q, "858d91", ruv=.08, met=.25, alt=.1); f.linea(q + q[:1], .4, "121313", alt=-.3)
        f.cerchio(s * 17, 20.5, 1.35, "2c3033", ruv=.1); f.cerchio(s * 17, 20.5, 1.0, "f1f1ea", ruv=.05, met=.6); f.cerchio(s * 20.7, 21.2, 1.2, "dfe2e0", ruv=.08, met=.6)
        f.cerchio(s * 18.6, 10.4, 1.6, "17181a", ruv=.6, alt=-.3); f.cerchio(s * 18.6, 10.4, 1.15, "d9dcda", ruv=.1, met=.5)
    f.fessura([(-21.5, 17.6), (21.5, 17.6)], .35)
    d = Tavola("auto_r", -28, 0, 56, 48)
    d.poli([(-19.6, 32.4), (19.6, 32.4), (16.4, 41.6), (-16.4, 41.6)], VT, **vk); d.linea([(-19.6, 32.4), (19.6, 32.4), (16.4, 41.6), (-16.4, 41.6), (-19.6, 32.4)], 1.0, GO, ruv=.7)
    for i in range(7): d.linea([(-18, 33.4 + 1.15 * i), (18, 33.4 + 1.15 * i)], .12, "4a3a22", alfa=.6)
    d.linea([(0, 32.6), (9, 35.8)], .5, GO, alt=.3)
    d.fessura([(-17.6, 31.4), (-17.2, 16.6), (17.2, 16.6), (17.6, 31.4)]); d.fessura([(-24, 16.2), (24, 16.2)], .35)
    d.ret(-28, 5, 56, 5.5, "17181a", ruv=.75); d.ret(-9.6, 18.6, 19.2, 6, None, alt=-.35)
    d.ret(-7, 25.4, 14, 1.4, "b9bcbe", ruv=.22, met=.8, alt=.3)
    for s in (-1, 1):
        x = 17.8 if s > 0 else -25.8
        d.ret(x, 23.6, 8, 7.2, "7a1613", r=.8, ruv=.12, alt=.2); d.ret(x + .8, 25.6, 6.4, 1.2, "a89c92", r=.4, ruv=.12); d.ret(x + .8, 24.2, 6.4, 1.0, "a85a1c", r=.3, ruv=.12)
        d.ret(s * 16 - 2.5, 11.6, 5, 1.2, "8a1a16", ruv=.2)
    s = Tavola("auto_t", -28, -68, 56, 136, 7)
    s.fessura([(-22.6, -30), (-21.4, -56.4), (21.4, -56.4), (22.6, -30)], .4)  # cofano (vert = -z)
    for x in (-7, 7): s.linea([(x * 1.2, -31), (x * .8, -58)], 1.4, None, alt=.3)
    su("auto", ("+x", t), ("+z", f), ("-z", d), ("+y", s))
    # le targhe stanno a quote diverse: ognuna ha la sua riga
    c = Tavola("targa", -8.4, 10, 16.8, 18)
    for y in (13.9, 21.9): c.testo(0, y, "QA 318 CR", 1.75, "23262a", .95); c.ret(-8.2, y - 1.7, 1.5, 3.4, "2a4c86", ruv=.4); c.ret(6.7, y - 1.7, 1.5, 3.4, "2a4c86", ruv=.4)
    su("targa", ("+z", c), ("-z", c))
    # ---- ruote (viste dal fianco; centro in y=raggio). Le coordinate sono della ruota montata
    for nome, zc, y0, raz, R in (("cerchio", 41, 9.6, 5, 6.7), ("cerchio2", 54, 10.6, 8, 7.4)):
        t = Tavola(nome, -zc - 8, y0 - 8, 16, 16, 24)
        if raz == 5:
            t.cerchio(-zc, y0, R, "151617", ruv=.6, alt=-1.2)
            for i in range(raz):
                g = 2 * pi * i / raz + .3
                for o in (-.16, .16):
                    a0, a1 = g + o * 2.2, g + o
                    t.linea([(-zc + 1.2 * cos(a0), y0 + 1.2 * sin(a0)), (-zc + (R - .5) * cos(a1), y0 + (R - .5) * sin(a1))], .95, "a4a7a9", ruv=.35, met=.85, alt=.1)
            t.linea([(-zc + (R - .4) * cos(2 * pi * i / 48), y0 + (R - .4) * sin(2 * pi * i / 48)) for i in range(49)], .8, "a9acae", ruv=.3, met=.85, alt=.2)
            t.cerchio(-zc, y0, 1.9, "9a9d9f", ruv=.35, met=.85, alt=.2)
            for i in range(5): g = 2 * pi * i / 5; t.cerchio(-zc + 1.25 * cos(g), y0 + 1.25 * sin(g), .22, "1a1b1c", ruv=.6, alt=-.3)
        else:
            for i in range(raz): g = 2 * pi * i / raz; t.cerchio(-zc + 4.9 * cos(g), y0 + 4.9 * sin(g), .95, "0c0c0d", ruv=.9, alt=-1.2)
            t.cerchio(-zc, y0, 2.6, "8d8f8c", ruv=.5, met=.4, alt=.6); t.cerchio(-zc, y0, 1.6, "3a3b3b", ruv=.6, alt=.8)
            for i in range(5): g = 2 * pi * i / 5; t.cerchio(-zc + 2.1 * cos(g), y0 + 2.1 * sin(g), .3, "2a2b2b", ruv=.6, met=.6, alt=1)
        su(nome, ("+x", t))
    t = Tavola("pneumatico", -66, 0, 40, 24, 10)
    for zc, y0, R in ((41, 9.6, 8.1), (54, 10.6, 9)): t.linea([(-zc + R * cos(2 * pi * i / 60), y0 + R * sin(2 * pi * i / 60)) for i in range(61)], .25, "2e2e2f", alt=.15)
    su("pneumatico", ("+x", t))
    # ---- furgone
    t = Tavola("furg_l", -84, 0, 168, 74, 8)
    q = [(49, 41.5), (42, 61), (24, 63), (24, 41.5)]
    q2 = [(60.5, 41.5), (51.2, 52), (51.6, 41.5)]
    for g in (q, q2): t.poli(Z(g), VT, **vk); t.linea(Z(g + g[:1]), 1.2, GO, ruv=.7)
    t.fessura(Z([(50.4, 64), (50.4, 38), (47, 26), (41, 13), (38, 10), (19, 10), (19, 66), (42, 66), (50.4, 56)]), .5)
    t.fessura(Z([(17, 66), (17, 10), (-24, 10), (-24, 66), (17, 66)]), .5)
    for x0, x1 in ((14, -21), (-28, -74)): t.linea(Z([(x0, 47), (x0, 63), (x1, 63), (x1, 47), (x0, 47)]), 1.0, None, alt=-.3)
    t.linea(Z([(62, 30), (-76, 30)]), .8, None, alt=.35); t.ret(-41, 13, 74, 4, "1c1d1e", ruv=.75, alt=.3)
    t.poli(Z([(-60, 13), (-60, 17), (-84, 17), (-84, 13)]), "1c1d1e", ruv=.75, alt=.3)
    t.poli(Z([(68, 24), (66, 32), (72, 35), (86, 35), (86, 24)]), "7f878b", ruv=.12, met=.3); t.poli(Z([(67, 6), (67, 17), (86, 17), (86, 6)]), "1c1d1e", ruv=.75)
    t.poli(Z([(-76, 28), (-76, 44), (-84, 44), (-84, 28)]), "731613", ruv=.15)
    f = Tavola("furg_f", -34, 0, 68, 74, 8)
    f.poli([(-26, 42.6), (26, 42.6), (22.6, 66), (-22.6, 66)], VT, **vk); f.linea([(-26, 42.6), (-22.6, 66), (22.6, 66), (26, 42.6), (-26, 42.6)], 1.3, GO, ruv=.7)
    f.ret(-17, 23.6, 34, 7.4, "0d0d0e", r=1.2, ruv=.65, alt=-.5)
    for i in range(4): f.linea([(-16.4, 24.8 + 1.7 * i), (16.4, 24.8 + 1.7 * i)], .5, "2e3031", alt=.25)
    f.cerchio(0, 27.4, 2.1, "a7abad", ruv=.25, met=.9, alt=.4)
    f.ret(-34, 5, 68, 12.4, "1c1d1e", ruv=.75, alt=.1); f.ret(-13, 7, 26, 4, "0b0b0b", r=.8, ruv=.8, alt=-.5)
    f.fessura([(-25, 32.4), (25, 32.4)], .4)
    for s in (-1, 1):
        q = [(s * 18, 23), (s * 27, 23.4), (s * 28, 34), (s * 24, 34.4), (s * 18.6, 31)]
        f.poli(q, "7f878b", ruv=.08, met=.25); f.linea(q + q[:1], .5, "141515", alt=-.3); f.cerchio(s * 22.4, 27.6, 2.7, "e6e8e2", ruv=.06, met=.6, alt=.2); f.ret(s * 24.6 - 1.4, 31, 2.8, 2, "c0752a", ruv=.15)
        f.cerchio(s * 22.5, 11.5, 1.8, "cfd2cf", ruv=.12, met=.5)
    d = Tavola("furg_r", -34, 0, 68, 74, 8)
    d.fessura([(0, 13), (0, 67)], .5); d.fessura([(-27.4, 13), (-26, 67), (26, 67), (27.4, 13), (-27.4, 13)], .5)
    for s in (-1, 1):
        q = [(s * 3.4, 43), (s * 23.4, 43), (s * 22, 62), (s * 3.4, 62)]
        d.poli(q, VT, **vk); d.linea(q + q[:1], 1.2, GO, ruv=.7); d.linea([(s * 3.6, 18), (s * 23.6, 18), (s * 23.6, 38), (s * 3.6, 38), (s * 3.6, 18)], .8, None, alt=-.25)
        x = 26.6 if s > 0 else -30.8
        d.ret(x, 27, 4.2, 17, "7a1613", r=.6, ruv=.14, alt=.2); d.ret(x + .4, 33, 3.4, 4, "c97a2e", ruv=.14); d.ret(x + .4, 28, 3.4, 4, "d5cfc6", ruv=.14)
    d.ret(-34, 5, 68, 7.6, "1c1d1e", ruv=.75)
    u = Tavola("furg_t", -34, -84, 68, 168, 5)
    for z in range(-20, 80, 12): u.linea([(-24, z), (24, z)], 1.6, None, alt=.35)
    su("furgone", ("+x", t), ("+z", f), ("-z", d), ("+y", u))


def esterni(su):
    t = Tavola("jersey", -40, 0, 80, 32)
    for x in (-30, -10, 10, 30): t.ret(x - 5, 0, 10, 1.8, "14120f", ruv=.95, alt=-1.5, r=.6)
    for i in range(-3, 5): t.poli([(i * 11 - 6, 19), (i * 11, 19), (i * 11 + 6, 26), (i * 11, 26)], "b0522f", ruv=.75, alfa=.8)
    t.consuma(.4, 1.6, 6)
    su("jersey", ("+z", t), ("-z", t))
    t = Tavola("clima", -14, 0, 28, 30, 16)
    t.cerchio(-4, 18.2, 6.9, "0c0d0d", ruv=.8, alt=-1.2)
    for i in range(3):
        g = 2 * pi * i / 3
        t.poli([(-4 + r * cos(g + a), 18.2 + r * sin(g + a)) for r, a in ((1.4, 0), (6.2, -.25), (6.5, .3), (5.2, .75), (1.5, .9))], "3a3d3e", ruv=.6, alt=-.7)
    for i in range(9): t.ret(5.6, 11.6 + 1.35 * i, 6.6, .55, "23241f", ruv=.8, alt=-.5)
    t.ret(5.6, 25, 6, 1.3, "3f6f9a", alfa=.8, r=.2); t.fessura([(4.3, 9.4), (4.3, 27)], .2)
    su("clima", ("+z", t))
    t = Tavola("segnale", -13, 50, 26, 40, 20)
    def tri(k, col): m = (0, 70.2); t.poli([(m[0] + (x - m[0]) * k, m[1] + (y - m[1]) * k) for x, y in ((-12.4, 62.9), (12.4, 62.9), (0, 84.4))], col, ruv=.35)
    tri(1.02, "e6e3da"); tri(.95, "a92b22"); tri(.66, "e6e3da")
    t.poli([(-.9, 74.6), (.9, 74.6), (.55, 69), (-.55, 69)], "1b1b1b", ruv=.4); t.cerchio(0, 67.4, .8, "1b1b1b", ruv=.4)
    t.ret(-11.6, 52.9, 23.2, 7.2, "e6e3da", r=1, ruv=.35); t.linea([(-11, 53.5), (11, 53.5), (11, 59.5), (-11, 59.5), (-11, 53.5)], .3, "1b1b1b")
    t.linea([(-7, 56.5), (5, 56.5)], 1.1, "1b1b1b"); t.poli([(4, 54.4), (8, 56.5), (4, 58.6)], "1b1b1b")
    su("segnale", ("+z", t))
    t = Tavola("quadro", -11, 5, 22, 31, 20)
    q = [(-4.4, 21), (4.4, 21), (0, 28.6)]
    t.poli(q, "d8ae2c", ruv=.45); t.linea(q + q[:2], .5, "171614"); t.poli([(.5, 26.4), (-1.3, 23.6), (-.1, 23.6), (-.6, 21.8), (1.3, 24.4), (.1, 24.4)], "171614")
    t.ret(-4.4, 17.6, 8.8, 2, "d9d6cb"); t.testo(0, 18.6, "380 V", 1.3, "191816"); t.consuma(.3, .5, 2)
    for i in range(6): t.ret(-7, 8 + .95 * i, 14, .45, "121212", ruv=.8, alt=-.5)
    su("quadro", ("+z", t))
    t = Tavola("ripiano", -37, -17, 74, 34)
    for i in range(1, 5): t.fessura([(-37, -17 + 6.8 * i), (37, -17 + 6.8 * i)], .5)
    su("ripiano", ("+y", t))


def interni(su):
    # le ante delle porte sono aperte a 90 gradi: facce verso +x (orizzontale = -z) e -x (= +z)
    def anta(nome, segno, tipo):
        c = -28.2 * segno
        t = Tavola(nome, c - 22, 0, 44, 80)
        R = lambda x, y, w, h, *a, **k: t.ret(c + x, y, w, h, *a, **k)
        if tipo == "legno":
            for x in (-15, 1.6):
                for y, h in ((6, 24), (40, 30)):
                    R(x, y, 13.4, h, None, alt=-.7); R(x + 1.6, y + 1.6, 10.2, h - 3.2, None, alt=-.1); t.linea([(c + x, y), (c + x + 13.4, y), (c + x + 13.4, y + h), (c + x, y + h), (c + x, y)], .5, "150d07", alfa=.55, alt=-.6)
            R(-19, 1, 38, 4.4, "8f7a48", ruv=.42, met=.7, alt=.15, alfa=.9)
        else:
            R(-18, 1.5, 36, 9, "7d8082", ruv=.4, met=.75, alt=.15)
            R(-8, 50, 16, 14, "0e1417", ruv=.08, alt=-.5); t.linea([(c - 8, 50), (c + 8, 50), (c + 8, 64), (c - 8, 64), (c - 8, 50)], 1.1, "2b2f30", ruv=.6, alt=.3)
            for i in range(9): t.linea([(c - 7 + 1.8 * i, 50.6), (c - 7 + 1.8 * i, 63.4)], .1, "56605f", alfa=.6)
            for i in range(9): t.linea([(c - 7.4, 51 + 1.6 * i), (c + 7.4, 51 + 1.6 * i)], .1, "56605f", alfa=.6)
            for i in range(6): R(-8, 14 + 1.6 * i, 16, .8, "101112", ruv=.8, alt=-.5)
        return t
    for n, tipo in (("porta", "legno"), ("porta_metallo", "metallo")): su(n, ("+x", anta(n + "a", 1, tipo)), ("-x", anta(n + "b", -1, tipo)))
    t = Tavola("finestra", -17, 6, 34, 40)  # tende chiare dietro il vetro
    r = random.Random(1)
    for s in (-1, 1):
        for i in range(9):
            x = s * (16.5 - 1.25 * i); t.poli([(x - .8, 6), (x + .8, 6), (x + .7, 46), (x - .7, 46)], random.Random(i).choice(("55534c", "68655c", "46443f")), ruv=.12, alfa=.75)
    su("finestra", ("+z", t))
    t = Tavola("schermo", -14.8, 27.8, 17.6, 10, 24)
    t.ret(-14.8, 27.8, 17.6, 10, "16314a", ruv=.12); t.ret(-14.8, 27.8, 17.6, .7, "0b1218", ruv=.12); t.ret(-13.6, 29.8, 9.4, 7, "c5ccd0", ruv=.12); t.ret(-13.6, 36.2, 9.4, .6, "3c6f96", ruv=.12)
    for i in range(8): t.ret(-13, 35.2 - .65 * i, (7.4, 6.2, 8, 5, 7, 8, 4, 6.6)[i], .25, "56626b", ruv=.12)
    t.ret(-3.4, 31, 5.2, 5.6, "1d2a33", ruv=.12); t.linea([(-3, 32), (-2, 33.4), (-1, 32.8), (0, 35), (1.4, 34.4)], .15, "7fc08a", ruv=.12)
    su("schermo", ("+z", t))
    t = Tavola("tastiera", -13.2, -8, 14.4, 6, 24)
    for j in range(5):
        for i in range(15): t.ret(-12.8 + .92 * i, -7.2 + .86 * j, .76, .7, "3c3e41", ruv=.6, alt=.25, r=.1)
    su("tastiera", ("+y", t))
    t = Tavola("foglio", 9, -9, 12, 13, 14)
    for i in range(9): t.linea([(12.3, -7 + 1.1 * i), (12.3 + (5.4 if i % 3 else 3.6), -7 + 1.1 * i)], .2, "3c3e44", alfa=.7)
    su("foglio", ("+y", t))
    t = Tavola("cassettiera", 9.5, 0, 14, 22, 16)
    for y in (3, 9.4, 15.6): t.linea([(9.9, y - 1.6), (23.1, y - 1.6), (23.1, y + (6 if y < 15 else 5.4) - 1.9), (9.9, y + (6 if y < 15 else 5.4) - 1.9), (9.9, y - 1.6)], .3, "0d0c0b", alt=-.5)
    su("cassettiera", ("+z", t))
    t = Tavola("scatola", -21, 0, 42, 64, 9)
    r = random.Random(6)
    for y in (4.4, 19.8, 35.2, 50.6):
        for x in range(-20, 20, 4):
            if r.random() < .28: t.ret(x, y + 2, 2.8, 1.8, "d9d4c6", alfa=.9); t.linea([(x + .4, y + 3.2), (x + 2, y + 3.2)], .15, "2c2a26"); t.linea([(x + .4, y + 2.6), (x + 1.6, y + 2.6)], .15, "2c2a26")
    u = Tavola("scatola2", -21, -8, 42, 16, 9); u.ret(-21, -.7, 42, 1.4, "c9b083", alfa=.6, ruv=.3)
    su("scatola", ("+z", t), ("+y", u))
    t = Tavola("armadietto", -17, 0, 34, 62, 12)
    for x in (-10.8, 0, 10.8):
        for y in (52, 10):
            for i in range(5): t.ret(x - 3.2, y + 1.1 * i, 6.4, .5, "111413", ruv=.8, alt=-.5)
        t.ret(x - 2.2, 46.6, 4.4, 2, "cfc9b6", alfa=.9); t.testo(x, 47.6, str(int(20 + x / 10.8 + 1)), 1.4, "26282a")
    su("armadietto", ("+z", t))
    server(su)
    t = Tavola("mobiletto", -20, 0, 40, 30, 12)
    for x in (-19.4, .3): t.linea([(x, 4), (x + 19.1, 4), (x + 19.1, 26), (x, 26), (x, 4)], .4, "0f0d0a", alt=-.5); t.linea([(x + 2.6, 6.6), (x + 16.5, 6.6), (x + 16.5, 23.4), (x + 2.6, 23.4), (x + 2.6, 6.6)], .7, None, alt=-.35)
    su("mobiletto", ("+z", t))


def server(su):
    t, r, y, i = Tavola("server", -8.4, 4, 16.8, 56, 22), random.Random(7), 4.4, 0
    while y < 58:
        h = (4.2, 4.2, 4.2, 2.0, 1.8)[i % 5]; i += 1
        if y + h > 59: break
        t.ret(-8.2, y, 16.4, h - .25, "24272a" if i % 5 < 3 else "3b4147", ruv=.45, met=.4, alt=.2); t.fessura([(-8.4, y - .12), (8.4, y - .12)], .25)
        if i % 5 in (1, 2, 3):
            for k in range(8):
                x = -6.6 + 1.32 * k
                t.ret(x, y + .5, 1.15, h - 1.2, "15171a", ruv=.5, alt=.05); t.ret(x + .1, y + .7, .95, h - 2.1, "2e3236", ruv=.5, met=.4, alt=.25)
                t.ret(x + .3, y + h - 1.15, .28, .2, "59e07a" if r.random() < .8 else "f0a030", ruv=.3); t.ret(x + .7, y + h - 1.15, .2, .2, "4aa0f0" if r.random() < .5 else "20303a", ruv=.3)
            t.ret(4.6, y + .8, 2.2, h - 1.9, "0e1012", ruv=.4)
        else:
            for k in range(14):
                x = -7 + .95 * k; t.ret(x, y + .45, .75, .7, "0a0b0c", ruv=.5, alt=-.4); t.ret(x + .1, y + 1.2, .22, .16, "6af08a" if r.random() < .6 else "33402f", ruv=.3); t.ret(x + .42, y + 1.2, .22, .16, "f0b040" if r.random() < .3 else "3a3424", ruv=.3)
        y += h
    su("server", ("+z", t))


# ---------------------------------------------------------------- fogliame

def foglia(d, x, y, l, w, g, col, k, vena=True, punte=0):
    """Foglia a due meta' (luce e ombra) con nervatura."""
    n = 9
    ux, uy = cos(g), sin(g)
    def pt(t, s):
        largh = w * (sin(pi * min(1, t ** .8)) ** .8) * (1 + (.16 if punte and int(t * punte * 2) % 2 else 0)) if 0 < t < 1 else 0
        cur = .10 * l * t * t
        return ((x + ux * l * t - uy * (largh * s + cur)) * k, (y + uy * l * t + ux * (largh * s + cur)) * k)
    asse = [pt(i / n, 0) for i in range(n + 1)]
    for s, f in ((1, 1.14), (-1, .84)):
        d.polygon(asse + [pt(i / n, s) for i in range(n, -1, -1)], fill=tuple(int(min(255, c * f)) for c in col) + (255,))
    if vena: d.line(asse, fill=tuple(int(min(255, c * 1.45)) for c in col) + (255,), width=max(1, int(k * l * .02)))


def fogliame(fuori):
    N, k = 1024, 2
    im = Image.new("RGBA", (N * k, N * k), (0, 0, 0, 0))
    r = random.Random(11)
    def zona(x0, y0, l, h, fn):
        z = Image.new("RGBA", (l * k, h * k), (0, 0, 0, 0)); fn(ImageDraw.Draw(z), l, h); im.paste(z, (x0 * k, y0 * k))
    def verde(b, v=.18): f = 1 + r.uniform(-v, v); g = r.uniform(-10, 10); return tuple(int(max(0, min(255, c * f + o))) for c, o in zip(b, (g, 0, -g * .5)))
    def rametti(base, lf, wf, n, punte=0):
        def fn(d, l, h):
            c = l / 2
            fo = []
            for i in range(n):  # dal fondo verso chi guarda: prima scure, poi chiare
                t = i / n
                a, q = r.uniform(0, 2 * pi), (l / 2 - lf * .62) * r.uniform(0, 1) ** .55
                fo.append((c + q * cos(a), c + q * sin(a), a + r.uniform(-1.1, 1.1), t))
            for a in range(0, 360, 40): d.line([(c * k, c * k), ((c + l * .4 * cos(radians(a))) * k, (c + l * .4 * sin(radians(a))) * k)], fill=(70, 56, 40, 255), width=4 * k)
            for x, y, a, t in fo:
                f = .5 + .58 * t
                foglia(d, x - lf * .4 * cos(a), y - lf * .4 * sin(a), lf * r.uniform(.8, 1.1), wf * r.uniform(.85, 1.1), a, tuple(c * f for c in verde(base)), k, True, punte)
        return fn
    zona(0, 0, 512, 512, rametti((86, 103, 50), 74, 19, 150)); zona(512, 0, 512, 512, rametti((95, 108, 54), 66, 18, 165))
    zona(0, 512, 512, 512, rametti((74, 92, 48), 50, 13, 300))
    def fronda(d, l, h):
        m = h / 2
        for i in range(64):
            t = i / 64; x = 6 + (l - 40) * t
            for s in (1, -1):
                g = s * radians(62 - 34 * t + r.uniform(-5, 5)); lu = m * (.98 if t < .8 else .98 - (t - .8) * 2.6)
                lu = min(lu / max(.25, abs(sin(g))) * .94, 150) * r.uniform(.9, 1)
                b = verde((98, 122, 56), .14); f = 1.05 if s > 0 else .85
                x1, y1 = x + lu * cos(g), m + lu * sin(g)
                w = 3.4
                d.polygon([(x * k, (m - w) * k), (x * k, (m + w) * k), ((x + x1) / 2 * k + 3, ((m + y1) / 2 + w * .9) * k), (x1 * k, y1 * k), ((x + x1) / 2 * k - 3, ((m + y1) / 2 - w * .9) * k)], fill=tuple(int(min(255, c * f)) for c in b) + (255,))
        d.polygon([(0, (m - 6) * k), (0, (m + 6) * k), ((l - 10) * k, m * k)], fill=(136, 136, 78, 255))
    zona(512, 512, 512, 256, fronda)
    zona(512, 768, 512, 256, lambda d, l, h: foglia(d, 2, h / 2 - 22, l - 10, h * .42, 0, (74, 112, 56), k))
    # fuori dalle foglie il colore continua, cosi' le mipmap non fanno aloni
    a = np.asarray(im, np.float32); al = a[..., 3:] / 255
    piccolo = [np.asarray(Image.fromarray((a[..., i] * al[..., 0])).resize((N, N), Image.BOX)) for i in range(3)]
    al = np.asarray(Image.fromarray(al[..., 0]).resize((N, N), Image.BOX))
    c = np.dstack(piccolo) / np.maximum(al, 1e-3)[..., None]
    fondo = np.array((62, 78, 38), np.float32)
    c = np.where(al[..., None] > .02, c, fondo)
    g = np.random.default_rng(3).normal(0, 3, (N, N, 1)); c = np.clip(c + g, 0, 255)
    # ruvidita' piena: con le normali sferiche il riflesso del cielo sbianca le foglie
    Image.new("RGB", (4, 4), (255, 255, 0)).save(os.path.join(fuori, "verde_alfa_orm.png"))
    out = Image.fromarray(np.dstack([c, al * 255]).astype("uint8"), "RGBA")
    out.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(os.path.join(fuori, "verde_alfa_a.png"), optimize=True)


def rete(fuori):
    n, k, m = 256, 4, 4
    im = Image.new("L", (n * k, n * k), 0); d = ImageDraw.Draw(im); al = Image.new("L", (n * k, n * k), 0); da = ImageDraw.Draw(al)
    p = n * k / m
    for i in range(-m, 2 * m + 1):
        for s in (1, -1):
            q = [(i * p, 0), (i * p + s * n * k, n * k)]
            da.line(q, fill=255, width=int(9 * k)); d.line(q, fill=120, width=int(9 * k)); d.line([(x - 1.5 * k, y) for x, y in q], fill=205, width=int(4 * k))
    im, al = im.resize((n, n), Image.BOX), al.resize((n, n), Image.BOX)
    c = np.asarray(im, np.float32) / np.maximum(np.asarray(al, np.float32), 1) * 255
    c = np.clip(np.where(np.asarray(al) > 8, c, 120), 0, 255)
    Image.fromarray(np.dstack([c * .97, c, c * .98, np.asarray(al)]).astype("uint8"), "RGBA").save(os.path.join(fuori, "rete_alfa_a.png"), optimize=True)


if __name__ == "__main__":  # disegni.py <cartella di lavoro> <uscita> [comprimi]
    tmp, fuori = sys.argv[1:3]
    if len(sys.argv) > 3:
        for f in sorted(os.listdir(tmp)):
            nome, _, tipo = f[:-4].rpartition("_")
            if f.endswith(".png") and nome in ("esterni", "strada", "veicoli", "interni", "prova"):
                Image.open(os.path.join(tmp, f)).convert("RGB").save(os.path.join(fuori, nome + "_" + tipo + ".jpg"), quality={"a": 84, "orm": 78, "n": 85}[tipo], optimize=True)
    else:
        D = {}
        genera(tmp, D, fuori)
        json.dump(D, open(os.path.join(tmp, "disegni.json"), "w"))
