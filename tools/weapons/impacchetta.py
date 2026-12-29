"""Porta nel gioco cio' che cuoci.py ha prodotto: JPEG, OBJ, sagome e ritratti. python3 impacchetta.py [nomi]"""
import glob, os, shutil, sys
import numpy as np
from PIL import Image
qui = os.path.dirname(os.path.abspath(__file__))
da = os.environ.get("ARMI_OUT", "/tmp/quacher_armi")
armi, icone = f"{qui}/../../assets/gfx/weapons", f"{qui}/../../assets/gfx/icons"
scelti = sys.argv[1:]
vale = lambda n: not scelti or n in scelti
for f in glob.glob(f"{da}/*_orm.png"):
    n = os.path.basename(f)[:-8]
    if not vale(n):
        continue
    for t, q in (("a", 82), ("n", 77), ("orm", 76)):
        i = Image.open(f"{da}/{n}_{t}.png").convert("RGB")
        if t == "orm" and i.width > 256:
            i = i.resize((i.width // 2, i.height // 2), Image.LANCZOS)
        i.save(f"{armi}/{n}_{t}.jpg", quality=q, optimize=True, subsampling=0 if t == "n" else 2)
    for o in glob.glob(f"{da}/{n}.obj") + glob.glob(f"{da}/{n}_*.obj"):
        shutil.copy(o, armi)
for f in glob.glob(f"{da}/sagoma_*.png"):  # bianca, con i dettagli in tono piu' scuro; 256 x 102
    n = os.path.basename(f)[7:-4]
    if not vale(n):
        continue
    i = Image.open(f).convert("RGBA")
    i = i.crop(i.getbbox())
    k = min(1000 / i.width, 392 / i.height)
    i = i.resize((max(1, round(i.width * k)), max(1, round(i.height * k))), Image.LANCZOS)
    tela = Image.new("RGBA", (1024, 408))
    tela.paste(i, ((1024 - i.width) // 2, (408 - i.height) // 2))
    v = np.asarray(tela.resize((256, 102), Image.LANCZOS)).astype(float) / 255
    lum = v[..., :3].mean(2)
    pieno = v[..., 3] > .5
    a, b = np.percentile(lum[pieno], (8, 80))
    tono = .58 + .42 * np.clip((lum - a) / max(b - a, .01), 0, 1)
    out = np.dstack([tono] * 3 + [v[..., 3]])
    Image.fromarray((out * 255).astype(np.uint8), "RGBA").save(f"{icone}/{n}.png", optimize=True)
for f in glob.glob(f"{da}/ritratto_*.png"):
    if vale(os.path.basename(f)[9:-4]):
        i = Image.open(f).convert("RGBA").resize((512, 256), Image.LANCZOS)
        v = np.asarray(i).astype(float) / 255
        v[..., :3] = np.clip(v[..., :3], 0, 1) ** .8  # piu' chiaro: i pannelli dell'interfaccia sono scuri
        v = np.where(v[..., 3:] > .01, v, 0)
        Image.fromarray((np.round(v * 63) * 4.047).astype(np.uint8), "RGBA").save(f"{icone}/{os.path.basename(f)}", optimize=True)
for c, m in ((armi, 6), (icone, 3)):
    print(c.split("/")[-1], round(sum(os.path.getsize(x) for x in glob.glob(c + "/*.[jp]*g")) / 1e6, 2), "MB (limite", m, ")")
