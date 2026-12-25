//! Changed compiled forms that the Oracle round trip must not let through: each is one node
//! of a real card's compiled form replaced by another (`mtg-tools roundtrip --mutate` found
//! that such forms used to pass, docs/ROUNDTRIP.md, "The mutations"), so that a compiler that
//! read the card that way would be noticed. And what the text doesn't show: the
//! power/toughness boxes of station cards.

use mtg_data::cr;
use mtg_engine::ability::*;
use mtg_engine::card::{card, parse_pt, CardDb, CardDef};
use mtg_engine::oracle::render::compare::check_card;
use serde_json::{json, Value as J};
use std::sync::Arc;

/// The card with one node of its compiled form replaced: `path` is
/// "face.ability.kind....", as `roundtrip --mutate` writes it.
fn changed(name: &str, path: &str, change: impl Fn(&J) -> J) -> CardDef {
    let mut def = CardDef::clone(&card(name));
    let mut parts = path.split('.');
    let mut index = || parts.next().unwrap().parse::<usize>().unwrap();
    let (face, i) = (index(), index());
    let ability = &mut def.faces[face].chars.abilities[i];
    let mut j = serde_json::to_value(ability.as_ref()).unwrap();
    let pointer: String = parts.map(|p| format!("/{p}")).collect();
    let node = j
        .pointer_mut(&pointer)
        .unwrap_or_else(|| panic!("{name} has no {path}"));
    let new = change(node);
    assert_ne!(*node, new, "{name}: {path} is that already");
    *node = new;
    *ability = Arc::new(serde_json::from_value::<AbilityDef>(j).unwrap());
    def
}

fn assert_seen(name: &str, path: &str, change: impl Fn(&J) -> J) {
    assert!(check_card(&card(name)).pass, "{name} doesn't pass itself");
    let def = changed(name, path, change);
    assert!(
        !check_card(&def).pass,
        "{name} still passes with {path} changed"
    );
}

/// Each change is seen: (card, node, what it becomes).
fn all_seen(changes: &[(&str, &str, J)]) {
    for (name, path, to) in changes {
        assert_seen(name, path, |_| to.clone());
    }
}

#[test]
fn a_condition_of_part_of_a_sentence_is_seen() {
    // "As long as you control eight or more lands, ~ gets +1/+0 and can't be blocked": the
    // condition is both parts'.
    all_seen(&[
        ("Vortex Runner", "0.0.kind.Static.condition", J::Null),
        ("Vortex Runner", "0.1.kind.Static.condition", J::Null),
        (
            "Doubling Season",
            "0.0.kind.Static.condition",
            json!("PrevHappened"),
        ),
        ("Expedition Lookout", "0.1.kind.Static.condition", J::Null),
        ("Thunderfoot Baloth", "0.1.kind.Static.condition", J::Null),
    ]);
}

#[test]
fn whose_and_which_things_pay_a_cost_is_seen() {
    let filter = "0.0.kind.Activated.cost.parts.0.TapUntapped.filter.And.1";
    all_seen(&[
        (
            "Adaptive Gemguard",
            filter,
            json!({"ControlledBy": "Active"}),
        ),
        (
            "Adaptive Gemguard",
            filter,
            json!({"Not": {"ControlledBy": "You"}}),
        ),
    ]);
}

#[test]
fn the_roles_of_an_event_are_those_it_has() {
    // "It" of "whenever ~ attacks" is no target, and "that much" is the event's damage, not
    // what an instruction before the first did.
    all_seen(&[
        (
            "Akroan Hoplite",
            "0.0.kind.Triggered.body.effect.Modify.what",
            json!("AllTargets"),
        ),
        (
            "Akroan Hoplite",
            "0.0.kind.Triggered.body.effect.Modify.what",
            json!({"Target": 0}),
        ),
        (
            "Balefire Dragon",
            "0.1.kind.Triggered.body.effect.DealDamage.amount",
            json!("Prev"),
        ),
        (
            "Flesh Reaver",
            "0.0.kind.Triggered.body.effect.DealDamage.amount",
            json!("Prev"),
        ),
    ]);
}

#[test]
fn how_targets_are_chosen_and_divided_is_seen() {
    all_seen(&[
        (
            "Cragsmasher Yeti",
            "0.1.kind.Triggered.body.targets.0.divide",
            json!({"Const": 1}),
        ),
        (
            "Broodlord",
            "0.1.kind.Triggered.body.targets.0.divide_up_to",
            json!(true),
        ),
        // "Creature with flying": an uncrewed Vehicle can have flying too.
        (
            "Plummet",
            "0.0.kind.Spell.body.targets.0.what.Object",
            json!({"HasKeyword": "Flying"}),
        ),
    ]);
}

#[test]
fn what_a_case_solved_trigger_says_is_seen() {
    let t = "0.1.kind.Triggered";
    let name = "Case of the Crimson Pulse";
    assert_seen(name, &format!("{t}.trigger.BeginningOf.whose"), |_| {
        json!("Active")
    });
    // "... if this Case isn't solved" (CR 720.3a) is what "To solve" says too.
    assert_seen(name, &format!("{t}.intervening_if"), |c| {
        c["And"][0].clone()
    });
}

#[test]
fn player_noted_before_control_changes_is_noted_before() {
    // The controller an instruction names later is the one before the change of control.
    assert_seen(
        "Rules of Acquisition",
        "0.0.kind.Spell.body.modal.modes.0.effect.Seq",
        |s| {
            let mut v = s.as_array().unwrap().clone();
            v.swap(0, 1);
            J::Array(v)
        },
    );
}

