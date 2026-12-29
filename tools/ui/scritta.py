"""La scritta "Quacher": lettere di Sofia Sans, con la coda della Q rifatta come un taglio dritto che scende sotto la riga."""
import re, sys
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen

font = TTFont("../../assets/fonts/SofiaSansExtraCondensed-ExtraBold.ttf")
glyphs, cmap = font.getGlyphSet(), font.getBestCmap()
x, paths = 0, []
for c in "Ouacher":
    pen = SVGPathPen(glyphs)
    glyphs[cmap[ord(c)]].draw(TransformPen(pen, (1, 0, 0, -1, x, 700)))
    paths.append(pen.getCommands())
    x += glyphs[cmap[ord(c)]].width - 6
o = glyphs[cmap[ord("O")]].width
tail = f"M{o*0.50:.0f} 530h{o*0.30:.0f}l{o*0.34:.0f} 300h-{o*0.30:.0f}z"
print(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="20 20 {x-20:.0f} 830" fill="#fff"><path d="{" ".join(paths)}"/>'
      f'<path d="{tail}"/></svg>')
