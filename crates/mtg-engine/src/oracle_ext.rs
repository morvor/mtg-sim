//! Dispatch to pluggable oracle patterns registered in `oracle/patterns/`.

use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::patterns::*;
use crate::oracle::CompileContext;

pub fn parse_effect_ext(l: &str, b: &mut Builder) -> Option<Effect> {
    for p in effect_patterns() {
        let saved_targets = b.targets.len();
        let saved_it = b.it.clone();
        let saved_player = b.it_player.clone();
        // Referents a pattern named before giving up go with it.
        let saved_named = b.named.len();
        if let Some(e) = (p.parse)(l, b) {
            return Some(e);
        }
        b.targets.truncate(saved_targets);
        b.named.truncate(saved_named);
        b.it = saved_it;
        b.it_player = saved_player;
    }
    None
}

/// Tries the registered [`FollowupPattern`]s on sentence `s` against the previous effect.
pub fn apply_followup_ext(s: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let lower = s.to_lowercase();
    let l = crate::oracle::phrases::end(&lower);
    followup_patterns().iter().any(|p| {
        let saved = prev.clone();
        let saved_targets = b.targets.len();
        let saved_it = b.it.clone();
        let saved_player = b.it_player.clone();
        let saved_named = b.named.len();
        if (p.apply)(l, prev, b) {
            if l.contains("instead") {
                same_duration_instead(prev);
            }
            true
        } else {
            *prev = saved;
            b.targets.truncate(saved_targets);
            b.named.truncate(saved_named);
            b.it = saved_it;
            b.it_player = saved_player;
            false
        }
    })
}

/// "Target creature gets -1/-1 until end of turn. That creature gets -4/-4 instead if ...":
/// a change of power and toughness that names no duration of its own replaces the first
/// one only in its amount, and lasts as long (CR 611.2a, 614.1a).
fn same_duration_instead(e: &mut Effect) {
    let Effect::If {
        then, otherwise, ..
    } = e
    else {
        return;
    };
    if let (
        Effect::Modify {
            mods, duration: d, ..
        },
        Effect::Modify {
            mods: first,
            duration,
            ..
        },
    ) = (&mut **then, &**otherwise)
    {
        let pt = |m: &Modification| matches!(m, Modification::ModifyPT(..));
        if matches!(d, Duration::Permanent) && mods.iter().all(pt) && first.iter().all(pt) {
            *d = duration.clone();
        }
    }
}

pub fn parse_trigger_ext(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    trigger_patterns().iter().find_map(|p| (p.parse)(r))
}

pub fn parse_static_ext(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    static_patterns()
        .iter()
        .find_map(|p| (p.parse)(l, text, ctx))
}

pub fn parse_condition_ext(c: &str) -> Option<Condition> {
    condition_patterns().iter().find_map(|p| (p.parse)(c))
}

/// Regroups ability blocks that span several lines (leveler striations, class level
/// sections) using the registered [`BlockGroupPattern`]s.
pub fn group_blocks(blocks: Vec<String>, ctx: &CompileContext) -> Vec<String> {
    let mut blocks = blocks;
    for p in block_group_patterns() {
        blocks = (p.group)(blocks, ctx);
    }
    blocks
}

pub fn parse_ability_ext(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    ability_patterns()
        .iter()
        .find_map(|p| (p.parse)(block, ctx))
}
