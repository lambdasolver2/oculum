use super::*;

pub(super) const PAGES: &[&str] = &[
    "Ossicles",
    "Stapes and oval window",
    "Labyrinth",
    "Vestibule and canals",
    "Utricle and saccule",
    "Cochlear scalae",
    "Cochlear section",
    "Cochlear duct",
    "Organ of Corti",
    "Hair cells",
    "Stereocilia",
];

type Pt = [f32; 2];
const IVORY: u32 = 0xffe6b4;
const OCHRE: u32 = 0xba7150;
const GOLD: u32 = 0xffc957;
const AQUA: u32 = 0x7ef5e1;
const TEAL: u32 = 0x148b97;
const BLUE: u32 = 0x206593;
const DEEP: u32 = 0x163758;
const ROSE: u32 = 0xf57989;
const PLUM: u32 = 0x874278;
const LILAC: u32 = 0xc3acff;

pub(super) fn draw(page: usize, d: &mut Diagram) {
    match page {
        0 => ossicles(d),
        1 => window(d),
        2 => labyrinth(d),
        3 => canals(d),
        4 => otoliths(d),
        5 => scalae(d),
        6 => section(d),
        7 => duct(d),
        8 => corti(d),
        9 => hair_cells(d),
        10 => stereocilia(d),
        _ => {}
    }
}

fn curve(a: Pt, b: Pt, c: Pt, e: Pt) -> [Pt; 33] {
    std::array::from_fn(|i| {
        let t = i as f32 / 32.;
        let s = 1. - t;
        std::array::from_fn(|k| {
            s * s * s * a[k] + 3. * s * t * (s * b[k] + t * c[k]) + t * t * t * e[k]
        })
    })
}

fn tube(d: &mut Diagram, p: &[Pt], w: f32, edge: u32, body: u32, shine: u32) {
    d.path(p, w, edge);
    d.path(p, w * 0.76, body);
    d.path(p, w * 0.23, shine);
}

fn bead(d: &mut Diagram, [x, y]: Pt, [a, b]: Pt, edge: u32, body: u32) {
    d.ellipse([x, y], [a, b], edge);
    d.ellipse([x - a * 0.07, y - b * 0.09], [a * 0.85, b * 0.82], body);
    d.ellipse([x - a * 0.32, y - b * 0.5], [a * 0.28, b * 0.13], 0xfff5dc);
}

fn ossicles(d: &mut Diagram) {
    let m = 4. * (d.time * 5.).sin();
    let umbo = [167. + m, 267.];
    for (r, c) in [(1., OCHRE), (0.96, ROSE), (0.89, PLUM), (0.82, 0x95669d)] {
        d.ellipse([145., 245.], [87. * r, 147. * r], c);
    }
    for i in 0..32 {
        let t = i as f32 * std::f32::consts::TAU / 32.;
        d.line(
            umbo,
            [145. + 74. * t.cos(), 245. + 126. * t.sin()],
            1.7,
            0xcf99b3,
        );
    }
    tube(
        d,
        &[umbo, [190., 162.], [178., 115.], [211., 82.]],
        26.,
        OCHRE,
        IVORY,
        0xfff9df,
    );
    bead(d, [205., 80.], [42., 49.], OCHRE, IVORY);
    tube(
        d,
        &[[274., 80.], [315., 79.], [371., 100.]],
        23.,
        OCHRE,
        IVORY,
        0xfff9df,
    );
    tube(
        d,
        &curve([283., 89.], [342., 147.], [319., 250.], [388. + m, 249.]),
        24.,
        OCHRE,
        IVORY,
        0xfff9df,
    );
    bead(d, [275., 88.], [43., 45.], OCHRE, IVORY);
    bead(d, [386. + m, 248.], [15., 16.], OCHRE, IVORY);
    d.ellipse([528., 249.], [48., 89.], TEAL);
    d.ellipse([528., 249.], [40., 79.], DEEP);
    stirrup(d, 409. + m, 526. + m, 249., 65.);
    d.point([108.,310.],"Tympanic membrane","Air pressure moves the eardrum. Its central depression, the umbo, is attached to the tip of the malleus handle.");
    d.point(
        [190., 155.],
        "Malleus",
        "The handle moves with the eardrum. The rounded head meets the incus above the membrane.",
    );
    d.point([288.,92.],"Incus","The short limb anchors the incus posteriorly. Its long limb carries motion to the head of the stapes.");
    d.point(
        [386., 249.],
        "Incudostapedial joint",
        "The small lenticular process at the end of the incus articulates with the stapes.",
    );
    d.point([522.,215.],"Stapes","The chain concentrates force from the eardrum onto the much smaller footplate, helping transfer sound from air to fluid.");
}

