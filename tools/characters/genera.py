"""Crea gli operatori: forma -> mesh leggera -> UV -> texture cotte -> file .bin. Uso: genera.py [numeri] (tutti se vuoto; 'braccia' = vista in soggettiva)"""
import sys, os, subprocess, struct, time, json
sys.dont_write_bytecode = True
from operatori import *; from mesh import *; from materiali import *
import numba as nb
from PIL import Image
from scipy.ndimage import distance_transform_edt
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '../../assets/gfx/characters'); TMP = os.environ.get('TMPDIR', '/tmp') + '/operatori'; UNIT = 31.111

@nb.njit
def raster(uv, n, tid, bc):
    for k in range(len(uv)):
        a, b, c = uv[k]; ar = (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0])
        if abs(ar) < 1e-12: continue
        for y in range(max(0, int(min(a[1], b[1], c[1]) * n - 1)), min(n, int(max(a[1], b[1], c[1]) * n) + 2)):
            for x in range(max(0, int(min(a[0], b[0], c[0]) * n - 1)), min(n, int(max(a[0], b[0], c[0]) * n) + 2)):
                px, py = (x + .5) / n, (y + .5) / n
                u = ((px-a[0])*(c[1]-a[1]) - (py-a[1])*(c[0]-a[0])) / ar; v = ((b[0]-a[0])*(py-a[1]) - (b[1]-a[1])*(px-a[0])) / ar
                e = max(-min(u, v, 1-u-v), 0.)
                if e < .02 and (tid[y, x] < 0 or e == 0): tid[y, x] = k; bc[y, x, 0] = u; bc[y, x, 1] = v

norm = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)

def light_mesh(parts, name, zoom, face):
    D = f'{TMP}/{name}'; os.makedirs(D, exist_ok=True); hi = []; save = lambda n, a, t: np.ascontiguousarray(a, t).tofile(f'{D}/{n}')
    for i, (f, h, k, dens) in enumerate(parts):
        v, t = surface(f, h); hi.append((v, weights(f, v, t, h))); save(f'v{i}', v, '<f4'); save(f't{i}', t, '<i4'); save(f'w{i}', np.round(dens(v) * 7), 'i1')
    json.dump(dict(pezzi=[(p[2], z) for p, z in zip(parts, zoom)], viso=face), open(f'{D}/info.json', 'w'))
    r = subprocess.run(['blender', '-b', '--python-exit-code', '1', '--python', f'{HERE}/semplifica.py', '--', D], capture_output=True, text=True)
    if r.returncode: sys.exit(r.stdout[-3000:] + r.stderr[-3000:])
    get = lambda n, t, *s: np.fromfile(f'{D}/o_{n}', t).reshape(*s)
    return dict(v=get('v', '<f4', -1, 3), t=get('t', '<i4', -1, 3), uv=get('uv', '<f4', -1, 3, 2), piece=get('pezzo', '<i4', -1)), hi

