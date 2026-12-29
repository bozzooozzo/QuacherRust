"""Campi di distanza: forme morbide unite tra loro, poi trasformate in mesh. Unita': metri, Y in alto, +Z avanti, +X destra."""
import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter, map_coordinates

A = lambda *v: np.array(v, np.float32)
_r = np.random.default_rng(7)
N = 96
def _vol(s):
    v = gaussian_filter(_r.standard_normal((N, N, N)).astype(np.float32), s, mode='wrap')
    return v / v.std()
VOL = [_vol(2.2) for _ in range(3)]

def noise(p, freq, i=0):
    """Rumore morbido (deviazione 1); `freq` = macchie per metro circa, anche per asse."""
    q = (p * np.asarray(freq, np.float32) * 6.0 + 31.7 * (i + 1)).T
    return map_coordinates(VOL[i % 3], q, order=1, mode='grid-wrap')

def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)

def smin(a, b, k):
    if k <= 0: return np.minimum(a, b)
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * .25

def rot(axis, deg):
    a = np.radians(deg); c, s = np.cos(a), np.sin(a); x, y, z = np.eye(3)['xyz'.index(axis)]
    return np.array([[c+x*x*(1-c), x*y*(1-c)-z*s, x*z*(1-c)+y*s], [y*x*(1-c)+z*s, c+y*y*(1-c), y*z*(1-c)-x*s],
                     [z*x*(1-c)-y*s, z*y*(1-c)+x*s, c+z*z*(1-c)]], np.float32)

class Shape:
    """fn(p)->distanza, con scatola che la contiene."""
    def __init__(s, fn, lo, hi): s.fn, s.lo, s.hi = fn, np.asarray(lo, np.float32), np.asarray(hi, np.float32)
    def __call__(s, p): return s.fn(p)
    def mirror(s):
        m = A(-1, 1, 1)
        return Shape(lambda p, f=s.fn: f(p * m), [-s.hi[0], s.lo[1], s.lo[2]], [-s.lo[0], s.hi[1], s.hi[2]])
    def grow(s, r): return Shape(lambda p, f=s.fn: f(p) - r, s.lo - r, s.hi + r)
    def disp(s, h, r=.02): return Shape(lambda p, f=s.fn: f(p) - h(p), s.lo - r, s.hi + r)
    def cut(s, other, k=.006):  # toglie `other`
        return Shape(lambda p, f=s.fn: -smin(-f(p), other(p), k), s.lo, s.hi)
    def keep(s, plane_fn, k=.006):  # tiene dove plane_fn < 0
        return Shape(lambda p, f=s.fn: -smin(-f(p), -plane_fn(p), k), s.lo, s.hi)
    def shell(s, t):
        return Shape(lambda p, f=s.fn: np.abs(f(p)) - t, s.lo - t, s.hi + t)

def ell(c, r, R=None):
    c, r = A(*c), A(*r)
    def f(p):
        q = p - c
        if R is not None: q = q @ R
        a = np.linalg.norm(q / r, axis=1); b = np.linalg.norm(q / (r * r), axis=1)
        return np.where(a < .3, (a - 1) * r.min(), a * (a - 1) / np.maximum(b, 1e-9))
    m = np.full(3, r.max()) if R is not None else r
    return Shape(f, c - m, c + m)

def box(c, h, r=.006, R=None, taper=0., bend=0.):
    """Scatola smussata; h = semilati; bend = curvatura che avvolge il corpo (lungo X verso -Z)."""
    c, h = A(*c), A(*h)
    def f(p):
        q = p - c
        if R is not None: q = q @ R
        if bend: q = q.copy(); q[:, 2] += bend * q[:, 0] ** 2
        hh = h[None] * np.stack([1 + taper * q[:, 1] / h[1], np.ones(len(q)), 1 + taper * .5 * q[:, 1] / h[1]], 1) if taper else h
        d = np.abs(q) - hh + r
        return np.linalg.norm(np.maximum(d, 0), axis=1) + np.minimum(d.max(1), 0) - r
    m = np.full(3, np.linalg.norm(h)) * 1.1 if R is not None else h * (1 + abs(taper)) + A(0, 0, bend * h[0] ** 2)
    return Shape(f, c - m, c + m)

def cap(a, b, ra, rb=None):
    a, b = A(*a), A(*b); rb = ra if rb is None else rb; d = b - a; L2 = float(d @ d)
    def f(p):
        t = np.clip((p - a) @ d / L2, 0, 1)
        return np.linalg.norm(p - a - t[:, None] * d, axis=1) - (ra + (rb - ra) * t)
    m = max(ra, rb)
    return Shape(f, np.minimum(a, b) - m, np.maximum(a, b) + m)

