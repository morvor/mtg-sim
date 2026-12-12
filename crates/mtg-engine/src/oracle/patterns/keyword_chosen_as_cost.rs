//! "{2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn, target
//! creature with the chosen ability loses it and another target creature gains it."
//! (Phyrexian Splicer)
//!
//! The ability is chosen as part of activating the ability, before targets are chosen
//! (CR 601.2b, 602.2b: choices that are part of the cost are made with the modes), so the
//! targets can depend on it: it is compiled as a modal ability with one mode per listed
//! keyword (CR 700.2), each the instruction about that keyword. The second creature gains
//! it even if the first doesn't have it any more as the ability resolves (Phyrexian
//! Splicer's ruling).

use super::AbilityPattern;
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::CompileContext;

fn keyword_chosen_as_cost(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (cost, effect) = crate::oracle::split_cost(block)?;
    let (cost, list) = cost.rsplit_once(", Choose ")?;
    let words: Vec<&str> = list
        .split(", ")
        .flat_map(|w| w.strip_prefix("or ").map_or(vec![w], |x| vec![x]))
        .collect();
    if words.len() < 2 || !effect.contains("the chosen ability") {
        return None;
    }
    let kinds: Vec<KeywordKind> = words
        .iter()
        .map(|w| KeywordKind::from_name(w))
        .collect::<Option<_>>()?;
    let mut act_cost = None;
    let mut modes = Vec::new();
    for (w, _) in words.iter().zip(&kinds) {
        let e = effect
            .replace("with the chosen ability", &format!("with {w}"))
            .replace(" loses it", &format!(" loses {w}"))
            .replace(" gains it", &format!(" gains {w}"));
        if e.contains("the chosen ability") {
            return None;
        }
        let parsed = crate::oracle::parse_ability(&format!("{cost}: {e}"), ctx)?;
        let [a] = parsed.as_slice() else { return None };
        let AbilityKind::Activated(act) = &a.kind else {
            return None;
        };
        if act.body.modal.is_some() {
            return None;
        }
        act_cost.get_or_insert_with(|| act.clone());
        modes.push(Mode {
            text: format!("Choose {w}."),
            targets: act.body.targets.clone(),
            effect: act.body.effect.clone(),
            cost: None,
        });
    }
    let mut act = act_cost?;
    act.body = Body {
        targets: vec![],
        effect: Effect::Noop,
        modal: Some(Modal {
            min: Value::Const(1),
            max: Value::Const(1),
            allow_repeat: false,
            modes,
            per_mode_cost: false,
            chooser: ModeChooser::Controller,
            different_players: false,
            optional: false,
        }),
    };
    Some(vec![AbilityDef::new(AbilityKind::Activated(act), block)])
}

inventory::submit! { AbilityPattern { name: "[cost], Choose [keyword list]: ... the chosen ability ...", priority: 50, parse: keyword_chosen_as_cost } }