def build(name, parts, tab, size=1024, orm=512, zoom=(1, 1.35, 1.25, 1.25, .5), face=(0, 1.635, .08, 1.35), band_piece=4, budget_cull=True):
    t0 = time.time(); o, hi = light_mesh(parts, name, zoom, face); V, T, UV, P = o['v'], o['t'], o['uv'], o['piece']
    UV = UV.copy(); UV[..., 1] = 1 - UV[..., 1]      # riga 0 in alto
    fields = [p[0] for p in parts]
    # via i triangoli nascosti dentro altri pezzi
    if budget_cull:
        inside = np.zeros(len(V), bool); vp = np.zeros(len(V), int); vp[T] = P[:, None]
        for i, f in enumerate(fields):
            m = vp != i; inside[m] |= f.eval(V[m]) < -.012
        keep = ~inside[T].all(1); T, UV, P = T[keep], UV[keep], P[keep]
    a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]; fn = np.cross(b - a, c - a); ok = np.linalg.norm(fn, axis=1) > 1e-10; T, UV, P, fn = T[ok], UV[ok], P[ok], fn[ok]
    N = np.zeros_like(V)
    for i in range(3): np.add.at(N, T[:, i], fn)
    N = norm(N); W = np.zeros((len(V), len(BONES)), np.float32); vp = np.zeros(len(V), int); vp[T] = P[:, None]
    for i, (hv, hw) in enumerate(hi):
        m = np.flatnonzero(vp == i)
        if len(m): W[m] = hw[cKDTree(hv).query(V[m])[1]]
    # vertici unici per (posizione, uv)
    key = np.concatenate([T.reshape(-1, 1), np.round(UV.reshape(-1, 2) * 65535).astype(np.int64)], 1); u, inv = np.unique(key, axis=0, return_inverse=True); I = inv.reshape(-1, 3)
    pv, nv, uv, wv = V[u[:, 0]], N[u[:, 0]], (u[:, 1:] / 65535).astype(np.float32), W[u[:, 0]]
    e1, e2 = pv[I[:, 1]] - pv[I[:, 0]], pv[I[:, 2]] - pv[I[:, 0]]; d1, d2 = uv[I[:, 1]] - uv[I[:, 0]], uv[I[:, 2]] - uv[I[:, 0]]; det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]; s = np.where(np.abs(det) < 1e-12, 0, 1 / np.where(det == 0, 1, det))[:, None]
    tg, bt = np.zeros_like(pv), np.zeros_like(pv)
    for i in range(3): np.add.at(tg, I[:, i], (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * s); np.add.at(bt, I[:, i], (e2 * d1[:, :1] - e1 * d2[:, :1]) * s)
    tg = norm(tg - nv * (nv * tg).sum(1, keepdims=True)); hand_ = np.where((np.cross(nv, tg) * bt).sum(1) < 0, -1., 1.)
    # ---- cottura
    tid = np.full((size, size), -1, np.int32); bc = np.zeros((size, size, 2), np.float32); raster(uv[I].astype(np.float64), size, tid, bc)
    ys, xs = np.nonzero(tid >= 0); k = tid[ys, xs]; b_ = bc[ys, xs]; w3 = np.stack([1 - b_.sum(1), b_[:, 0], b_[:, 1]], 1)[:, :, None]
    lerp = lambda at: (at[I[k]] * w3).sum(1).astype(np.float32)
    p, n0, t0_ = lerp(pv), norm(lerp(nv)), norm(lerp(tg)); hd = hand_[I[k][:, 0]]; pc = P[k]
    q, n, lb = p.copy(), n0.copy(), np.empty(len(p), object); lab = np.zeros(len(p), int); wear = np.zeros(len(p), np.float32); cav = wear.copy()
    for i, f in enumerate(fields):
        m = np.flatnonzero(pc == i)
        if not len(m): continue
        x = cast(f, p[m], n0[m], .011 if i == 0 else .008)
        _, l = f.eval(x, True); g = f.grad(x); lab[m] = l; q[m] = x; n[m] = g
        wear[m] = np.clip((f.eval(x - g * .007) + .007) / .0045 - .12, 0, 1); cav[m] = np.clip((.007 - f.eval(x + g * .007)) / .006 - .1, 0, 1)
    ao = occlusion(fields, parts, q, n)
    col, R, M = np.zeros((len(p), 3), np.float32), np.zeros(len(p), np.float32), np.zeros(len(p), np.float32); nn = n.copy()
    for i, f in enumerate(fields):
        for l, full in enumerate(f.names):
            m = np.flatnonzero((pc == i) & (lab == l)); mat, bone = full.split('|')
            if not len(m): continue
            kind, cs = tab[mat]; x, g = q[m], n[m]
            col[m], R[m], M[m] = paint(kind, cs, x, g, wear[m], cav[m], (.0008, -.0004))
            tt = norm(np.cross(g, A(.31, .87, .39))); bb = np.cross(g, tt); e = .0008; h0 = height(kind, x, bone)
            nn[m] = norm(g - tt * ((height(kind, x + tt * e, bone) - h0) / e)[:, None] - bb * ((height(kind, x + bb * e, bone) - h0) / e)[:, None])
    col *= (.62 + .38 * ao)[:, None]
    b0 = np.cross(n0, t0_) * hd[:, None]; ts = np.stack([(nn * t0_).sum(1), -(nn * b0).sum(1), (nn * n0).sum(1)], 1); ts[:, 2] = np.maximum(ts[:, 2], .15); ts = norm(ts)
    def image(v, res, fill_):
        im = np.zeros((size, size, v.shape[1]), np.float32) + np.array(fill_, np.float32); im[ys, xs] = v; mask = np.zeros((size, size), bool); mask[ys, xs] = True
        j = distance_transform_edt(~mask, return_distances=False, return_indices=True); im = im[j[0], j[1]]
        im = Image.fromarray(np.clip(im * 255 + .5, 0, 255).astype(np.uint8)); return im.resize((res, res), Image.LANCZOS) if res != size else im
    path = f'{OUT}/{name}'
    image(col, size, (.3, .3, .3)).save(path + '_a.jpg', quality=86); image(ts * .5 + .5, size, (.5, .5, 1)).save(path + '_n.jpg', quality=85, subsampling=0 if size <= 512 else 2)
    image(np.stack([ao, R, M], 1), orm, (1, .8, 0)).save(path + '_orm.jpg', quality=85, subsampling=0)
    # ---- file: X destra, unita' di gioco, triangoli antiorari visti da fuori
    order = np.argsort(P == band_piece, kind='stable'); I = I[order]; body = int((P != band_piece).sum()); wi, ww = top4(wv)
    out = [b'QOP1', struct.pack('<4H', len(BONES), len(pv), len(I), body)]
    for j, par in zip(JOINT, PARENT): out.append(struct.pack('<4h', par, *np.round(j * UNIT * 500).astype(int)))
    rec = np.zeros(len(pv), np.dtype([('p', '<i2', 3), ('uv', '<u2', 2), ('n', 'i1', 3), ('t', 'i1', 4), ('b', 'u1', 4), ('w', 'u1', 4)]))
    rec['p'] = np.round(pv * UNIT * 500); rec['uv'] = np.round(uv * 65535); rec['n'] = np.round(nv * 127); rec['t'][:, :3] = np.round(tg * 127); rec['t'][:, 3] = hand_ * 127; rec['b'] = wi; rec['w'] = ww
    open(path + '.bin', 'wb').write(b''.join(out) + rec.tobytes() + I.astype('<u2').tobytes())
    if name == 'op0':  # base da modificare a mano (X specchiata, come negli altri .obj)
        q = pv * UNIT * [-1, 1, 1]; m = nv * [-1, 1, 1]
        with open(f'{HERE}/../../assets/models/templates/operatore.obj', 'w') as o:
            o.write('# Operatore 0, posa di partenza. Vedi assets/gfx/characters/LEGGIMI.txt\n' + ''.join('v %.3f %.3f %.3f\n' % tuple(a) for a in q) + ''.join('vt %.4f %.4f\n' % (a, 1 - b) for a, b in uv) + ''.join('vn %.3f %.3f %.3f\n' % tuple(a) for a in m) + 'usemtl op0\n' + ''.join('f ' + ' '.join(f'{k}/{k}/{k}' for k in (a + 1, c + 1, b + 1)) + '\n' for a, b, c in I))
    print(f'{name}: {len(I)} triangoli, {len(pv)} vertici, copertura {len(p)/size/size:.0%}, {time.time()-t0:.0f}s, KB', [os.path.getsize(path + x) // 1024 for x in ('.bin', '_a.jpg', '_n.jpg', '_orm.jpg')], flush=True)

def cast(f, p, n, reach):
    """Raggio dalla mesh leggera alla forma vera, lungo la normale; se manca, punto piu' vicino."""
    t = np.full(len(p), reach, np.float32)
    for k in (.5, .2, -1.01):  # partenza dentro un'altra forma: parto piu' vicino, o rinuncio
        t[f.eval(p + n * t[:, None]) < .0002] = reach * k
    on = t > -reach
    for _ in range(14):
        i = np.flatnonzero(on); d = f.eval(p[i] + n[i] * t[i, None]); t[i] -= d * .8; on[i] = (d > .0002) & (t[i] > -reach)
    x = p + n * t[:, None]; miss = np.flatnonzero(t <= -reach); y = p[miss]
    for _ in range(3): y = y - np.clip(f.eval(y), -.01, .01)[:, None] * f.grad(y)
    x[miss] = y
    return x

def occlusion(fields, parts, p, n):
    """Luce ambientale: 40 direzioni, campo di distanza su griglia grossa."""
    h = .008; gs = [f.grid(h, .03) for f in fields]; rng = np.random.default_rng(3); d = norm(rng.standard_normal((40, 3))).astype(np.float32); o = np.zeros(len(p), np.float32); tot = o.copy()
    def dist(x):
        r = np.full(len(x), .5, np.float32)
        for g, lo in gs: r = np.minimum(r, map_coordinates(g, ((x - lo) / h).T, order=1, mode='constant', cval=.5))
        return r
    for v in d:
        c = n @ v; vv = np.where(c[:, None] < 0, -v, v); c = np.abs(c); free = np.ones(len(p), np.float32)
        for s in (.02, .05, .10, .18): free = np.minimum(free, np.clip(dist(p + n * .004 + vv * s) / (s * .45), 0, 1))
        o += free * c; tot += c
    return np.clip(o / tot, 0, 1) ** .9

def joints_density(v):
    r = np.zeros(len(v))
    for j, w in ((KNEE, .07), (E_, .07), (S, .09), (W, .05)):
        for m in (1, -1): r = np.maximum(r, np.exp(-(np.linalg.norm(v - j * A(m, 1, 1), axis=1) / w) ** 2))
    return r * .8

def face_density(v): return np.where((v[:, 2] > .05) & (np.abs(v[:, 1] - 1.63) < .07), .3, 0)

if __name__ == '__main__':
    todo = sys.argv[1:] or [str(i) for i in range(8)] + ['braccia']
    flat = lambda v: np.zeros(len(v))
    for x in todo:
        if x == 'braccia':
            f = Field(); arm(f, 'giacca'); hands = gloves(); sleeve = Field()
            for it in f.items: sleeve.items.append(it)
            sleeve.names = f.names
            build('braccia', [(sleeve, .004, 1500, joints_density), (hands[0], .0022, 1700, flat), (hands[1], .0022, 1700, flat)], TAVOLE[0], 1024, 512, (.8, 1.5, 1.5), (0, 0, 0, 1), 99, False)
            continue
        i = int(x); body, head, hr, hl, bd = OPERATORI[i]()
        build(f'op{i}', [(body, .006, 4050, joints_density), (head, .0026, 1900, face_density), (hr, .003, 420, flat), (hl, .003, 420, flat), (bd, .005, 90, flat)], TAVOLE[i])
