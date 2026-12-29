"""Ricompone Sofia Sans (OFL) dai pacchetti npm @fontsource/sofia-sans-semi-condensed e -extra-condensed (6.0.0).
Uso: python3 caratteri.py <cartella con i due pacchetti estratti> (servono fonttools e brotli).
Unisce latino, latino esteso e cirillico. Le forme cirilliche di base sono bulgare: qui si usano quelle russe."""
import sys, tempfile, os
from fontTools import merge, ttLib

FONTS = [("sofia-sans-semi-condensed", 500, "SofiaSansSemiCondensed-Medium"), ("sofia-sans-semi-condensed", 700, "SofiaSansSemiCondensed-Bold"),
         ("sofia-sans-extra-condensed", 800, "SofiaSansExtraCondensed-ExtraBold")]

def russian(font):
    table = font["GSUB"].table
    swap = {}
    for record in table.FeatureList.FeatureRecord:
        if record.FeatureTag == "locl":
            for i in record.Feature.LookupListIndex:
                for sub in table.LookupList.Lookup[i].SubTable:
                    swap.update(getattr(getattr(sub, "ExtSubTable", sub), "mapping", {}))
    for sub in font["cmap"].tables:
        sub.cmap = {code: swap.get(name, name) for code, name in sub.cmap.items()}

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/fonts")
with tempfile.TemporaryDirectory() as tmp:
    for family, weight, name in FONTS:
        parts = []
        for subset in ("latin", "latin-ext", "cyrillic"):
            font = ttLib.TTFont(f"{sys.argv[1]}/fontsource-{family}-6.0.0/package/files/{family}-{subset}-{weight}-normal.woff2")
            if subset == "cyrillic": russian(font)
            font.flavor = None
            for tag in ("GSUB", "GDEF", "STAT"):
                if tag in font: del font[tag]
            parts.append(f"{tmp}/{subset}.ttf")
            font.save(parts[-1])
        merge.Merger().merge(parts).save(f"{out}/{name}.ttf")
