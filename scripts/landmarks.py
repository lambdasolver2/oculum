"""Snap teaching landmarks (mm, +X left, +Y superior, +Z anterior) to Z-Anatomy.

Run from the repo root after pack-detail.py. Only the generated table at the
end of landmarks.rs is replaced. Coordinates refer to this atlas, not patients.
"""
import gzip
import json
from pathlib import Path

import numpy as np


def skeleton(detail=True):
    root = Path("apps/web/anatomy")
    parts = json.loads((root / "catalog.json").read_text())["parts"]
    base = 1
    if detail:
        root /= "detail"
        base += len(parts)
        parts = json.loads((root / "catalog.json").read_text())
    raw = gzip.decompress((root / "skeletal.mesh").read_bytes())
    offset = 0
    for i, part in enumerate(parts):
        if part["layer"] != 0:
            continue
        n = part["vertexCount"]
        v = np.frombuffer(raw, "<f4", n * 6, offset).reshape(n, 6)
        offset += n * 24
        assert np.all(v[:, 5].view("<u4") == base + i)
        yield part, v[:, :3].astype(float) * 1000


def paired(single, bilateral):
    return {
        **single,
        **{f"{name} · {side}": (x * sign, y, z)
           for name, (x, y, z) in bilateral.items()
           for side, sign in (("L", 1), ("R", -1))},
    }


# Vertebral tilt varies considerably. Specify each level separately rather
# than scaling a copy of L3. Openings are labelled at their bony margins.
lumbar = [
    # body, upper/lower endplates, canal, pedicle, lamina, superior/inferior
    # articular processes, pars interarticularis, mammillary process
    [(0,1119,10),(0,1130,-8),(0,1103,-8),(0,1119,-27),
     (10,1115,-31),(6,1105,-42),(13,1119,-43),(12,1086,-38),(14,1103,-41),(18,1118,-55)],
    [(0,1085,15),(0,1097,-3),(0,1070,-3),(0,1086,-21),
     (10,1084,-25),(6,1072,-38),(13,1093,-35),(13,1056,-37),(15,1074,-38),(19,1089,-49)],
    [(0,1049,19),(0,1063,2),(0,1034,2),(0,1051,-17),
     (11,1051,-22),(6,1044,-36),(14,1060,-30),(15,1029,-39),(17,1044,-36),(20,1059,-44)],
    [(0,1016,17),(0,1029,0),(0,1001,0),(0,1017,-22),
     (12,1020,-25),(7,1013,-41),(17,1031,-31),(20,1000,-43),(21,1014,-39),(24,1028,-45)],
    [(0,977,9),(0,994,-10),(0,965,-10),(0,985,-28),
     (14,990,-33),(8,986,-48),(20,1003,-34),(21,970,-49),(24,986,-43),(29,1000,-46)],
]

# Endplate heights, posterior body margin (z), lamina (y,z),
# superior articular process (x,y,z).
levels = {
    "C3": (1516,1503,-16,1507,-30,20,1517,-17),
    "C4": (1500,1487,-17,1493,-29,21,1503,-18),
    "C5": (1485,1471,-18,1479,-29,21,1489,-18),
    "C6": (1468,1454,-21,1465,-33,22,1475,-22),
    "C7": (1453,1439,-26,1451,-37,20,1462,-26),
    "T1": (1443,1426,-33,1437,-44,19,1450,-32),
    "T2": (1425,1406,-40,1419,-52,16,1434,-39),
    "T3": (1404,1383,-48,1398,-61,14,1416,-48),
    "T4": (1382,1362,-56,1376,-68,14,1394,-60),
    "T5": (1358,1337,-62,1350,-75,14,1371,-67),
    "T6": (1332,1311,-63,1325,-79,13,1342,-72),
    "T7": (1305,1284,-63,1296,-79,14,1313,-76),
    "T8": (1279,1257,-61,1266,-79,14,1282,-77),
    "T9": (1251,1228,-59,1236,-74,15,1253,-72),
    "T10": (1224,1200,-52,1207,-69,14,1223,-67),
    "T11": (1195,1169,-45,1173,-61,14,1190,-57),
    "T12": (1165,1138,-36,1136,-51,14,1160,-53),
}


