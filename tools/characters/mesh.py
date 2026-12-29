"""Mesh dai campi: superficie, pesi delle ossa."""
from corpo import *
from skimage.measure import marching_cubes
from scipy.sparse import coo_matrix, diags
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree

def surface(f, h):
    d, lo = f.grid(h); v, t, _, _ = marching_cubes(d, 0, spacing=(h, h, h), gradient_direction='ascent'); v = (v + lo).astype(np.float32)
    # via le bolle chiuse all'interno e i frammenti
    n, c = connected_components(coo_matrix((np.ones(len(t) * 2), (np.r_[t[:, 0], t[:, 1]], np.r_[t[:, 1], t[:, 2]])), (len(v), len(v))), directed=False)
    vol = np.bincount(c[t[:, 0]], np.einsum('ij,ij->i', v[t[:, 0]], np.cross(v[t[:, 1]], v[t[:, 2]])), n); vol *= np.sign(vol[np.abs(vol).argmax()])
    t = t[(vol > 3e-6)[c[t[:, 0]]]]; u, i = np.unique(t, return_inverse=True); v, t = v[u], i.reshape(-1, 3)
    for _ in range(2):
        g = f.grad(v, h * .3); v -= np.clip(f.eval(v), -h, h)[:, None] * g
    a, b, c = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
    if np.einsum('ij,ij->', a, np.cross(b, c)) < 0: t = t[:, ::-1]
    return v, t.astype(np.int32)

def raw_weights(p, rules, lb):
    w = np.zeros((len(p), len(BONES)), np.float32); x, y = p[:, 0], p[:, 1]
    for l, rule in enumerate(rules):
        i = np.flatnonzero(lb == l)
        if not len(i): continue
        q = p[i]; o = np.zeros((len(i), len(BONES)), np.float32); r = rule.split('|')[1]; R = r[-2:] in ('_R', '_L') and r[-1]
        def chain(v, names, ws):  # ws: passaggi 0..1 da un osso al successivo
            left = np.ones(len(v))
            for n, a in zip(names, ws): o[:, B[n]] += left * (1 - a); left = left * a
            o[:, B[names[-1]]] += left
        if r[0] == '=':
            for part in r[1:].split('+'): o[:, B[part]] = 1
        elif r == 'neck': chain(q, ['torace', 'collo', 'testa'], [smooth(1.46, 1.51, q[:, 1]), smooth(1.54, 1.59, q[:, 1])])
        elif r == 'torso':
            chain(q, ['bacino', 'lombi', 'torace', 'collo'], [smooth(.99, 1.12, q[:, 1]), smooth(1.12, 1.28, q[:, 1]), smooth(1.50, 1.545, q[:, 1])])
            leg = smooth(1.0, .84, q[:, 1]); s = smooth(-.012, .012, q[:, 0])
            o *= (1 - leg)[:, None]; o[:, B['cosciaR']] += leg * s; o[:, B['cosciaL']] += leg * (1 - s)
            for sd, sg in (('R', 1), ('L', -1)):
                c = smooth(.05, .15, q[:, 0] * sg) * smooth(1.34, 1.44, q[:, 1]) * .75; o[:, B['torace']] -= np.minimum(c, o[:, B['torace']]); o[:, B['clavicola' + sd]] += c
        elif r[:3] == 'arm':
            q = q * (A(1, 1, 1) if R == 'R' else mx); s = (q - S) @ D1; e = (q - E_) @ unit(D1 + D2); t = (q - E_) @ D2
            chain(q, [n + R for n in ('clavicola', 'braccio', 'avambraccio', 'polso')], [smooth(-.05, .05, s), smooth(-.045, .045, e), smooth(.05, .21, t)])
        elif r[:3] == 'leg':
            h = smooth(1.0, .86, q[:, 1])
            chain(q, ['bacino'] + [n + R for n in ('coscia', 'stinco', 'piede')], [h, smooth(.565, .455, q[:, 1]), smooth(.15, .085, q[:, 1])])
        w[i] = np.maximum(o, 0)
    return w / np.maximum(w.sum(1, keepdims=True), 1e-6)

def weights(f, v, t, h, blur=.026):
    _, lb = f.eval(v, True); w = raw_weights(v, f.names, lb); rigid = np.array([n.split('|')[1][0] == '=' for n in f.names])[lb]
    e = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]); n = len(v)
    M = coo_matrix((np.ones(len(e) * 2, np.float32), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), (n, n)).tocsr()
    M = diags(1 / np.maximum(np.asarray(M.sum(1)).ravel(), 1)) @ M; w0 = w.copy()
    for _ in range(int((blur / h) ** 2)):
        w = M @ w; w[rigid] = w0[rigid]
    return w

def top4(w):
    i = np.argsort(-w, 1)[:, :4]; x = np.take_along_axis(w, i, 1); x /= x.sum(1, keepdims=True); q = np.round(x * 255).astype(int); q[:, 0] += 255 - q.sum(1)
    return i.astype(np.uint8), q.astype(np.uint8)
