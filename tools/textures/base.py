"""Funzioni comuni: rumore periodico, celle, pennelli e salvataggio delle texture piastrellabili."""
import numpy as np, cv2, os
from scipy.spatial import cKDTree

N = 1024
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/gfx/textures")
V, U = np.meshgrid((np.arange(N) + .5) / N, (np.arange(N) + .5) / N, indexing="ij")  # V in basso, U a destra


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def perlin(fx, fy, seed, u=U, v=V):
    """Rumore a gradiente, periodico: fx, fy celle intere per lato. Circa -1..1."""
    r = np.random.default_rng(seed)
    a = r.uniform(0, 2 * np.pi, (fy, fx))
    gx, gy = np.cos(a), np.sin(a)
    x, y = u * fx, v * fy
    xi, yi = np.floor(x).astype(int), np.floor(y).astype(int)
    xf, yf = x - xi, y - yi
    def g(i, j):
        k, l = (yi + j) % fy, (xi + i) % fx
        return gx[k, l] * (xf - i) + gy[k, l] * (yf - j)
    s, t = xf**3 * (xf * (xf * 6 - 15) + 10), yf**3 * (yf * (yf * 6 - 15) + 10)
    a, b = g(0, 0) * (1 - s) + g(1, 0) * s, g(0, 1) * (1 - s) + g(1, 1) * s
    return (a * (1 - t) + b * t) * 1.5


def fbm(fx, fy=None, octaves=5, gain=.5, seed=0, u=U, v=V):
    """Somma di ottave, media 0 e deviazione 1."""
    fy = fy or fx
    out, amp = 0, 1
    for o in range(octaves):
        if max(fx, fy) << o > N // 2: break
        out = out + amp * perlin(fx << o, fy << o, seed * 97 + o, u, v)
        amp *= gain
    return (out - out.mean()) / out.std()


def warp(amount, freq=6, seed=0):
    return U + amount * fbm(freq, octaves=4, seed=seed + 500), V + amount * fbm(freq, octaves=4, seed=seed + 501)


def white(seed, blur=0.0):
    n = np.random.default_rng(seed).standard_normal((N, N)).astype(np.float32)
    if blur: n = gauss(n, blur)
    return n / n.std()


def gauss(x, s):
    p = int(s * 3) + 2
    return cv2.GaussianBlur(np.pad(x.astype(np.float32), [(p, p), (p, p)] + [(0, 0)] * (x.ndim - 2), mode="wrap"), (0, 0), s)[p:-p, p:-p]


def cells(count, seed, u=U, v=V, k=2, grid=None):
    """Celle di Voronoi periodiche: distanze ordinate (in lati di texture) e indice della cella."""
    r = np.random.default_rng(seed)
    if grid:  # griglia mossa: celle piu' regolari
        gx, gy, j = grid
        i = np.arange(gx * gy)
        p = np.stack([(i % gx + .5 + (i // gx % 2) * .5 + r.uniform(-j, j, len(i))) / gx, (i // gx + .5 + r.uniform(-j, j, len(i))) / gy], 1) % 1
    else:
        p = r.uniform(0, 1, (count, 2))
    d, i = cKDTree(p, boxsize=1).query(np.stack([u % 1 % 1, v % 1 % 1], -1).reshape(-1, 2), k=k)
    return d.reshape(N, N, k), i.reshape(N, N, k)


def rgb(*c):
    return np.array(c, float) / 255


def mix(a, b, m):
    m = m[..., None] if np.ndim(m) == 2 else m
    return a * (1 - m) + b * m


def tone(color, x):
    """Schiarisce o scurisce un colore di una frazione x."""
    return np.clip(color * (1 + x[..., None]), 0, 1)


def flat(color):
    return np.broadcast_to(np.array(color, float), (N, N, 3)).copy()


def blur_wrap_lines(draw, passes=1):
    """Chiama draw(img, dx, dy) sui nove riquadri vicini, cosi' cio' che esce da un lato rientra dall'altro."""
    img = np.zeros((N, N), np.float32)
    for dx in (-N, 0, N):
        for dy in (-N, 0, N): draw(img, dx, dy)
    return img


def cracks(count, seed, width=1.0, length=60, wander=.35):
    """Crepe: spezzate che vagano, con rami. 0..1."""
    r = np.random.default_rng(seed)
    paths = []
    for _ in range(count):
        p, a = r.uniform(0, N, 2), r.uniform(0, 2 * np.pi)
        stack = [(p, a, length)]
        while stack:
            p, a, n = stack.pop()
            pts = [p.copy()]
            for _ in range(int(n)):
                a += r.normal(0, wander); p = p + np.array([np.cos(a), np.sin(a)]) * r.uniform(3, 8)
                pts.append(p.copy())
                if n > 12 and r.random() < .03: stack.append((p.copy(), a + r.choice([-1, 1]) * r.uniform(.5, 1.2), n * .4))
            paths.append(np.array(pts))
    def draw(img, dx, dy):
        for q in paths: cv2.polylines(img, [np.round((q + [dx, dy]) * 16).astype(np.int32)], False, 1.0, max(1, round(width)), cv2.LINE_AA, 4)
    return np.clip(gauss(blur_wrap_lines(draw), .6) * 1.3, 0, 1)


def grid_lines(count, width, axis, offset=0.0, wobble=None):
    """Distanza (0..1 = dentro la fuga) da linee regolari; width in lati di texture."""
    x = (U if axis == "u" else V) + (0 if wobble is None else wobble)
    d = np.abs((x * count + offset) % 1 - .5)
    return smooth(.5 - width * count, .5 - width * count * .45, d)


def rust_color(seed):
    a, b = fbm(5, octaves=7, gain=.65, seed=seed), fbm(24, octaves=4, gain=.6, seed=seed + 1)
    c = mix(flat(rgb(72, 46, 34)), rgb(118, 74, 48), smooth(-1.2, 1.2, a))
    return np.clip(mix(c, rgb(146, 100, 66), smooth(.4, 2.2, b) * .7), 0, 1)


def save(name, color, height, rough, metal=0.0, scale=1.0, ao=1.0, size=N, orm=512, q=(87, 82, 80), cavity=.25):
    """height in millimetri (la texture copre 4 m); scale rinforza la normale."""
    color = np.clip(color, 0, 1); height = np.broadcast_to(height, (N, N)).astype(np.float32)
    px = 4000 / N
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) / (2 * px) * scale
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) / (2 * px) * scale  # y dell'immagine in basso
    n = np.stack([-dx, dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    occ = np.zeros((N, N), np.float32)
    for s in (3, 9, 24): occ += np.clip((gauss(height, s) - height) / (s * px * .9), 0, 1)
    occ = np.clip(1 - occ * .8 * ao, .12, 1)
    color = color * (1 - cavity * (1 - occ))[..., None]
    o = np.stack([occ, np.broadcast_to(np.clip(rough, .04, 1), (N, N)), np.broadcast_to(np.clip(metal, 0, 1), (N, N))], -1)
    os.makedirs(OUT, exist_ok=True)
    for suffix, img, side, quality in (("a", color, size, q[0]), ("n", n * .5 + .5, size, q[1]), ("orm", o, min(orm, size), q[2])):
        img = img.astype(np.float32)
        if side != N: img = cv2.resize(img, (side, side), interpolation=cv2.INTER_AREA)
        cv2.imwrite(f"{OUT}/{name}_{suffix}.jpg", (np.clip(img, 0, 1) * 255 + .5).astype(np.uint8)[..., ::-1], [cv2.IMWRITE_JPEG_QUALITY, quality])