def vertebra(level, v):
    x, _, z = v.T
    transverse = v[x.argmax()]
    spinous = v[z.argmin()]
    if level.startswith("L"):
        body, upper, lower, rim, pedicle, lamina, sup, inf, pars, mammillary = lumbar[int(level[1:])-1]
        extra = {"Inferior articular process": inf, "Pars interarticularis": pars,
                 "Mammillary process": mammillary}
    else:
        high, low, back, ly, lz, sx, sy, sz = levels[level]
        cervical = level.startswith("C")
        center = (high + low) / 2
        depth = z.max() - (7 if cervical else 14)
        body, upper, lower = (0,center,z.max()), (0,high,depth), (0,low,depth)
        rim, lamina, sup = (0,center,back), (8,ly,lz), (sx,sy,sz)
        pedicle = (14 if cervical else 10, center+5, back-3)
        extra = {}
    return paired({
        "Vertebral body": body, "Superior endplate": upper, "Inferior endplate": lower,
        "Vertebral foramen": rim, "Spinous process": spinous,
    }, {
        "Pedicle": pedicle, "Lamina": lamina, "Transverse process": transverse,
        "Superior articular process": sup, **extra,
    })


axial = {
    "Atlas (C1)": paired({
        "Anterior tubercle": (0,1541,3), "Facet for dens": (0,1543,-5),
        "Posterior tubercle": (0,1539,-46), "Posterior arch": (10,1543,-37),
    }, {
        "Lateral mass": (13,1542,-16), "Transverse process": (43,1540,-15),
        "Superior articular facet": (18,1549,-14), "Inferior articular facet": (20,1535,-14),
        "Transverse foramen": (27,1542,-13), "Vertebral artery groove": (19,1543,-29),
    }),
    "Axis (C2)": paired({
        "Dens": (0,1551,-9), "Anterior facet of dens": (0,1542,-3),
        "Posterior facet of dens": (0,1543,-15), "Vertebral body": (0,1524,0),
        "Inferior endplate": (0,1519,-7), "Spinous process": (0,1512,-52),
    }, {
        "Lamina": (9,1523,-33), "Transverse process": (27,1519,-13),
        "Superior articular facet": (16,1535,-11), "Inferior articular process": (18,1516,-27),
    }),
    "Sacrum": paired({
        "Promontory": (0,947,-4), "Base": (0,957,-20), "Sacral canal": (0,953,-41),
        "Median sacral crest": (0,908,-93), "Sacral hiatus": (0,882,-91),
        "Apex": (0,866,-81), "Pelvic surface": (0,924,-48),
    }, {
        "Sacral ala": (46,963,-34), "Auricular surface": (57,944,-30),
        "Superior articular process": (22,979,-39), "Sacral cornu": (9,875,-91),
    }),
    "Coccyx": paired({"Base": (0,856,-78), "Apex": (0,830,-73)},
                     {"Coccygeal cornu": (4,861,-78), "Transverse process": (17,853,-76)}),
    "Mandible": paired({"Mental protuberance": (0,1504,83), "Body": (0,1517,84)},
                       {"Head": (44,1577,8), "Neck": (45,1564,10),
                        "Coronoid process": (43,1567,46), "Mandibular notch": (43,1558,30),
                        "Ramus": (47,1541,22), "Angle": (39,1525,14)}),
}

