//! The parameters of a channel's rack that a modulator (Snake, MSEG, ...) can target: per module, the knobs and sliders
//! with a name. The menus that pick a target (`Map`, the Snake's destinations) list them in rack order.

use crate::params::{ParamKind, module_spec};
use crate::song::{AutomationTarget, Channel};

/// A module of the channel's rack and the parameters of it that can be a target.
#[derive(Clone, Debug, PartialEq)]
pub struct TargetModule {
    /// The module's name as its card shows it; a second module of the same name carries its position.
    pub title: String,
    /// Its targetable parameters, named as the automation names them, in the module's order.
    pub params: Vec<(AutomationTarget, String)>,
}

/// The modules of `channel`'s rack, instruments and effects, in rack order, each with the parameters a modulator can
/// target (knobs and sliders with a name: menus and switches would jump, and unnamed ones are internal). A module with none
/// is left out, and so is a note effect (its params act ahead of playback, not as it plays). Two modules of one name are told apart by their position (`Delay (2)`).
pub fn target_modules(channel: &Channel) -> Vec<TargetModule> {
    let mut out: Vec<TargetModule> = Vec::new();
    let mut seen: Vec<(&str, usize)> = Vec::new();
    for module in &channel.rack.modules {
        let Some(spec) = module_spec(module.type_id) else {
            continue;
        };
        // A note effect (Snake, the Arpeggiator, ...) works out its notes ahead: its params are no target at run time.
        if spec.role == crate::params::Role::NoteEffect {
            continue;
        }
        let params: Vec<_> = (spec.params.iter().enumerate())
            .filter(|(index, param)| {
                let smooth = matches!(param.kind, ParamKind::Continuous { .. });
                !param.name.is_empty() && smooth && *index < module.params.len()
            })
            .map(|(index, param)| {
                let target = AutomationTarget {
                    instance_id: module.instance_id,
                    param: index as i32,
                };
                (target, param.name.to_owned())
            })
            .collect();
        if params.is_empty() {
            continue;
        }
        let title = module.title();
        let nth = match seen.iter_mut().find(|(t, _)| *t == title) {
            Some((_, n)) => {
                *n += 1;
                *n
            }
            None => {
                seen.push((title, 1));
                1
            }
        };
        out.push(TargetModule {
            title: if nth > 1 {
                format!("{title} ({nth})")
            } else {
                title.to_owned()
            },
            params,
        });
    }
    // The first of several of one name is the first too.
    for module in &mut out {
        let base = module.title.clone();
        let several = seen.iter().any(|(t, n)| *n > 1 && *t == base);
        if several {
            module.title = format!("{base} (1)");
        }
    }
    out
}