#[test]
fn what_a_whole_construct_stands_for_is_compared_whole() {
    // Constructs rendered as one phrase: the phrase stands for that form only.
    all_seen(&[
        (
            "Drain Life",
            "0.1.kind.Spell.body.effect.Seq.0.StoreValue.value.If.2.If.0.SelMatches.1.Type",
            json!("Artifact"),
        ),
        (
            "Iridescent Hornbeetle",
            "0.0.kind.Triggered.body.effect.CreateToken.count.EventsThisTurn.0.CountersPutBy.who",
            json!("Active"),
        ),
        (
            "Aether Web",
            "0.3.kind.Static.effect.Restriction.BlockIgnoringEvasion.attackers",
            json!("Attacking"),
        ),
        (
            "Doubling Season",
            "0.1.kind.Static.effect.Replacement.event.PutCountersMatching.by",
            json!("Any"),
        ),
        (
            "Delay",
            "0.0.kind.Spell.body.effect.Seq.1.ForEach.effect.If.cond.SelMatches.1.And.1",
            json!({"HasKeyword": "Suspend"}),
        ),
        (
            "Council's Judgment",
            "0.0.kind.Spell.body.effect.Seq.0.KeywordActionEx.n",
            json!({"Const": 2}),
        ),
    ]);
}

#[test]
fn what_the_rules_decide_about_an_ability_is_seen() {
    cr!("604.3a", "605.1a", "605.1b", "606.2");
    all_seen(&[
        // "{T}: Add {C}{C}." is a mana ability, one that also moves a card from
        // a library isn't ("{2}, {T}, Sacrifice ~: Add {W}{U}. Draw a card.").
        (
            "Sol Ring",
            "0.0.kind.Activated.is_mana_ability",
            json!(false),
        ),
        (
            "Skycloud Egg",
            "0.0.kind.Activated.is_mana_ability",
            json!(true),
        ),
        (
            "Prodigal Sorcerer",
            "0.0.kind.Activated.is_mana_ability",
            json!(true),
        ),
        (
            "Wild Growth",
            "0.1.kind.Triggered.is_mana_ability",
            json!(false),
        ),
        (
            "Balefire Dragon",
            "0.1.kind.Triggered.is_mana_ability",
            json!(true),
        ),
        (
            "Ajani Vengeant",
            "0.0.kind.Activated.is_loyalty",
            json!(false),
        ),
        ("Tarmogoyf", "0.0.kind.Static.is_cda", json!(false)),
        ("Vortex Runner", "0.0.kind.Static.is_cda", json!(true)),
    ]);
}

#[test]
fn a_word_the_text_doesnt_have_is_seen() {
    all_seen(&[
        // "If you cast it any time a sorcery couldn't have been cast, ..."
        (
            "Armor of Thorns",
            "0.1.kind.Static.effect.Replacement.event.EntersBattlefield",
            json!("Any"),
        ),
        (
            "Arc Trail",
            "0.0.kind.Spell.body.targets.1.distinct_from",
            json!([]),
        ),
        (
            "Alchemist's Talent",
            "0.2.kind.Static.condition.Compare.2.Const",
            json!(3),
        ),
        (
            "Brutal Hordechief",
            "0.1.kind.Activated.body.effect.Seq.0.AddRestriction.duration",
            json!("Permanent"),
        ),
        (
            "Animist's Awakening",
            "0.0.kind.Spell.body.effect.Seq.1.OneMove.Seq.0.DigStep.Take.random",
            json!(true),
        ),
    ]);
}

#[test]
fn station_boxes_are_the_printed_ones() {
    cr!("722.2b", "722.2c");
    // The power/toughness box isn't in the text, so the round trip can't compare it: every
    // station card's ability makes it a creature with the printed power and toughness, once.
    let mut n = 0;
    for c in mtg_data::cards().iter() {
        if !c.keywords.iter().any(|k| k.eq_ignore_ascii_case("station")) {
            continue;
        }
        let Some(def) = CardDb::global()
            .get(&c.name)
            .filter(|d| d.is_fully_supported())
        else {
            continue;
        };
        let printed = (
            parse_pt(c.power.as_deref()).0,
            parse_pt(c.toughness.as_deref()).0,
        );
        assert_eq!(def.front().chars.power, None, "{}", c.name);
        let boxes: Vec<_> = def
            .front()
            .chars
            .abilities
            .iter()
            .flat_map(|a| set_pts(&serde_json::to_value(&a.kind).unwrap()))
            .collect();
        match printed {
            (Some(p), Some(t)) => {
                assert_eq!(boxes, [json!([{"Const": p}, {"Const": t}])], "{}", c.name);
                n += 1;
            }
            _ => assert!(boxes.is_empty(), "{}: {boxes:?}", c.name),
        }
    }
    assert!(n > 30, "{n} station cards with a box");
}

/// The `SetPT`s of a compiled form that are for the card itself.
fn set_pts(j: &J) -> Vec<J> {
    match j {
        J::Array(v) => v.iter().flat_map(set_pts).collect(),
        J::Object(m) if m.contains_key("Triggered") || m.contains_key("Activated") => vec![],
        J::Object(m) => m
            .iter()
            .flat_map(|(k, v)| {
                if k == "SetPT" {
                    vec![v.clone()]
                } else {
                    set_pts(v)
                }
            })
            .collect(),
        _ => vec![],
    }
}
