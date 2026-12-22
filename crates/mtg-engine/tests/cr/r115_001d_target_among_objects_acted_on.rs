//! CR 115.1d, 603.12: a target among the objects an earlier instruction acted on ("target
//! card exiled this way"), with no zone of its own, is looked for in the public zones those
//! objects can be in (`target_zones`), not only on the battlefield.

use mtg_engine::ability::AbilityDef;
use mtg_engine::card::card;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;
use serde_json::Value as J;

/// Replaces each target filter `And([.., In(sel), ..])` under `v` with the bare `In(sel)`.
fn bare_in(v: &mut J) -> usize {
    let mut n = 0;
    match v {
        J::Object(m) => {
            if let Some(J::Object(what)) = m.get_mut("what") {
                if let Some(J::Object(f)) = what.get_mut("Object") {
                    if let Some(J::Array(parts)) = f.get("And") {
                        if let Some(inner) = parts.iter().find(|p| p.get("In").is_some()) {
                            let inner = inner.clone();
                            what.insert("Object".into(), inner);
                            n += 1;
                        }
                    }
                }
            }
            for x in m.values_mut() {
                n += bare_in(x);
            }
        }
        J::Array(a) => {
            for x in a {
                n += bare_in(x);
            }
        }
        _ => {}
    }
    n
}

#[test]
fn a_target_card_exiled_this_way_is_looked_for_in_exile() {
    cr!("115.1d", "603.12");
    ruling!(
        "Espers to Magicite",
        "Rather, a second \"reflexive\" ability triggers when you exile each opponent's graveyard this way. You choose a target for that ability as it goes on the stack."
    );
    // Hand-built: Espers to Magicite ("Exile each opponent's graveyard. When you do, choose
    // up to one target creature card exiled this way. Create a token that's a copy of that
    // card, ...") with its reflexive target reduced to "target card exiled this way", a
    // filter that is only `In(exiled this way)`. No card in the pool compiles to a target
    // filter that is a bare `In` (checked by compiling every card): each such target says
    // what it is too ("creature card"), an `And` with the `In` inside.
    let mut def = (*card("Espers to Magicite")).clone();
    let mut replaced = 0;
    for a in def.faces[0].chars.abilities.iter_mut() {
        let mut v = serde_json::to_value(&**a).unwrap();
        replaced += bare_in(&mut v);
        let x: AbilityDef = serde_json::from_value(v).unwrap();
        *a = std::sync::Arc::new(x);
    }
    assert_eq!(replaced, 1);
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P1, "Grizzly Bears");
    let espers = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Swamp", 4);
    let before = t.g.battlefield.clone();
    t.cast(P0, espers).go();
    // It resolves; its reflexive trigger targets the card in exile.
    t.g.settle();
    t.g.resolve_top();
    let exiled = t.g.current(bears);
    assert_eq!(t.zone(exiled), Zone::Exile);
    t.answer_targets(P0, &[Entity::Object(exiled)]);
    t.resolve_all();
    let tokens: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|o| !before.contains(o))
            .collect();
    assert_eq!(tokens.len(), 1, "{}", t.dump_log());
    assert_eq!(t.obj_now(tokens[0]).chars.name.as_str(), "Grizzly Bears");
}
