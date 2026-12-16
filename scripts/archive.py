"""Repack the reviewed Commons PNGs. Requires Pillow; optional local source directory."""

import hashlib
import io
from pathlib import Path
import struct
import sys
from urllib.request import urlopen

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "apps/web/anatomy/archive"
# Figure, Commons description revision reviewed, original PNG SHA-256.
PLATES = [
    (378, 1301250214, "663a8a26e3e5108c3118ce45e87a5eeb2f82a0a933828371e5fddd97d55bccb9"),
    (385, 1054303657, "dc510793de7223068d351a417379e862c0ee3d7f0a2f60be2f32366e089171dc"),
    (409, 1278143069, "a2c62b5ae23e6c61906cf1cf4f15653bb224313689f9b430a99abe6017d82a8d"),
    (417, 1278143234, "d93bb38f4f86fc65360c3e6e44a7d2fd31fb3f3ff69188d9d8ab6147d8a64443"),
    (432, 1086309505, "5b48caf3ac5e62406793c9c824bca6e52f01ad5f0d4f12789b49d2f1deb536b6"),
    (441, 1278143794, "bff29da59843883f0c94d7a5d995381f4afd66fe02d67090d360e4cd6a0ff204"),
    (1120, 1278139159, "8ead4852e0d6d34b690c6bc2b73eb477b1964862ebde786b5fb9965318e506fa"),
]


def pack(number, expected):
    name = f"Gray{number}.png"
    if len(sys.argv) > 1:
        data = (Path(sys.argv[1]) / name).read_bytes()
    else:
        key = hashlib.md5(name.encode(), usedforsecurity=False).hexdigest()
        url = f"https://upload.wikimedia.org/wikipedia/commons/{key[0]}/{key[:2]}/{name}"
        with urlopen(url, timeout=30) as response:
            data = response.read()
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"{name} differs from reviewed source")
    image = Image.open(io.BytesIO(data))
    if image.mode != "P" or "transparency" in image.info:
        rgba = image.convert("RGBA")
        paper = Image.new("RGB", image.size, "white")
        paper.paste(rgba, mask=rgba.getchannel("A"))
        image = paper.quantize(256)
    palette = bytes(image.getpalette()).ljust(768, b"\0")
    return struct.pack("<HH", *image.size) + palette + image.tobytes()


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    credit = """# Regional anatomy archive

Henry Gray, *Anatomy of the Human Body*, 20th edition (1918).
Illustrations credited by Wikimedia Commons to Henry Vandyke Carter (1831–1897).
Each linked description documents public domain status: PD-scan of
PD-old-100-expired (author dead over 100 years; US copyright expired).

Original dimensions and printed labels retained. Indexed RGB, up to 256
colors; full-color originals reduced to this palette size. The viewing notes
and detail framing are editorial additions. Run `python3 scripts/archive.py`
with Pillow to rebuild from hash-checked originals.

"""
    for number, revision, digest in PLATES:
        (OUT / f"{number}.idx").write_bytes(pack(number, digest))
        credit += f"- [Gray{number}.png](https://commons.wikimedia.org/w/index.php?title=File:Gray{number}.png&oldid={revision})\n"
    (OUT / "README.md").write_text(credit)
