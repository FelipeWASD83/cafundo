"""Contact sheet of photos, to look at many at once:  python tools/art/sheet.py OUT.jpg WIDE_EACH COLUMNS a.png b.png ..."""
import sys

from PIL import Image

out, wide, columns, files = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:]
cells = [Image.open(f).convert("RGB") for f in files]
cells = [c.resize((wide, round(c.height * wide / c.width)), Image.LANCZOS) for c in cells]
high = max(c.height for c in cells)
rows = -(-len(cells) // columns)
sheet = Image.new("RGB", (columns * (wide + 8), rows * (high + 8)), "white")
for n, c in enumerate(cells):
    sheet.paste(c, (n % columns * (wide + 8), n // columns * (high + 8)))
sheet.save(out, quality=88)