fn stirrup(d: &mut Diagram, x: f32, end: f32, y: f32, h: f32) {
    let w = end - x;
    for s in [-1., 1.] {
        tube(
            d,
            &curve(
                [x, y],
                [x + w * 0.25, y + s * h * 0.7],
                [x + w * 0.5, y + s * h],
                [end, y + s * h * 0.82],
            ),
            h * 0.21,
            OCHRE,
            IVORY,
            0xfff8df,
        );
    }
    bead(d, [x, y], [h * 0.32, h * 0.36], OCHRE, IVORY);
    bead(d, [end, y], [h * 0.24, h], OCHRE, IVORY);
}

fn window(d: &mut Diagram) {
    let m = 8. * (d.time * 4.).sin();
    d.rect([358., 35., 237., 350.], 68., BLUE);
    for i in 0..5 {
        let x = 403. + (i as f32 * 34. + d.time * 42.) % 170.;
        d.path(
            &curve([x, 96.], [x + 24., 147.], [x + 24., 208.], [x, 259.]),
            3.,
            AQUA,
        );
    }
    d.rect([305., 25., 88., 370.], 35., OCHRE);
    d.rect([312., 29., 74., 358.], 32., IVORY);
    d.ellipse([353., 175.], [58., 119.], ROSE);
    d.ellipse([353., 175.], [49., 110.], DEEP);
    stirrup(d, 113. + m, 353. + m, 175., 99.);
    bead(d, [351. - m, 339.], [43., 28.], PLUM, ROSE);
    tube(
        d,
        &[[46. + m, 144.], [83. + m, 175.]],
        43.,
        OCHRE,
        IVORY,
        0xfff8df,
    );
    d.point(
        [118., 174.],
        "Head of stapes",
        "The incus pushes and pulls on the head. Motion is exaggerated and slowed here.",
    );
    d.point([239.,92.],"Crura","Two slender bony limbs connect the head to the footplate, leaving an opening between them.");
    d.point(
        [350., 174.],
        "Footplate",
        "The broad base of the stapes moves in the oval window like a small piston.",
    );
    d.point([380.,266.],"Annular ligament","This flexible ring seals the footplate to the bony rim of the oval window while allowing movement.");
    d.point(
        [497., 161.],
        "Vestibular perilymph",
        "Inward movement increases fluid pressure in the vestibule and scala vestibuli.",
    );
    d.point([350.,338.],"Round window","At the base of the scala tympani, this membrane bulges outward when the footplate moves inward.");
}

fn labyrinth(d: &mut Diagram) {
    let loops = [
        curve([248., 200.], [228., -58.], [-20., 61.], [156., 215.]),
        curve([158., 204.], [-46., -12.], [42., 393.], [211., 271.]),
        curve([202., 239.], [-26., 340.], [69., 124.], [253., 228.]),
    ];
    for p in loops {
        tube(d, &p, 33., BLUE, TEAL, AQUA);
    }
    tube(
        d,
        &curve([240., 247.], [344., 261.], [310., 140.], [367., 72.]),
        27.,
        OCHRE,
        GOLD,
        IVORY,
    );
    tube(
        d,
        &curve([466., 249.], [411., 200.], [406., 110.], [367., 72.]),
        35.,
        OCHRE,
        GOLD,
        IVORY,
    );
    let spiral: [Pt; 181] = std::array::from_fn(|i| {
        let t = i as f32 / 180.;
        let r = 164. - 149. * t;
        let a = std::f32::consts::PI * (1. - 5. * t);
        [449. + r * a.cos(), 233. + 0.94 * r * a.sin()]
    });
    tube(d, &spiral, 55., DEEP, BLUE, 0x62cbea);
    bead(d, [245., 234.], [68., 66.], BLUE, TEAL);
    bead(d, [241., 244.], [21., 32.], DEEP, AQUA);
    let p = spiral[(d.time * 48.) as usize % 181];
    d.ellipse(p, [7., 7.], IVORY);
    d.point([145.,62.],"Semicircular canals","Three bony loops surround membranous ducts. Their sensory organs respond to rotations of the head.");
    d.point(
        [246., 198.],
        "Vestibule",
        "The central chamber between canals and cochlea houses the utricle and saccule.",
    );
    d.point([242.,253.],"Oval window","The stapes delivers sound energy to the perilymph through this opening in the lateral vestibular wall.");
    d.point([508.,283.],"Cochlea","The cochlea winds about two and a half turns around a bony core. The moving dot traces the route from base to apex.");
    d.point([368.,95.],"Vestibulocochlear nerve","The vestibular and cochlear divisions of cranial nerve VIII carry balance and hearing signals to the brainstem.");
}

