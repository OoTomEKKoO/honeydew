//! The DECK's knob pages: every module's params, eight to a page, in the order and with the names of its card.
//!
//! A card with tabs gives a page (or two) for each tab. The modules whose card draws its controls itself have their pages in
//! [`OWN`], by hand. A module neither knows gives its named params in number order, up to [`MOST`].

use crate::panels::{self, Leaf, Part, PartKind, Show};
use crate::params::{ModuleSpec, module_spec};

/// The knobs of a page.
pub const KNOBS: usize = 8;
/// The most params of a module without a page list of its own: a sequencer's hundred steps are no knobs.
const MOST: usize = 40;

/// One knob of a page: the module's param and what it is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Knob {
    pub param: usize,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub name: String,
    pub knobs: Vec<Knob>,
}

/// A module's pages: its type id, and each page's name and params.
type Own = (u16, &'static [(&'static str, &'static [usize])]);

/// The pages of the modules whose cards draw their own controls, the most played knobs first.
const OWN: &[Own] = &[
    // Snake
    (
        1009,
        &[
            ("RUN", &[114, 113, 115, 116, 122, 123, 120, 121]),
            ("KEY", &[118, 119, 117, 126]),
        ],
    ),
    // MSEG
    (1010, &[("LFO", &[4, 5, 2, 3, 6, 10, 11, 13])]),
    // Wavetable Osc
    (
        1011,
        &[
            ("OSC", &[4, 15, 10, 11, 5, 7, 13, 1]),
            ("WARP", &[14, 15, 16, 17, 8, 9, 12, 2]),
            ("ENV", &[18, 19, 20, 21, 22, 23, 24]),
            ("TUNE", &[3, 5, 6, 7]),
        ],
    ),
    // FM Mod
    (
        1012,
        &[("FM", &[1, 2, 10, 3, 4, 5]), ("ENV", &[6, 7, 8, 9])],
    ),
    // Dual Filter
    (
        1013,
        &[
            ("FILTER", &[3, 4, 1, 5, 22, 23, 2, 24]),
            ("SHAPE", &[8, 9, 6, 11, 12, 13, 15, 16]),
            ("ENV", &[17, 18, 19, 20, 14, 25, 26, 27]),
            ("OUT", &[10, 21, 7]),
        ],
    ),
    // Random
    (1014, &[("RANDOM", &[4, 5, 14, 15, 16, 10, 3, 17])]),
    // OTT
    (
        1015,
        &[
            ("OTT", &[1, 2, 3, 4, 5, 6, 7, 8]),
            ("BANDS", &[9, 10, 11, 12, 13, 14]),
        ],
    ),
    // Trance Gate
    (1016, &[("GATE", &[5, 1, 2, 73, 3, 4, 72])]),
    // Sting
    (
        1017,
        &[
            ("SOUND", &[2, 3, 4, 5, 6, 1, 14, 17]),
            ("SEQ", &[26, 27, 28, 29, 30, 31, 22, 24]),
            ("MORE", &[15, 16, 18, 19, 20, 21, 23]),
        ],
    ),
];

/// The pages of module type `type_id`; none for a module without named params (an external plugin).
pub fn pages(type_id: u16) -> Vec<Page> {
    let Some(spec) = module_spec(type_id) else {
        return Vec::new();
    };
    if let Some((_, own)) = OWN.iter().find(|(id, _)| *id == type_id) {
        return (own.iter())
            .map(|(name, params)| Page {
                name: (*name).to_owned(),
                knobs: (params.iter())
                    .filter_map(|&p| knob(spec, p, None))
                    .collect(),
            })
            .collect();
    }
    let mut groups: Vec<(Option<usize>, Vec<Knob>)> = Vec::new();
    if let Some(panel) = panels::panel_for(type_id) {
        walk(&panel.root, None, spec, &mut groups);
    }
    if groups.iter().all(|g| g.1.is_empty()) {
        let named = (1..spec.params.len()).filter_map(|p| knob(spec, p, None));
        groups = vec![(None, named.take(MOST).collect())];
    }
    groups.retain(|g| !g.1.is_empty());
    let mut out = Vec::new();
    for (tab, knobs) in groups {
        let name = match tab.and_then(|t| spec.tabs.get(t)) {
            Some(name) => name.to_uppercase(),
            None => "MAIN".to_owned(),
        };
        let many = knobs.len() > KNOBS;
        for (i, part) in knobs.chunks(KNOBS).enumerate() {
            out.push(Page {
                name: match many {
                    true => format!("{name} {}", i + 1),
                    false => name.clone(),
                },
                knobs: part.to_vec(),
            });
        }
    }
    out
}

/// Param `p` as a knob, called `label`, else its own name. None for the module's switch (param 0) and a param with no name at
/// all.
fn knob(spec: &ModuleSpec, p: usize, label: Option<&str>) -> Option<Knob> {
    let named = spec.params.get(p).filter(|_| p > 0)?.name;
    // An item list's label is its items, not a name.
    let label = label.filter(|l| !l.trim().is_empty() && !l.contains('·'));
    let label = label.unwrap_or(named).trim();
    (!label.is_empty()).then(|| Knob {
        param: p,
        label: label.to_uppercase(),
    })
}

/// The tab a part shows on, if it says so.
fn tab_of(show: &Show) -> Option<usize> {
    match show {
        Show::Tab(k) => Some(*k),
        Show::All(all) => all.iter().find_map(tab_of),
        _ => None,
    }
}

/// Collects `part`'s params into `groups`, one for each tab, each param once a tab and in the card's order.
fn walk(
    part: &Part,
    tab: Option<usize>,
    spec: &ModuleSpec,
    groups: &mut Vec<(Option<usize>, Vec<Knob>)>,
) {
    if part.show == Show::Never {
        return;
    }
    let tab = tab_of(&part.show).or(tab);
    match &part.kind {
        PartKind::HStack(c) | PartKind::VStack(c) | PartKind::Layer(c) => {
            c.iter().for_each(|p| walk(p, tab, spec, groups));
        }
        PartKind::Pager { pages, .. } => {
            (pages.iter().enumerate()).for_each(|(i, p)| walk(p, Some(i), spec, groups));
        }
        PartKind::Leaf(leaf) => {
            for (p, label) in params(leaf) {
                let Some(knob) = knob(spec, p, label) else {
                    continue;
                };
                // A control outside the tabs is on every one of them: it has a page of its own.
                let at = match groups.iter().position(|g| g.0 == tab) {
                    Some(at) => at,
                    None => {
                        groups.push((tab, Vec::new()));
                        groups.len() - 1
                    }
                };
                if !groups[at].1.iter().any(|k| k.param == p) {
                    groups[at].1.push(knob);
                }
            }
        }
    }
}

/// The params a control edits, each with the control's label where that names it.
fn params(leaf: &Leaf) -> impl Iterator<Item = (usize, Option<&'static str>)> {
    let x = leaf.param.map(|p| (p, Some(leaf.label)));
    x.into_iter().chain(leaf.y_param.map(|p| (p, None)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_module_has_pages_of_at_most_eight_knobs_that_exist() {
        for id in 0..1100 {
            let Some(spec) = module_spec(id) else {
                continue;
            };
            let pages = pages(id);
            for page in &pages {
                assert!(
                    !page.knobs.is_empty(),
                    "{}: {}",
                    spec.display_name,
                    page.name
                );
                assert!(page.knobs.len() <= KNOBS);
                for k in &page.knobs {
                    assert!(k.param > 0 && k.param < spec.params.len());
                    assert!(!k.label.is_empty());
                }
            }
            // A module with a named knob is never without a page.
            let named = spec.params.iter().skip(1).any(|p| !p.name.is_empty());
            assert!(!pages.is_empty() || !named, "{}", spec.display_name);
        }
    }

    #[test]
    fn the_pages_are_the_cards_tabs() {
        let names = |id| -> Vec<String> { pages(id).into_iter().map(|p| p.name).collect() };
        assert_eq!(names(1011)[0], "OSC");
        let synth = names(0);
        assert!(synth.contains(&"FILTER".to_owned()), "{synth:?}");
        let filter = &pages(1013)[0];
        assert_eq!(filter.knobs[0].label, "CUTOFF 1");
    }
}
