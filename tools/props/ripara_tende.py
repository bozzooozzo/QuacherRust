"""Toglie dalle tende i riquadri neri che la cottura dell'occlusione lascia sui teli doppi: li copre con il telo
subito sopra o sotto (le righe sono verticali). Da lanciare dopo genera.sh: python3 tools/props/ripara_tende.py"""
from pathlib import Path
import numpy as np
from PIL import Image
from scipy.ndimage import label, find_objects
D = Path(__file__).parent / '../../assets/gfx/props'
ZONA = (.2975, .748, .545, .9985)  # le due tende nell'atlante `strada`: sinistra, alto, destra, basso (0..1)
META = .8496  # dove finisce la verde e comincia la rossa
img = {s: np.array(Image.open(D / f'strada_{s}.jpg')) for s in ('a', 'n', 'orm')}
n = img['orm'].shape[0]; x0, y0, x1, y1 = (int(v * n) for v in ZONA)
nero = np.zeros((n, n), bool); nero[y0:y1, x0:x1] = (img['orm'][y0:y1, x0:x1, 0] < 110) & (img['orm'][y0:y1, x0:x1, 1] > 150)
quanti = 0
for sy, sx in find_objects(label(nero)[0]):
    h, w = sy.stop - sy.start, sx.stop - sx.start
    if not (3 < h < 60 and 6 < w < 60): continue
    a, b, l, r = sy.start - 3, sy.stop + 3, sx.start - 3, sx.stop + 3; alto = b - a
    fine = int(META * n) if a < META * n else y1
    su = b if b + alto < fine and not nero[b:b + alto, l:r].any() else a - alto
    for s, im in img.items():
        k = im.shape[0] // n; im[a * k:b * k, l * k:r * k] = im[su * k:(su + alto) * k, l * k:r * k]
    quanti += 1
print(quanti, 'riquadri')
if quanti:
    for s, im in img.items(): Image.fromarray(im).save(D / f'strada_{s}.jpg', quality=87)