fn canals(d: &mut Diagram) {
    let common = [308., 148.];
    let loops = [
        curve(common, [259., -68.], [611., 50.], [413., 229.]),
        curve(common, [44., -70.], [81., 392.], [307., 321.]),
        curve([279., 254.], [-65., 137.], [267., 96.], [393., 261.]),
    ];
    tube(d, &[common, [320., 243.]], 41., BLUE, TEAL, AQUA);
    for (i, p) in loops.iter().enumerate() {
        tube(d, p, 40., DEEP, BLUE, AQUA);
        let t = 0.5 + 0.25 * (d.time * 2. + i as f32).sin();
        for j in 0..3 {
            d.ellipse(p[(32. * t) as usize + j], [5., 5.], GOLD);
        }
    }
    bead(d, [345., 272.], [88., 71.], BLUE, TEAL);
    for p in [[420., 217.], [393., 268.], [295., 324.]] {
        bead(d, p, [31., 25.], TEAL, AQUA);
        d.ellipse(p, [7., 15.], ROSE);
    }
    d.point([414.,57.],"Anterior canal","This vertical loop responds most strongly to rotation in its own plane, as during a forward nod with the head turned.");
    d.point([143.,258.],"Posterior canal","The other vertical loop lies nearly at right angles to the anterior canal. Each works with a partner in the opposite ear.");
    d.point([193.,162.],"Lateral canal","This nearly horizontal loop senses turning left or right. At the start of a turn, endolymph lags behind the duct.");
    d.point([311.,185.],"Common crus","The non-ampullary ends of the two vertical canals share one passage back to the vestibule.");
    d.point([394.,266.],"Ampulla","Each duct has one expanded end. Here fluid motion bends a gelatinous cupula over a ridge of hair cells.");
    d.point([332.,272.],"Utricle","The three semicircular ducts open into the utricle through five openings because two ducts share the common crus.");
}

fn otoliths(d: &mut Diagram) {
    tube(
        d,
        &[[188., 157.], [188., 302.], [388., 302.]],
        26.,
        BLUE,
        TEAL,
        AQUA,
    );
    d.ellipse([186., 125.], [158., 99.], BLUE);
    d.ellipse([186., 125.], [146., 87.], TEAL);
    d.ellipse([471., 247.], [115., 148.], BLUE);
    d.ellipse([471., 247.], [103., 136.], TEAL);
    for vertical in [false, true] {
        let pos = |x: f32, y: f32| {
            if vertical {
                [399. + y, 247. + x]
            } else {
                [186. + x, 184. - y]
            }
        };
        let size = |a: f32, b: f32| if vertical { [b, a] } else { [a, b] };
        let shift = 10. * (d.time * 2. + if vertical { 1.57 } else { 0. }).sin();
        d.line(pos(-102., 0.), pos(102., 0.), 21., PLUM);
        for i in -4..=4 {
            let x = i as f32 * 21.;
            d.line(pos(x, 4.), pos(x, 24.), 16., ROSE);
            for dx in [-5., 0., 5.] {
                d.line(pos(x + dx, 24.), pos(x + dx + shift, 52.), 3., IVORY);
            }
        }
        d.line(pos(-94. + shift, 55.), pos(94. + shift, 55.), 24., LILAC);
        for i in -5..=5 {
            let x = i as f32 * 17. + shift;
            bead(d, pos(x, 75.), size(8., 10. + (i % 3) as f32), OCHRE, GOLD);
        }
    }
    d.point([99.,79.],"Utricle","When upright, its sensory patch lies roughly horizontally. It detects head tilt and acceleration such as starting forward.");
    d.point([519.,323.],"Saccule","Its more vertical sensory patch responds strongly to vertical acceleration, as in a lifting elevator.");
    d.point([244.,108.],"Otoconia","Dense calcium carbonate crystals add mass. Gravity or a change in speed shifts the weighted layer relative to the cells.");
    d.point(
        [454., 189.],
        "Otolithic membrane",
        "This gelatinous sheet carries the crystals. Its movement bends the embedded hair bundles.",
    );
    d.point([162.,167.],"Macula","Hair cells in this sensory patch face different directions. Their combined activity encodes the direction of acceleration.");
}

