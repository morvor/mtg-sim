//! "Whenever you cast an instant or sorcery spell [from your hand], you may cast up to one
//! target card of the other type from your graveyard. If a spell cast from your graveyard
//! this way would be put into your graveyard, exile it instead." (Gale, Waterdeep
//! Prodigy): the compiled "you may cast target [card] from your graveyard. If that spell
//! would be put into your graveyard, exile it instead.", with "up to one" target and "of
//! the other type" relative to the triggering spell (`kw/other_type.rs`).

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

const TARGET: &str = ", you may cast up to one target card of the other type from your graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead.";

fn cast_other_type(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let block = block.trim();
    if block.contains('\n') {
        return None;
    }
    let trigger = block.strip_suffix(TARGET)?;
    // Only after a cast trigger for instant and sorcery spells: "the other type" needs one.
    if !trigger.starts_with("Whenever you cast an instant or sorcery spell") {
        return None;
    }
    let plain = format!(
        "{trigger}, you may cast target instant card from your graveyard. If that spell would be put into your graveyard, exile it instead."
    );
    let v = crate::oracle::parse_ability(&plain, ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let AbilityKind::Triggered(t) = &mut kind else {
        return None;
    };
    let [spec] = t.body.targets.as_mut_slice() else {
        return None;
    };
    spec.what = TargetKind::Object(Filter::And(vec![
        Filter::Custom(crate::kw::other_type::OTHER_TYPE.into()),
        Filter::Card,
        Filter::InZone(ZoneKind::Graveyard),
        Filter::OwnedBy(PlayerRel::You),
    ]));
    spec.min = Value::Const(0);
    spec.text = "up to one target card of the other type from your graveyard".into();
    Some(vec![AbilityDef::new(kind, block)])
}

inventory::submit! { AbilityPattern { name: "you may cast up to one target card of the other type from your graveyard", priority: 60, parse: cast_other_type } }