limbs = {
    "femur": {
        "Head": (76,871,15), "Neck": (101,842,5), "Greater trochanter": (135,856,-17),
        "Lesser trochanter": (88,795,-24), "Intertrochanteric line": (116,831,4),
        "Intertrochanteric crest": (115,827,-39), "Shaft": (98,641,7),
        "Linea aspera": (101,645,-24), "Popliteal surface": (79,500,-29),
        "Medial epicondyle": (32,467,-35), "Lateral epicondyle": (116,467,-30),
        "Medial condyle": (51,434,-25), "Lateral condyle": (98,434,-24),
        "Intercondylar fossa": (75,454,-37), "Patellar surface": (78,458,1),
        "Adductor tubercle": (43,478,-35),
    },
    "tibia": {
        "Medial condyle": (40,419,-33), "Lateral condyle": (114,417,-37),
        "Intercondylar eminence": (79,433,-36), "Medial plateau": (57,429,-32),
        "Lateral plateau": (99,429,-31), "Tibial tuberosity": (84,399,4),
        "Anterior border": (82,264,-4), "Shaft": (68,220,-29),
        "Medial malleolus": (55,76,-33), "Fibular notch": (93,94,-37),
        "Inferior articular surface": (78,84,-40),
    },
    "fibula": {"Head": (124,401,-39), "Apex": (110,418,-47), "Neck": (114,383,-33),
               "Shaft": (109,243,-40), "Lateral malleolus": (102,55,-52)},
    "patella": {"Base": (87,464,7), "Apex": (87,424,5), "Anterior surface": (89,451,19),
                "Medial border": (63,445,10), "Lateral border": (106,445,9),
                "Medial facet": (73,446,0), "Lateral facet": (94,446,0)},
    "hip bone": {
        "Iliac crest": (99,1012,-25), "Iliac fossa": (95,962,1),
        "Anterior superior iliac spine": (120,946,56), "Posterior superior iliac spine": (46,957,-86),
        "Acetabulum": (65,867,-9), "Ischial tuberosity": (44,798,-34),
        "Pubic symphyseal surface": (3,845,33), "Superior pubic ramus": (36,855,30),
        "Inferior pubic ramus": (21,815,20),
    },
    "humerus": {
        "Head": (148,1387,-28), "Greater tubercle": (191,1394,-26),
        "Lesser tubercle": (171,1382,-2), "Intertubercular groove": (180,1375,-11),
        "Surgical neck": (177,1353,-14), "Shaft": (197,1248,-20),
        "Medial epicondyle": (186,1106,-34), "Lateral epicondyle": (248,1110,-39),
        "Trochlea": (210,1090,-25), "Capitulum": (232,1099,-27),
        "Olecranon fossa": (214,1115,-41),
    },
    "radius": {"Head": (240,1093,-25), "Neck": (240,1075,-31),
               "Radial tuberosity": (228,1059,-29), "Shaft": (256,971,-9),
               "Styloid process": (285,856,17), "Ulnar notch": (251,869,12)},
    "ulna": {"Olecranon": (211,1111,-46), "Trochlear notch": (211,1101,-43),
             "Coronoid process": (210,1085,-20), "Shaft": (224,980,-15),
             "Head": (246,867,22), "Styloid process": (244,856,12)},
    "clavicle": {"Sternal end": (11,1397,30), "Shaft": (78,1406,23),
                 "Acromial end": (154,1420,-34)},
    "scapula": {
        "Acromion": (174,1412,-44), "Coracoid process": (136,1391,1),
        "Glenoid cavity": (148,1381,-25), "Spine": (110,1381,-96),
        "Medial border": (65,1340,-105), "Inferior angle": (93,1254,-101),
        "Infraspinous fossa": (95,1340,-91), "Subscapular fossa": (108,1340,-75),
    },
}


def targets(name, v, detail):
    side, _, bone = name.partition(" ")
    sign = -1 if side == "Right" else 1
    if not detail:
        # BodyParts3D has a different rest pose and a much coarser surface.
        if bone != "femur":
            return {}
        marks = {
            "Head": (78,898,8), "Neck": (103,868,-3),
            "Greater trochanter": (136,884,-26), "Lesser trochanter": (93,821,-41),
            "Shaft": (98,665,-6), "Medial condyle": (50,451,-25),
            "Lateral condyle": (94,451,-22),
        }
    elif name.startswith("Vertebra "):
        return vertebra(bone, v)
    elif bone.endswith(" rib") and "cartilage" not in bone:
        x, y, z = v.T
        head = v[abs(x).argmin()]
        tip = v[y.argmin()]
        if bone in ("eleventh rib", "twelfth rib"):
            return {"Head": head, "Shaft": v[z.argmin()], "Free end": tip}
        medial = v[abs(x) < 38]
        tubercle = medial[medial[:, 2].argmin()]
        return {"Head": head, "Neck": (head+tubercle)/2, "Tubercle": tubercle,
                "Shaft": v[abs(x).argmax()], "Anterior end": tip}
    elif bone in limbs:
        marks = limbs[bone]
    else:
        return axial.get(name, {})
    return {key: (sign*x, y, z) for key, (x, y, z) in marks.items()}


def generate():
    rows = []
    bones = count = 0
    for detail in (True, False):
        for part, v in skeleton(detail):
            name = part["name"]
            marks = targets(name, v, detail)
            if not marks:
                continue
            bones += 1
            rows.append(f'        "{part["id"]}" => &[ // {name}')
            seen = set()
            for label, point in marks.items():
                dist = np.linalg.norm(v - point, axis=1)
                index = dist.argmin()
                assert dist[index] < (10 if detail else 16), (name, label, dist[index])
                xyz = np.rint(v[index] * 10).astype(int).tolist()
                assert tuple(xyz) not in seen, (name, label)
                seen.add(tuple(xyz))
                assert np.linalg.norm(v[index] - np.array(xyz)/10) < .087
                rows.append(f'            ("{label}", {xyz}),')
                count += 1
            rows.append("        ],")
    print(f"Verified {count} anchors on {bones} meshes.")
    return "\n".join(rows)


if __name__ == "__main__":
    path = Path("crates/oculum/src/body/landmarks.rs")
    start = "// Generated by scripts/landmarks.py"
    prefix, found, _ = path.read_text().partition(start)
    assert found
    path.write_text(prefix + start + """
#[rustfmt::skip]
fn anchors(id: &str) -> &'static [Anchor] {
    match id {
""" + generate() + """
        _ => &[],
    }
}
""")