// Unrolled cochlea, with the two perilymph spaces continuous at the apex.
fn scalae(d: &mut Diagram) {
    d.rect([61., 62., 535., 294.], 96., OCHRE);
    d.rect([71., 72., 515., 274.], 87., IVORY);
    d.rect([84., 86., 488., 246.], 77., BLUE);
    let m = 6. * (5. * d.time).sin();
    bead(d, [89. + m, 133.], [15., 45.], OCHRE, IVORY);
    bead(d, [89. - m, 286.], [14., 44.], PLUM, ROSE);
    d.line([80., 195.], [493., 195.], 66., TEAL);
    d.line([80., 162.], [493., 162.], 5., AQUA);
    let wave: [Pt; 121] = std::array::from_fn(|i| {
        let x = i as f32 / 120.;
        let envelope = (-((x - 0.58) * 5.).powi(2)).exp();
        [
            80. + 413. * x,
            228. + 19. * envelope * (x * 26. - d.time * 6.).sin(),
        ]
    });
    d.path(&wave, 8., ROSE);
    for i in 0..15 {
        let x = 131. + 24. * i as f32;
        let offset = 9. * (d.time * 5. - i as f32 * 0.42).sin();
        d.ellipse([x + offset, 124.], [6., 3.], AQUA);
        d.ellipse([x - offset, 289.], [6., 3.], AQUA);
    }
    d.point([203.,122.],"Scala vestibuli","In this uncoiled view the base is on the left. Pressure changes from the oval window enter this upper perilymph space.");
    d.point([336.,192.],"Scala media","The endolymph-filled cochlear duct ends blindly near the apex. It does not open into the helicotrema.");
    d.point([310.,236.],"Basilar membrane","A pressure difference drives a traveling wave. High frequencies peak near the stiff base, low frequencies near the flexible apex.");
    d.point(
        [538., 204.],
        "Helicotrema",
        "Only the two perilymph spaces communicate around the tip of the cochlear partition.",
    );
    d.point([203.,290.],"Scala tympani","The lower perilymph space extends from the helicotrema to the flexible round window at the base.");
}

// The duct is triangular in radial section. Its medial corner faces the modiolus.
fn wedge(d: &mut Diagram, left: f32, right: f32, top: f32, floor: f32) {
    let n = ((floor - top) / 2.).ceil() as usize;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let y = top + t * (floor - top);
        d.line([right - t * (right - left), y], [right, y], 3., TEAL);
    }
    d.line([left, floor], [right, top], 6., AQUA);
    d.line([left, floor], [right, floor], 9., ROSE);
    d.line([right, top], [right, floor], 21., PLUM);
    for i in 0..9 {
        let y = top + (i as f32 + 0.5) * (floor - top) / 9.;
        d.ellipse([right, y], [7., (floor - top) / 22.], ROSE);
    }
}

