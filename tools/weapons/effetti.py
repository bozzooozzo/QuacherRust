"""Atlante 4x4 degli effetti (assets/gfx/weapons/fx.png), tutto da rumore procedurale. python3 effetti.py
0-3 fumo, 4-7 fuoco, 8 vampa di fronte, 9 vampa di lato, 10 alone, 11 scia, 12 foro, 13 bruciatura, 14 sangue, 15 scheggia."""
import os
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, zoom

N, S = 128, 2
L = N * S
rng = np.random.default_rng(7)
g = (np.arange(L) + .5) / L * 2 - 1
X, Y = np.meshgrid(g, g)
R, A = np.hypot(X, Y), np.arctan2(Y, X)


def rumore(base=4, ottave=5, pers=.55):
    out, amp, tot = np.zeros((L, L)), 1, 0
    for o in range(ottave):
        n = base * 2 ** o
        if n > L // 2:
            break
        r = zoom(rng.random((n + 3, n + 3)), L / n, order=3)[:L, :L]
        out += r * amp
        tot += amp
        amp *= pers
    return np.clip(out / tot, 0, 1)


def liscio(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def cella(rgb, a):
    im = np.dstack([np.broadcast_to(c, (L, L)) for c in rgb] + [a]).clip(0, 1)
    pre = im[..., :3] * im[..., 3:]
    pre, al = [np.dstack([m[..., k].reshape(N, S, N, S).mean((1, 3)) for k in range(m.shape[2])]) for m in (pre, im[..., 3:])]
    return np.dstack([np.where(al > .004, pre / np.maximum(al, .004), 0), al])


celle = []
for k in range(4):  # fumo: grumi morbidi illuminati dall'alto
    d = np.zeros((L, L))
    for i in range(9):
        a, r = rng.random() * 6.28, rng.random() ** .6 * .5
        cx, cy, q = r * np.cos(a), r * np.sin(a), .36 + rng.random() * .26
        d = np.maximum(d, np.clip(1 - np.hypot(X - cx, Y - cy) / q, 0, 1) ** .8)
    n = rumore(5, 6, .6)
    d = gaussian_filter(d, 5) * .9 + (n - .5) * .75
    a = liscio(d, .12, .75) * liscio(-R, -.98, -.55)
    h = gaussian_filter(d, 3)
    luce = np.clip(.72 - np.gradient(h, axis=0) * -14 * 1.0 + (n - .5) * .35, .35, 1)
    celle.append(cella([luce] * 3, a * .9))
for k in range(4):  # fuoco: nucleo chiaro, bordi rossi e strappi scuri
    n, m = rumore(4, 6, .62), rumore(7, 5, .6)
    d = 1.15 - R * 1.25 + (n - .5) * 1.7
    t = np.clip(d, 0, 1)
    rgb = [np.clip(t * 2.1 + .25, 0, 1), np.clip(t * 1.6 - .28, 0, .92), np.clip(t * 1.5 - .85, 0, .62)]
    buio = 1 - .65 * liscio(m, .52, .72) * liscio(-t, -.75, -.3)
    celle.append(cella([c * buio for c in rgb], liscio(d, .12, .5) * liscio(-R, -.98, -.7)))
# vampa di fronte: nucleo + lingue irregolari
rag = np.zeros((L, L))
for i in range(7):
    a0 = i * 6.283 / 7 + rng.normal(0, .25)
    l, w = .5 + rng.random() * .45, .10 + rng.random() * .10
    da = np.angle(np.exp(1j * (A - a0)))
    rag = np.maximum(rag, np.clip(1 - R / l, 0, 1) ** .7 * np.exp(-(da / (w + .10 * (1 - R).clip(0))) ** 2))
d = np.clip(np.exp(-(R / .26) ** 2) * 1.3 + rag * (.75 + .5 * rumore(8, 4)), 0, 1.4)
celle.append(cella([np.clip(d * 1.8 + .45, 0, 1), np.clip(d * 1.5 + .05, 0, 1), np.clip(d * 1.5 - .45, 0, 1)], liscio(d, .04, .6)))
# vampa di lato: parte dal bordo sinistro
u = (X + 1) / 2
larg = .34 * np.sin(np.clip(u * 1.02, 0, 1) ** .62 * np.pi) + .02
nn = rumore(5, 5)
d = np.clip(1 - np.abs(Y + (nn - .5) * .35 * u) / larg.clip(.01), 0, 1) * (1 - u ** 2.4)
celle.append(cella([np.clip(d * 1.5 + .5, 0, 1), np.clip(d * 1.5 + .05, 0, 1), np.clip(d * 1.7 - .55, 0, 1)], liscio(d * (.7 + nn * .7), .03, .55) * liscio(u, 0, .04)))
celle.append(cella([1, 1, 1], np.clip(1 - R, 0, 1) ** 2.2))  # alone
celle.append(cella([1, 1, 1], np.exp(-(X / .22) ** 2) * liscio(-np.abs(Y), -1, -.55)))  # scia lungo Y
n = rumore(8, 5)
r = R * (1 + (n - .5) * .55)  # foro: cratere scuro con orlo chiaro sbriciolato
foro, orlo = liscio(-r, -.30, -.20), liscio(-r, -.62, -.40)
celle.append(cella([np.where(foro > .5, .03, .46 + (n - .5) * .5)] * 3, np.clip(foro + orlo * liscio(n, .36, .56) * .75, 0, 1)))
n = rumore(6, 6, .62)
celle.append(cella([.035, .030, .027], liscio(1.05 - R + (n - .5) * 1.0, .15, .95) * .88 * liscio(-R, -.98, -.8)))
n = np.zeros((L, L))
for i in range(34):  # sangue: goccia centrale e schizzi
    a, q = rng.random() * 6.28, rng.random() ** .8 * .8
    n = np.maximum(n, np.exp(-(np.hypot(X - q * np.cos(a), Y - q * np.sin(a)) / (.26 * (1 - q) + .035)) ** 2 * 1.4))
celle.append(cella([.34 - .16 * n, .012, .012], liscio(n, .3, .6) * .9))
p = np.maximum(np.abs(X * .8 + Y * .35) * 1.6, np.abs(Y - X * .2) * 1.15)
celle.append(cella([.5 + .25 * (rumore(6, 4) - .5)] * 3, liscio(-p, -.86, -.80)))
foglio = np.vstack([np.hstack(celle[r * 4:r * 4 + 4]) for r in range(4)])
qui = os.path.dirname(os.path.abspath(__file__))
Image.fromarray((foglio * 255 + .5).astype(np.uint8), "RGBA").save(f"{qui}/../../assets/gfx/weapons/fx.png", optimize=True)
