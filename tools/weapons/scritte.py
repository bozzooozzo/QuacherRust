"""Scritte discrete delle armi: PNG con alfa, lette dai materiali. python3 scritte.py"""
import os, re
from PIL import Image, ImageDraw, ImageFont
qui = os.path.dirname(os.path.abspath(__file__))
fuori = os.environ.get("ARMI_OUT", "/tmp/quacher_armi") + "/scritte"
os.makedirs(fuori, exist_ok=True)
for file in ("modelli.py", "oggetti.py"):
    for t in re.findall(r'(?:\(|lattina.*, )"([^"]+)", (?:-1|0|1|True|False)\b', open(f"{qui}/{file}").read()):
        f = ImageFont.truetype(f"{qui}/../../assets/fonts/Rajdhani-Bold.ttf", 96)
        x0, y0, x1, y1 = f.getbbox(t)
        i = Image.new("RGBA", (x1 - x0 + 8, y1 - y0 + 8), (255, 255, 255, 0))
        ImageDraw.Draw(i).text((4 - x0, 4 - y0), t, (255, 255, 255, 255), f)
        i.save(f"{fuori}/{''.join(c if c.isalnum() else '_' for c in t)}.png")