fn section(d: &mut Diagram) {
    d.ellipse([331., 210.], [253., 191.], OCHRE);
    d.ellipse([331., 208.], [244., 181.], IVORY);
    d.ellipse([332., 210.], [214., 164.], BLUE);
    d.ellipse([131., 214.], [78., 126.], OCHRE);
    d.ellipse([128., 214.], [68., 117.], IVORY);
    d.line([166., 242.], [279., 242.], 25., IVORY);
    tube(
        d,
        &curve([38., 286.], [140., 290.], [129., 219.], [331., 241.]),
        17.,
        OCHRE,
        GOLD,
        IVORY,
    );
    bead(d, [140., 254.], [29., 22.], OCHRE, GOLD);
    wedge(d, 229., 497., 114., 244.);
    for i in 0..4 {
        let x = 310. + i as f32 * 16.;
        d.line([x, 239.], [x, 219.], 12., GOLD);
    }
    d.line([288., 208.], [379., 213.], 9., LILAC);
    let p = curve([329., 239.], [120., 222.], [140., 289.], [38., 286.]);
    d.ellipse(p[(d.time * 22.) as usize % 33], [6., 6.], 0xffffea);
    d.point([310.,103.],"Scala vestibuli","Perilymph fills this upper chamber. The thin vestibular membrane separates it from the cochlear duct.");
    d.point([422.,206.],"Cochlear duct","The triangular middle compartment contains potassium-rich endolymph above the sensory cells.");
    d.point([337.,232.],"Organ of Corti","The sensory epithelium rests on the basilar membrane. The purple sheet above it is the tectorial membrane.");
    d.point([326.,306.],"Scala tympani","Below the basilar membrane lies the second perilymph chamber. It ends at the round window.");
    d.point([141.,255.],"Spiral ganglion","The cell bodies of auditory sensory neurons lie in the bony core. Their axons form the cochlear nerve.");
}

fn duct(d: &mut Diagram) {
    d.rect([43., 38., 550., 335.], 65., BLUE);
    d.rect([517., 44., 68., 319.], 33., OCHRE);
    wedge(d, 85., 518., 73., 301.);
    for i in 0..3 {
        let y = 108. + i as f32 * 76.;
        bead(d, [550., y], [16., 24.], PLUM, ROSE);
    }
    for i in 0..12 {
        let t = (d.time * 0.45 + i as f32 / 12.).fract();
        d.ellipse(
            [505. - 146. * t, 148. + 84. * t + (i % 3) as f32 * 15.],
            [4., 4.],
            GOLD,
        );
    }
    d.line([65., 302.], [195., 302.], 15., IVORY);
    d.path(&[[184., 296.], [205., 256.], [231., 296.]], 16., LILAC);
    for x in [249., 294., 320., 346.] {
        d.line([x, 289.], [x, 263.], 18., ROSE);
        for dx in [-5., 0., 5.] {
            d.line([x + dx, 256.], [x + dx, 242.], 3., GOLD);
        }
    }
    d.path(
        &curve([197., 259.], [221., 228.], [296., 232.], [368., 234.]),
        16.,
        LILAC,
    );
    d.point([293.,192.],"Vestibular membrane","Also called Reissner’s membrane, this delicate roof keeps endolymph separate from the perilymph of the scala vestibuli.");
    d.point([517.,157.],"Stria vascularis","This vascular epithelium in the lateral wall secretes potassium and maintains the positive electrical potential of endolymph.");
    d.point([408.,219.],"Endolymph","Potassium-rich fluid bathes the tips of the hair cells. The voltage difference across their membranes helps drive potassium inward.");
    d.point([313.,266.],"Sensory epithelium","Hair bundles project into endolymph. Tight junctions between cells keep it away from their bases.");
    d.point([423.,302.],"Basilar membrane","The vibrating floor spans from the bony spiral lamina on the left to the spiral ligament on the right.");
}

