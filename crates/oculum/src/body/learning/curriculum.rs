//! Build the offline path once. The source lists only mesh keys, so a change
//! in the catalogue's display spelling also reaches search and grading.
use super::{CORE, Card, catalog};
use std::{collections::HashMap, sync::LazyLock};

pub(super) const SECTIONS: &[(&str, usize, usize)] = &[
    ("Skeleton", 1, 6),
    ("Muscles", 7, 11),
    ("Joints", 12, 14),
    ("Circulation", 15, 18),
    ("Neural & senses", 19, 21),
    ("Organs", 22, 25),
];

pub(super) struct Topic {
    pub unit: usize,
    pub group: &'static str,
    pub title: &'static str,
    pub system: usize,
    pub offset: usize,
    pub ids: Vec<usize>,
    pub cards: Vec<Card>,
    pub search: String,
}

pub(super) fn units() -> impl Iterator<Item = (usize, &'static Topic)> {
    PATH.iter()
        .enumerate()
        .filter(|(i, l)| *i == 0 || PATH[i - 1].unit != l.unit)
}

// #system unit title
// @one-based core lesson (individual explanations)
// layer title|shared explanation|mesh cue|mesh cue|...
// A layer:mesh override allows a scene to cross tissue boundaries.
pub(super) static PATH: LazyLock<Vec<Topic>> = LazyLock::new(|| {
    let parts = &catalog().parts;
    let ids: HashMap<_, _> = parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.id.strip_prefix("ZA-").map(|key| (key, i)))
        .collect();
    let mut path = Vec::new();
    let (mut unit, mut system, mut group, mut offset) = (0, 0, "", 0);
    for line in include_str!("path.txt")
        .lines()
        .filter(|line| !line.is_empty())
    {
        if let Some(header) = line.strip_prefix('#') {
            let (s, name) = header.split_once(' ').unwrap();
            unit += 1;
            system = s.parse().unwrap();
            group = name;
            continue;
        }
        let mut meshes = Vec::new();
        let mut cards = Vec::new();
        let title = if let Some(number) = line.strip_prefix('@') {
            let source = &CORE[number.parse::<usize>().unwrap() - 1];
            assert_eq!(source.system, system);
            for &card in &source.cards {
                let i = parts
                    .iter()
                    .position(|p| p.primary() && p.name == card.0)
                    .unwrap_or_else(|| panic!("Missing learning mesh: {}", card.0));
                meshes.push(i);
                cards.push(card);
            }
            source.title
        } else {
            let mut fields = line.split('|');
            let (layer, title) = fields.next().unwrap().split_once(' ').unwrap();
            let fact = fields.next().unwrap();
            for field in fields {
                let (key, cue) = field.split_once(' ').unwrap();
                let (layer, id) = key.split_once(':').unwrap_or((layer, key));
                let mesh = ids[format!("{layer}-{id}").as_str()];
                cards.push((parts[mesh].name.as_str(), cue, fact));
                meshes.push(mesh);
            }
            title
        };
        let names = cards
            .iter()
            .map(|card| card.0)
            .collect::<Vec<_>>()
            .join(" ");
        let search = format!("{group} {title} {names}").to_lowercase();
        let next = offset + cards.len();
        path.push(Topic {
            unit,
            group,
            title,
            system,
            offset,
            ids: meshes,
            cards,
            search,
        });
        offset = next;
    }
    path
});
