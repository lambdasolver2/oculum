"""Rebuild the teaching film with Python 3 and Pillow. See anatomy/radiograph/README.md."""

import hashlib
import io
from pathlib import Path
from urllib.request import Request, urlopen

from PIL import Image

URL = "https://upload.wikimedia.org/wikipedia/commons/c/c8/Chest_Xray_PA_3-8-2010.png"
SHA256 = "a43431b089a6dfab031c10eceef6c821e4f326913bf9015f73f4a1f0446d2be1"
OUT = Path(__file__).resolve().parents[1] / "apps/web/anatomy/radiograph/chest.gray"

request = Request(URL, headers={"User-Agent": "OculumTeachingAtlas/1.0 (educational image import)"})
with urlopen(request, timeout=60) as response:
    source = response.read()
if hashlib.sha256(source).hexdigest() != SHA256:
    raise ValueError("Source changed; review pixels, licensing and landmark positions")

with Image.open(io.BytesIO(source)) as original:
    film = original.convert("L")
    # Remove the entire lettered marker outside the thorax before resampling.
    film.paste(0, (1986, 0, 2128, 239))
    film = film.resize((1080, 876), Image.Resampling.LANCZOS)
    OUT.write_bytes(film.tobytes())