def tube(pts, r, flat=None):
    """Tubo lungo una spezzata morbida; flat=(direzione, rapporto) lo appiattisce."""
    P = np.array(pts, np.float32); t = np.arange(len(P)); u = np.linspace(0, len(P) - 1, (len(P) - 1) * 6 + 1)
    Q = PchipInterpolator(t, P)(u).astype(np.float32)
    if flat is not None: n, k = A(*flat[0]) / np.linalg.norm(flat[0]), flat[1]
    def f(p):
        best = np.full(len(p), 9., np.float32)
        for a, b in zip(Q[:-1], Q[1:]):
            d = b - a; s = np.clip((p - a) @ d / max(float(d @ d), 1e-9), 0, 1); v = p - a - s[:, None] * d
            if flat is not None:
                u_ = d / max(np.linalg.norm(d), 1e-9); m = n - u_ * (n @ u_); m = m / np.linalg.norm(m); v = v + (v @ m)[:, None] * m * (1 / k - 1)
            best = np.minimum(best, np.linalg.norm(v, axis=1))
        return (best - r) * (1 if flat is None else flat[1] ** .5)
    return Shape(f, Q.min(0) - r, Q.max(0) + r)

def loft(a, b, st, side=(1, 0, 0), k=.02, n=2.):
    """Solido lungo a->b: st = righe (t metri dal punto a, raggio lato, raggio fronte, scarto lato, scarto fronte)."""
    a, b = A(*a), A(*b); d = (b - a) / np.linalg.norm(b - a)
    x = A(*side); x = x - d * (x @ d); x /= np.linalg.norm(x); z = np.cross(x, d); z = z / np.linalg.norm(z)
    if z[2] < 0: z = -z
    st = np.array([list(r) + [0] * (5 - len(r)) for r in st], np.float64); f_ = PchipInterpolator(st[:, 0], st[:, 1:])
    t0, t1 = st[0, 0], st[-1, 0]; tab = f_(np.linspace(t0, t1, 256)).astype(np.float32)
    def f(p):
        q = p - a; s = q @ d; i = np.clip((s - t0) / (t1 - t0) * 255, 0, 255); i0 = np.minimum(i.astype(int), 254); w = (i - i0)[:, None]
        v = tab[i0] * (1 - w) + tab[i0 + 1] * w
        u, w2 = q @ x - v[:, 2], q @ z - v[:, 3]
        rho = ((np.abs(u) / v[:, 0]) ** n + (np.abs(w2) / v[:, 1]) ** n) ** (1 / n); l = np.hypot(u, w2)
        dr = np.where(rho < .2, -np.minimum(v[:, 0], v[:, 1]) * .8, l * (1 - 1 / np.maximum(rho, 1e-3)))
        dc = np.maximum(t0 - s, s - t1)
        return -smin(-dr, -dc, k)
    ends = np.array([a + d * t + x * o + z * c for t, _, _, o, c in st]); m = st[:, 1:3].max()
    return Shape(f, ends.min(0) - m, ends.max(0) + m)

class Field:
    def __init__(s): s.items = []; s.names = []
    def lab(s, name):
        if name not in s.names: s.names.append(name)
        return s.names.index(name)
    def add(s, shape, name, bone='auto', k=.0, both=False):
        """name = materiale; bone = regola dei pesi (osso fisso oppure 'auto'...)."""
        key = f'{name}|{bone}'
        s.items.append((shape, s.lab(key), k))
        if both: s.add(shape.mirror(), name, bone[:-1] + 'L' if bone.endswith('_R') else bone, k)
        return shape
    def eval(s, p, labels=False, pad=.05):
        p = p.astype(np.float32); d = np.full(len(p), .5, np.float32); lb = np.zeros(len(p), np.int16)
        for sh, l, k in s.items:
            i = np.flatnonzero(((p > sh.lo - pad) & (p < sh.hi + pad)).all(1))
            if not len(i): continue
            v = sh(p[i]).astype(np.float32); o = d[i]
            if labels: lb[i] = np.where(v < o, l, lb[i])
            d[i] = smin(o, v, k)
        return (d, lb) if labels else d
    def grid(s, h, margin=.012):
        lo = np.min([x[0].lo for x in s.items], 0) - margin; hi = np.max([x[0].hi for x in s.items], 0) + margin
        n = np.ceil((hi - lo) / h).astype(int) + 1; ax = [lo[i] + np.arange(n[i]) * h for i in range(3)]
        d = np.full(n, .5, np.float32); pad = .05
        for sh, l, k in s.items:
            r = [slice(max(int((sh.lo[i] - pad - lo[i]) / h), 0), int(np.clip((sh.hi[i] + pad - lo[i]) / h + 2, 0, n[i]))) for i in range(3)]
            g = np.stack(np.meshgrid(*[ax[i][r[i]] for i in range(3)], indexing='ij'), -1); sub = d[tuple(r)]
            if not sub.size: continue
            v = np.concatenate([sh(c) for c in np.array_split(g.reshape(-1, 3).astype(np.float32), max(1, sub.size // 400000))]).astype(np.float32).reshape(sub.shape)
            d[tuple(r)] = smin(sub, v, k)
        return d, lo.astype(np.float32)
    def grad(s, p, e=.0012):
        T = np.array([[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]], np.float32)
        g = sum(t[None] * s.eval(p + t * e)[:, None] for t in T)
        return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9)
