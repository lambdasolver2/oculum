# Normal PA chest teaching film

Stillwaterising, [Chest Xray PA 3-8-2010.png](https://commons.wikimedia.org/wiki/File:Chest_Xray_PA_3-8-2010.png),
Wikimedia Commons, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
The [description revision](https://commons.wikimedia.org/w/index.php?title=File:Chest_Xray_PA_3-8-2010.png&oldid=855679536)
identifies the projection as PA and categorizes it under “X-rays of normal chest.”
This is a teaching example, not an independent clinical interpretation.

Run `python3 scripts/radiograph.py` with Pillow installed. The script pins the
[original PNG](https://upload.wikimedia.org/wikipedia/commons/c/c8/Chest_Xray_PA_3-8-2010.png)
by SHA-256, masks the lettered marker above the left shoulder and downsamples
the 2412 × 1956 image. `chest.gray` contains only 1080 × 876 unsigned 8-bit
grayscale samples, row-major from the top left. No headers or metadata.
The original L marker was on the viewer's right. No rotation or mirroring.
Side labels and approximate teaching landmarks are separate UI overlays.
