"""Provino: ogni materiale affiancato 2x2, illuminato di taglio.  python3 foglio.py out.jpg [nome ...]"""
import sys
from base import *
from genera import M

def lit(name):
    a, n, o = (cv2.imread(f"{OUT}/{name}_{s}.jpg")[..., ::-1] / 255. for s in ("a", "n", "orm"))
    size = a.shape[0]; o = cv2.resize(o, (size, size))
    n = n * 2 - 1; l = np.array([-.55, .5, .67]); l /= np.linalg.norm(l)
    c = a**2.2 * (np.clip(n @ l, 0, 1) * 1.25 + .35 * o[..., 0])[..., None]
    h = l + [0, 0, 1]; h /= np.linalg.norm(h)
    r = np.clip(o[..., 1], .1, 1) ** 4; d = np.clip(n @ h, 0, 1) ** 2 * (r - 1) + 1
    c += (r / (12 * d * d) * .04)[..., None]
    return np.clip(c, 0, 1) ** (1 / 2.2)

if __name__ == "__main__":
    names, tiles = sys.argv[2:] or list(M), []
    for name in names:
        t = cv2.resize(np.tile(lit(name), (2, 2, 1)).astype(np.float32), (640, 640), interpolation=cv2.INTER_AREA)
        t = np.ascontiguousarray((t * 255).astype(np.uint8)); cv2.putText(t, name, (8, 24), 0, .7, (255, 255, 0), 2); tiles.append(t)
    w = min(3, len(tiles)); tiles += [np.zeros_like(tiles[0])] * (-len(tiles) % w)
    cv2.imwrite(sys.argv[1], np.vstack([np.hstack(tiles[k:k + w]) for k in range(0, len(tiles), w)])[..., ::-1])