fn corti(d: &mut Diagram) {
    let motion = 5. * (d.time * 3.).sin();
    d.rect([41., 319., 556., 19.], 9., ROSE);
    d.rect([42., 337., 552., 31.], 14., BLUE);
    d.rect([44., 125., 92., 202.], 28., OCHRE);
    d.ellipse([104., 132.], [66., 50.], IVORY);
    for x in [194., 346., 407., 468.] {
        tube(
            d,
            &curve([54., 309.], [151., 285.], [x, 314.], [x, 245.]),
            7.,
            OCHRE,
            GOLD,
            IVORY,
        );
    }
    for x in [346., 407., 468.] {
        tube(
            d,
            &[[x + 22., 313.], [x, 254.], [x + 28., 160.]],
            24.,
            PLUM,
            LILAC,
            IVORY,
        );
        bead(d, [x + 17., 295.], [10., 14.], PLUM, ROSE);
    }
    for x in [218., 323.] {
        tube(d, &[[x, 315.], [266., 164.]], 26., PLUM, LILAC, IVORY);
    }
    for x in [515., 546., 574.] {
        d.line([x, 304.], [x, 183. + (x - 515.) * 1.6], 26., PLUM);
        d.ellipse([x, 285.], [8., 13.], LILAC);
    }
    for x in [194., 346., 407., 468.] {
        let inner = x < 250.;
        if inner {
            bead(d, [x, 208.], [32., 57.], PLUM, ROSE);
        } else {
            d.line([x, 169.], [x, 241.], 36., OCHRE);
            d.line([x, 169.], [x, 241.], 29., GOLD);
        }
        d.ellipse([x, 231.], [11., 15.], PLUM);
        for i in -2..=2 {
            let a = x + i as f32 * 6.;
            d.line(
                [a, 156.],
                [a + motion, if inner { 136. } else { 117. } - i as f32 * 2.],
                4.,
                AQUA,
            );
        }
    }
    d.line([147., 155.], [512., 155.], 8., AQUA);
    let roof = curve(
        [103., 113.],
        [182., 47.],
        [392. + motion, 77.],
        [500. + motion, 105.],
    );
    tube(d, &roof, 44., PLUM, LILAC, 0xeee4ff);
    d.point([309.,79.],"Tectorial membrane","This gel is anchored medially. Relative motion between it and the sensory epithelium bends the hair bundles.");
    d.point([188.,198.],"Inner hair cell","One row of inner hair cells sends most sound information to the auditory nerve. Their bundles are normally free of the overlying gel.");
    d.point(
        [272., 260.],
        "Tunnel of Corti",
        "Inner and outer pillar cells lean together to form this fluid-filled triangular space.",
    );
    d.point([407.,192.],"Outer hair cells","Three rows of outer hair cells amplify vibration. Their tallest stereocilia engage the tectorial membrane.");
    d.point([482.,290.],"Deiters’ cells","These supporting cells cup the bases of outer hair cells and send slender processes to the surface.");
    d.point([362.,329.],"Basilar membrane","Vibration of this membrane moves the entire organ of Corti relative to the tectorial membrane.");
}

fn hair_cells(d: &mut Diagram) {
    let m = (d.time * 3.).sin();
    d.rect([56., 33., 525., 99.], 44., TEAL);
    for i in 0..5 {
        let x = 159. + i as f32 * 19.;
        let end = 69. + i as f32 * 54.;
        tube(
            d,
            &curve([x, 285.], [x, 347.], [end, 334.], [end, 394.]),
            13.,
            OCHRE,
            GOLD,
            IVORY,
        );
        bead(
            d,
            [x, 313. - (x - 197.).abs() * 0.32],
            [12., 15.],
            OCHRE,
            GOLD,
        );
    }
    d.ellipse([197., 225.], [79., 87.], PLUM);
    d.ellipse([197., 224.], [72., 80.], ROSE);
    d.rect([152., 125., 90., 87.], 20., ROSE);
    bead(d, [197., 241.], [34., 31.], PLUM, LILAC);
    let base = 313. - 13. * m;
    tube(
        d,
        &curve([559., 390.], [558., 318.], [450., 365.], [450., base]),
        21.,
        PLUM,
        LILAC,
        IVORY,
    );
    bead(d, [450., base + 9.], [33., 19.], PLUM, LILAC);
    d.rect([408., 122., 84., base - 122.], 37., OCHRE);
    d.rect([414., 125., 72., base - 132.], 32., GOLD);
    for i in 0..11 {
        let y = 155. + i as f32 * (base - 210.) / 11.;
        for x in [416., 484.] {
            d.ellipse([x, y], [5., 3.], PLUM);
        }
    }
    bead(d, [450., base - 45.], [23., 26.], PLUM, LILAC);
    for x in [197., 450.] {
        d.line([x - 54., 129.], [x + 54., 129.], 13., AQUA);
        for i in -4..=4 {
            let a = x + 9. * i as f32;
            d.line([a, 122.], [a + 9. * m, 74. - 5. * i as f32], 6., IVORY);
        }
    }
    for i in 0..5 {
        let x = 159. + i as f32 * 19.;
        let y = 292. - (x - 197.).abs() * 0.32;
        d.ellipse([x, y], [5., 8.], PLUM);
        d.ellipse([x, y + 8. + (d.time * 15. + x) % 9.], [3., 3.], AQUA);
    }
    d.point([198.,176.],"Inner hair cell","The flask-shaped inner cell converts bundle deflection into changes in membrane voltage. A single cell contacts many sensory fibers.");
    d.point([196.,294.],"Ribbon synapse","Depolarization opens calcium channels. Calcium triggers release of glutamate onto the auditory nerve endings.");
    d.point([117.,363.],"Afferent fibers","These fibers carry spikes toward the brain. Most cochlear afferents contact inner hair cells.");
    d.point([453.,176.],"Outer hair cell","The cylindrical outer cell shortens when depolarized and lengthens when hyperpolarized. This feeds energy back into cochlear motion.");
    d.point([486.,224.],"Prestin","This voltage-sensitive motor protein in the lateral cell membrane drives rapid length changes.");
    d.point(
        [455., 322.],
        "Efferent ending",
        "Signals from the brainstem can reduce the gain of the outer hair cell amplifier.",
    );
}

fn stereocilia(d: &mut Diagram) {
    let lean = 0.15 * (d.time * 2.7).sin();
    d.rect([67., 328., 511., 68.], 31., PLUM);
    d.line([84., 331.], [556., 331.], 15., ROSE);
    let tip = |i: usize| {
        let h = 121. + i as f32 * 54.;
        [133. + i as f32 * 116. + lean * h, 328. - h]
    };
    for i in 0..4 {
        let [x, y] = tip(i);
        let root = 133. + i as f32 * 116.;
        d.line([root, 364.], [root, 319.], 17., LILAC);
        d.line([root, 328.], [x, y], 42., TEAL);
        d.line([root, 328.], [x, y], 33., AQUA);
        for dx in [-10., 0., 10.] {
            d.line([root + dx, 323.], [x + dx, y], 3., BLUE);
        }
        if i == 3 {
            continue;
        }
        let next = tip(i + 1);
        let end = [next[0] - 19. - lean * 27., next[1] + 27.];
        let start = [x + 10., y - 14.];
        d.line(start, end, 4., GOLD);
        for t in [0.3, 0.6] {
            d.ellipse(
                [
                    start[0] + t * (end[0] - start[0]),
                    start[1] + t * (end[1] - start[1]),
                ],
                [5., 5.],
                IVORY,
            );
        }
        d.ellipse(start, [12., 10.], PLUM);
        if lean > 0. {
            d.ellipse(start, [6., 6.], DEEP);
        }
        for j in 0..4 {
            let t = (d.time * 1.5 + j as f32 * 0.25).fract();
            if t < 0.5 || lean > 0. {
                d.ellipse(
                    [start[0] + 9. - 18. * t, start[1] + 96. * (t - 0.5)],
                    [4., 4.],
                    GOLD,
                );
            }
        }
    }
    d.point([136.,260.],"Actin core","Each stereocilium contains a stiff bundle of actin filaments. The projections pivot together at their narrow bases.");
    d.point([309.,123.],"Tip link","A protein filament joins the tip of each shorter stereocilium to its taller neighbor. Bending toward the tallest row raises tension.");
    d.point([375.,89.],"Transduction channel","Tension opens channels at the lower end of each link. Potassium and some calcium enter from endolymph, depolarizing the cell.");
    d.point([478.,179.],"Tallest row","Bending away from this row relaxes the links. Fewer channels stay open and the cell hyperpolarizes.");
    d.point(
        [249., 355.],
        "Cuticular plate",
        "Actin rootlets anchor the stereocilia in a dense mesh just beneath the hair cell surface.",
    );
}
