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

/// The card as it is compiled passes.
fn assert_passes(name: &str) {
    let c = check_card(&card(name));
    let left = (c.gaps, c.unmatched_oracle, c.unmatched_rendered);
    assert!(c.pass, "{name} doesn't pass itself: {left:?}");
}

fn assert_seen(name: &str, path: &str, change: impl Fn(&J) -> J) {
    assert_passes(name);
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

/// The names of an ability's named behaviors hold their parameters: the change of one, each
/// time it occurs, is seen.
fn seen_in_a_name(name: &str, face: usize, ability: usize, from: &str, to: &str) {
    fn rename(j: &mut J, from: &str, to: &str) -> usize {
        match j {
            J::Array(v) => v.iter_mut().map(|x| rename(x, from, to)).sum(),
            J::Object(m) => {
                let mut n = m.values_mut().map(|x| rename(x, from, to)).sum();
                if let Some(J::String(s)) = m.get_mut("Custom") {
                    n += s.matches(from).count();
                    *s = s.replace(from, to);
                }
                n
            }
            _ => 0,
        }
    }
    assert_passes(name);
    let mut def = CardDef::clone(&card(name));
    let a = &mut def.faces[face].chars.abilities[ability];
    let mut j = serde_json::to_value(a.as_ref()).unwrap();
    assert!(rename(&mut j, from, to) > 0, "{name}: no {from}");
    *a = Arc::new(serde_json::from_value::<AbilityDef>(j).unwrap());
    assert!(
        !check_card(&def).pass,
        "{name} still passes with {to} for {from}"
    );
}

#[test]
fn the_parameters_of_named_behaviors_are_seen() {
    // "An artifact and a land": both picks know both kinds, and the second what the first was.
    let (land, creature) = (r#"{"Type":"Land"}"#, r#"{"Type":"Creature"}"#);
    let first = |kind: &str| format!(r#"{kind}],"slot":0"#);
    seen_in_a_name("Structural Collapse", 0, 0, &first(land), &first(creature));
    let picked = (r#""picked":4420"#, r#""picked":null"#);
    seen_in_a_name("Structural Collapse", 0, 0, picked.0, picked.1);
    // "The same name as another card in their hand": two of the cards in it.
    let one_in = |zone: &str| format!(r#"[{{"All":{{"And":["Card",{{"InZone":"{zone}"}}"#);
    let (hand, graveyard) = (one_in("Hand"), one_in("Graveyard"));
    seen_in_a_name("Hint of Insanity", 0, 0, &hand, &graveyard);
    // The left door is the left half's (CR 709.5h).
    let rooms = "Bottomless Pool // Locker Room";
    seen_in_a_name(rooms, 0, 0, "door unlocked:0", "door unlocked:1");
    // "If an opponent had an artifact enter": at least one, not none.
    seen_in_a_name("Baloth Cage Trap", 0, 0, "entered:1:", "entered:0:");
    seen_in_a_name("Gandalf of the Secret Fire", 0, 0, "time:3", "time:4");
    seen_in_a_name("Oracle of the Alpha", 0, 1, "conjure:9:", "conjure:8:");
    // "That ~ didn't attack": not once. "Who cast": that player, not "you".
    let times = |n: i32| format!(r#""Ge",{{"Const":{n}}}"#);
    seen_in_a_name("Territorial Hellkite", 0, 2, &times(1), &times(2));
    let caster = (r#"{"who":"Iterated""#, r#"{"who":"You""#);
    seen_in_a_name("Backdraft", 0, 0, caster.0, caster.1);
    // "A nonland card revealed this way": one in an opponent's hand.
    let arbiter = "Alhammarret, High Arbiter";
    seen_in_a_name(arbiter, 0, 1, r#",{"InZone":"Hand"}"#, "");
}

#[test]
fn what_whole_sentences_are_rendered_for_is_seen() {
    // Forms with a rendering of their own say their parts too.
    all_seen(&[
        // "Your second main phase" is a postcombat main phase (CR 505.1a).
        (
            "Ninja Pizza",
            "0.1.kind.Triggered.trigger.Where.trigger.BeginningOf.step",
            json!("Upkeep"),
        ),
        (
            "Gandalf of the Secret Fire",
            "0.0.kind.Triggered.body.effect.Modify.duration",
            json!("UntilSourceLeavesBattlefield"),
        ),
        (
            "Soulfire Eruption",
            "0.0.kind.Spell.body.targets.0.max",
            json!({"Const": 1}),
        ),
        (
            "Soulfire Eruption",
            "0.0.kind.Spell.body.targets.0.what.ObjectOrPlayer.0",
            json!({"Type": "Creature"}),
        ),
        (
            "Goblin Welder",
            "0.0.kind.Activated.body.targets.1.what.Object",
            json!({"And": [{"Type": "Artifact"}, "Card"]}),
        ),
        (
            "Goblin Welder",
            "0.0.kind.Activated.body.targets.0.min.Const",
            json!(0),
        ),
        // "Exile the top three black cards of your graveyard": all three.
        (
            "Spinning Darkness",
            "0.0.kind.Static.effect.CostModifier.change.AlternativeCost.parts.0.Exile.count.Const",
            json!(4),
        ),
        (
            "Ertai's Meddling",
            "0.2.kind.Spell.body.effect.DelayedTrigger.body.effect.If.then.Seq.0.RemoveCounters.n.Const",
            json!(2),
        ),
        (
            "Green Slime",
            "0.1.kind.Triggered.body.targets.0.what.Ability.And.0.Or",
            json!([{"Custom": "stack:triggered ability"}]),
        ),
        // Whoever starts a secret vote or whose doing it is, nothing says.
        (
            "Truth or Consequences",
            "0.0.kind.Spell.body.effect.Seq.0.KeywordActionEx.who",
            json!("EachOpponent"),
        ),
        (
            "Absolving Lammasu",
            "0.1.kind.Triggered.body.effect.KeywordActionEx.who",
            json!("EachPlayer"),
        ),
        (
            "Mirror Room // Fractured Realm",
            "1.0.kind.Static.effect.AdditionalTrigger.sources",
            json!({"ControlledBy": "You"}),
        ),
        // "An equipped creature" isn't "an enchanted creature", said before it.
        (
            "Concord with the Kami",
            "0.0.kind.Triggered.body.modal.modes.2.effect.If.cond.Exists.And.0",
            json!("Enchanted"),
        ),
        // "First strike" doesn't say that a trigger triggers only once.
        (
            "Origin of Captain America",
            "0.0.kind.Triggered.limit",
            json!("Once"),
        ),
    ]);
}

#[test]
fn each_part_of_a_sentence_is_what_the_whole_says() {
    all_seen(&[
        // "Attacking red creatures get +2/+0 and attacking white creatures get +0/+2 until
        // end of turn": both until then.
        (
            "Agrus Kos, Wojek Veteran",
            "0.0.kind.Triggered.body.effect.Seq.0.Modify.duration",
            json!("Permanent"),
        ),
        // "• Each opponent discards two cards and loses 2 life": they do, in a mode too.
        (
            "Junji, the Midnight Sky",
            "0.2.kind.Triggered.body.modal.modes.0.effect.Seq.1.LoseLife.who",
            json!("You"),
        ),
        // "It enters with additional counters": this object.
        (
            "Dominion Saboteur",
            "0.2.kind.Static.effect.Replacement.event.EntersBattlefield",
            json!("Any"),
        ),
        // "Kithkin spells and Soldier spells you cast": both are spells.
        (
            "Ballyrush Banneret",
            "0.0.kind.Static.effect.CostModifier.applies_to.Spells.Or.0.And.1",
            json!("Permanent"),
        ),
        // "Casts a Vampire spell with the same name as a card exiled with ~": a spell needn't
        // be a card.
        (
            "Circle of Confinement",
            "0.1.kind.Triggered.trigger.CastSpell.filter.And.1",
            json!("Card"),
        ),
        (
            "Desert's Hold",
            "0.1.kind.Triggered.intervening_if.Or.1.Compare.0.CardsInGraveyard.1.And.1",
            json!("Permanent"),
        ),
        // "A creature card and/or an enchantment card from among them": in the library.
        (
            "Benefaction of Rhonas",
            "0.0.kind.Spell.body.effect.Seq.1.DigStep.Take.each_of.0",
            json!({"And": [{"Type": "Creature"}, "Card", {"InZone": "Graveyard"}]}),
        ),
        // "A permanent you control becomes the target", not a spell you control.
        (
            "Battle Mammoth",
            "0.1.kind.Triggered.trigger.BecomesTarget.filter",
            json!({"ControlledBy": "You"}),
        ),
        (
            "Avoid Fate",
            "0.0.kind.Spell.body.targets.0.what.Spell.And.2.StackTargets.Targets.objects",
            json!({"ControlledBy": "You"}),
        ),
        (
            "Coalition Flag",
            "0.2.kind.Static.effect.Restriction.MustTarget.what",
            json!({"Subtype": "Flagbearer"}),
        ),
        // "If a Werewolf is dealt damage this way": anyone's.
        (
            "Silver Bolt",
            "0.0.kind.Activated.body.effect.Seq.3.If.cond.And.1.Not.SelMatches.1.Not",
            json!({"And": [{"Subtype": "Werewolf"}, {"OwnedBy": "You"}]}),
        ),
        // "From anywhere other than their hands", not yours.
        (
            "Drannith Magistrate",
            "0.0.kind.Static.effect.Restriction.CantCast.what.Not.And.0.Or.0",
            json!({"And": [{"InZone": "Hand"}, {"OwnedBy": "You"}]}),
        ),
    ]);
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
        // A chapter ability's event, lore counters put on the Saga, has no player.
        (
            "Kumano Faces Kakkazan // Etching of Kumano",
            "0.0.kind.Triggered.body.effect.DealDamage.to.Union.1.All.And.1.ControlledBy",
            json!("TriggerPlayer"),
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
        // "Divided as you choose among any number of targets".
        (
            "Conflagrate",
            "0.0.kind.Spell.body.targets.0.min.Const",
            json!(1),
        ),
        (
            "Meteor Shower",
            "0.0.kind.Spell.body.targets.0.max",
            json!("X"),
        ),
        // An ability on the stack is no spell.
        (
            "Tishana's Tidebinder",
            "0.1.kind.Triggered.body.targets.0.what.Ability",
            json!("Spell"),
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
fn a_card_chosen_is_the_one_then_used() {
    // "Choose a nonland card exiled this way. You may cast that card": not every card exiled.
    all_seen(&[(
        "Author of Shadows",
        "0.0.kind.Triggered.body.effect.Seq.3.WithPlayTerms.effect.GrantPlayPermission.what",
        json!({"Var": 0}),
    )]);
}

#[test]
fn other_in_a_spell_is_other_than_what_it_named() {
    // "Create a ... token ..., then put a +1/+1 counter on each other Wizard token you
    // control", "Regenerate target creature. ... also regenerate each other creature you
    // control", "deals 4 damage to target creature ... Then ~ deals 2 damage to each other
    // creature": other than the spell itself would be every one of them.
    let other_than_the_source = |f: &J| {
        let all = f.as_array().unwrap().iter();
        let mut v: Vec<J> = all
            .filter(|q| q.pointer("/Not/In").is_none())
            .cloned()
            .collect();
        assert!(v.len() < f.as_array().unwrap().len(), "{f}");
        if !v.contains(&json!("Other")) {
            v.push(json!("Other"));
        }
        J::Array(v)
    };
    for (name, path) in [
        (
            "Command the Stage",
            "0.0.kind.Spell.body.effect.Seq.1.AddCounters.what.All.And",
        ),
        (
            "Dark Dabbling",
            "0.0.kind.Spell.body.effect.Seq.2.If.then.Regenerate.what.All.And",
        ),
        (
            "Flames of the Raze-Boar",
            "0.0.kind.Spell.body.effect.Seq.1.If.then.DealDamage.to.All.And",
        ),
    ] {
        assert_seen(name, path, other_than_the_source);
    }
}

#[test]
fn what_no_object_can_be_is_seen() {
    all_seen(&[
        // A spell isn't a permanent: such an ability would never trigger or have a target.
        (
            "Nightpack Ambusher",
            "0.2.kind.Triggered.intervening_if.Not.Compare.0.SpellsCastThisTurn.1",
            json!("Permanent"),
        ),
        (
            "Annul",
            "0.0.kind.Spell.body.targets.0.what.Spell.And.1",
            json!("Permanent"),
        ),
        // "If its power is less than or equal to the revealed card's power".
        (
            "Titan's Presence",
            "0.1.kind.Spell.body.effect.If.cond.Compare.2.PowerOf",
            json!({"Target": 0}),
        ),
        (
            "Raft Security Officer",
            "0.0.kind.Activated.own_cost_changes.0.condition.SelMatches.0.Target",
            json!(1),
        ),
    ]);
}

#[test]
fn who_may_choose_and_what_is_seen() {
    // "Copy that card. You may cast the copy without paying its mana cost": a choice, not
    // something to do.
    assert_seen(
        "Wildfire Devils",
        "0.0.kind.Triggered.body.effect.Seq.3",
        |may| may["May"]["effect"].clone(),
    );
    all_seen(&[
        // "If you would draw a card, you may put a study counter on ~ instead."
        (
            "Pursuit of Knowledge",
            "0.0.kind.Static.effect.Replacement.optional",
            json!(false),
        ),
        // "Divided as you choose among one, two, or three targets."
        (
            "Mogg Mob",
            "0.0.kind.Activated.body.targets.0.chosen_by",
            json!({"Target": 0}),
        ),
    ]);
    // "Enchanted creature becomes the color or colors of your choice."
    assert_seen("Dream Coat", "0.1.kind.Activated.body.effect.Seq", |s| {
        json!([s[1]])
    });
}

#[test]
fn whose_control_a_searched_card_enters_under_is_seen() {
    // "Target player searches their library for a basic land card, puts it onto the
    // battlefield tapped, then shuffles."
    all_seen(&[(
        "Fertilid",
        "0.1.kind.Activated.body.effect.SearchCards.dests.0.to.controller",
        json!("You"),
    )]);
}

#[test]
fn half_of_what_belongs_together_is_seen() {
    // "Changeling" and "is every creature type", which it means.
    assert_seen(
        "Personify",
        "0.0.kind.Spell.body.effect.Seq.2.CreateToken.spec.abilities",
        |a| json!([a[0]]),
    );
    // "The rest" are the cards revealed, but not the one put onto the battlefield.
    assert_seen(
        "Nissa, Leyline Tamer",
        "0.2.kind.Triggered.body.effect.Seq.2.OneMove.Seq.1.DigStep.Rest.from.All.And",
        |f| json!([f[0]]),
    );
    all_seen(&[
        // "Is dealt damage, add that much {R}": before anything was done.
        (
            "Raphael, Ninja Destroyer",
            "0.1.kind.Triggered.body.effect.PersistentMana.AddMana.mana.Amount.1",
            json!("Prev"),
        ),
        // "You may flip a coin": one flip, with nothing to stop.
        (
            "Chaotic Goo",
            "0.1.kind.Triggered.body.effect.May.effect.FlipCoins.may_stop",
            json!(true),
        ),
        (
            "Phyrexian Dreadnought",
            "0.1.kind.Triggered.body.effect.PayOptional.cost.parts.0.AnyNumberOf.part.Sacrifice.\
             filter.And.1.ControlledBy",
            json!("Any"),
        ),
    ]);
}

#[test]
fn a_target_is_described_by_the_ones_before_it() {
    let sharing = "0.0.kind.Triggered.body.targets.1.what.Object.And.2.SharesCardType.Target";
    all_seen(&[
        // "Up to one target creature that player or that planeswalker's controller controls".
        (
            "Soul of Shandalar",
            "0.1.kind.Activated.body.targets.1.what.Object.And.1.ControlledBy.TargetOrController",
            json!(1),
        ),
        // "Target permanent an opponent controls that shares a card type with it".
        ("Daring Thief", sharing, json!(1)),
        // "Another target creature with the same controller".
        (
            "Bioshift",
            "0.0.kind.Spell.body.targets.1.related_to.0",
            json!(1),
        ),
    ]);
}

#[test]
fn which_player_of_several_is_seen() {
    all_seen(&[
        // "Whenever an opponent discards a card or mills one or more cards".
        (
            "Lo and Li, Royal Advisors",
            "0.0.kind.Triggered.trigger.AnyOf.1.Mills",
            json!("You"),
        ),
        (
            "Cemetery Gatekeeper",
            "0.2.kind.Triggered.trigger.AnyOf.1.CastSpell.who",
            json!("You"),
        ),
        // "Each other player": other than the one who cast the spell.
        (
            "Zenith Chronicler",
            "0.0.kind.Triggered.body.effect.Draw.who.Each.Not.Ref",
            json!("You"),
        ),
        // "Spells you cast ...", "you may cast ...".
        (
            "Dracogenesis",
            "0.0.kind.Static.effect.CostModifier.who",
            json!("Any"),
        ),
        // "If an opponent lost 2 or more life this turn": one opponent, and how much.
        (
            "Bloodchief Ascension",
            "0.0.kind.Triggered.intervening_if.Compare.0.OverPlayers.2.EventsThisTurn.0.\
             LosesLife.who",
            json!("Opponent"),
        ),
        (
            "Bloodchief Ascension",
            "0.0.kind.Triggered.intervening_if.Compare.0.OverPlayers.2.EventsThisTurn.1",
            json!("Events"),
        ),
    ]);
}

#[test]
fn one_quality_or_both_is_seen() {
    let or_card = |f: &J| json!({"Or": f["And"].clone()});
    // "A Mountain card or a red card", "a land card or a card with {X} in its mana cost".
    let discard = "0.1.kind.Activated.cost.parts.1.Discard.filter.Or.0";
    let take = "0.1.kind.Triggered.body.effect.Seq.1.DigStep.Take.filter.Or.0";
    assert_seen("Chandra's Regulator", discard, or_card);
    assert_seen("Paradox Surveyor", take, or_card);
    // "Two or more legendary creatures".
    let legendary = "0.0.kind.Triggered.trigger.PlayerAttacksWith.filter";
    assert_seen("Master's Guidance", legendary, or_card);
    // "Instant and sorcery cards in your hand have miracle {2}": no card is both.
    let hand = "0.2.kind.Static.effect.Continuous.affected.And.0";
    assert_seen(
        "Lorehold, the Historian",
        hand,
        |f| json!({"And": f["Or"].clone()}),
    );
}

#[test]
fn what_a_change_of_several_nodes_would_hide_is_seen() {
    all_seen(&[
        // "Those spells cost {G} less to cast if you paid life this way": the green ones.
        (
            "Defiler of Vigor",
            "0.2.kind.Static.effect.CostModifier.applies_to.Spells.And.0",
            json!({"Not": {"Color": "Green"}}),
        ),
        // "It loses "enchant creature card in a graveyard"", which is what it has.
        (
            "Animate Dead",
            "0.1.kind.Triggered.body.effect.Seq.0.Modify.mods.0.LoseKeyword.filter.And.2.InZone",
            json!("Exile"),
        ),
        // "That creature gains "Whenever ~ deals combat damage to a player, copy the exiled
        // card"": the one exiled this way, not one exiled with that creature (CR 607.5).
        (
            "Massimo, the Magician",
            "0.0.kind.Triggered.body.effect.Seq.3.If.then.Seq.1.Modify.mods.0.AddAbility.kind.Triggered.body.effect.Seq.0.CopyCard.what.All.And.0.In",
            json!("Linked"),
        ),
        // "Onto the battlefield under your control", and nothing of tapped.
        (
            "Visions of Dread",
            "0.0.kind.Spell.body.effect.Move.to.tapped",
            json!(true),
        ),
    ]);
    // "If ~ was cast from anywhere other than your hand": a copy wasn't cast (CR 707.10).
    let cast = "0.0.kind.Spell.body.effect.Seq.1.If.cond.And";
    assert_seen("Antiquities on the Loose", cast, |c| json!([c[1]]));
    // "If a card or token would be put into your graveyard".
    let yours = "0.3.kind.Static.effect.Replacement.event.ZoneChange.filter.And";
    assert_seen("Necrodominance", yours, |f| json!([f[0]]));
    // "The rest": whatever they are.
    let rest = "0.0.kind.Static.effect.Replacement.action.Instead.Seq.3.DigStep.Rest.from.All.And";
    assert_seen(
        "Abundance",
        rest,
        |f| json!([f[0], f[1], {"ControlledBy": "You"}]),
    );
    // Each mode of "choose one" notes for itself what "those creatures" are.
    let mode = "0.0.kind.Spell.body.modal.modes.1.effect.Seq";
    assert_seen("Mob Rule", mode, |s| json!([s[1], s[2], s[3]]));
}

#[test]
fn spells_that_are_no_cards_are_seen_to_be_left_out() {
    // A copy of a card that is cast is a spell too (CR 112.1b).
    let cards_only = |f: &J| {
        let mut all = f["And"].as_array().expect("qualities").clone();
        all.push(json!("Card"));
        json!({ "And": all })
    };
    for (name, path) in [
        (
            "The First Sliver",
            "0.1.kind.Static.effect.Continuous.affected",
        ),
        (
            "Raiding Schemes",
            "0.0.kind.Static.effect.Continuous.affected",
        ),
        (
            "Dark Apostle",
            "0.0.kind.Activated.body.effect.NextSpell.filter",
        ),
        // (The card it speaks of is one to draw.)
        (
            "Archmage Emeritus",
            "0.0.kind.Triggered.trigger.AnyOf.0.CastSpell.filter",
        ),
        // Flash: a prepare spell (CR 723.3c) is cast at the times its type allows.
        (
            "Yeva, Nature's Herald",
            "0.1.kind.Static.effect.FlashPermission.what",
        ),
    ] {
        assert_seen(name, path, cards_only);
    }
}

/// `f`, and `quality` too.
fn and(f: &J, quality: J) -> J {
    json!({ "And": [f, quality] })
}

#[test]
fn a_quality_of_the_wrong_object_is_seen() {
    // "Whenever ~ or another nontoken creature you control enters": ~ itself may be a token, and
    // is no other than itself.
    let or_another = "0.2.kind.Triggered.trigger";
    let (hits, enters) = ("DealsDamage.source", "EntersBattlefield");
    for (name, event, quality) in [
        ("Tyranid Harridan", hits, json!("Other")),
        ("Angelic Sell-Sword", enters, json!({"Not": "Token"})),
    ] {
        let path = format!("{or_another}.{event}");
        assert_seen(name, &path, |f| and(f, quality.clone()));
    }
    // "Target creature and each other creature that shares a color with it": the source can be
    // one of those.
    let each_other = "0.0.kind.Activated.body.effect.PreventDamage.to.Union.1.All";
    assert_seen("Wojek Apothecary", each_other, |f| and(f, json!("Other")));
    // "Return ~ from your graveyard to your hand", whatever it is there.
    let itself = "0.1.kind.Activated.body.effect.Move.what.All";
    assert_seen("Eternal Dragon", itself, |f| {
        and(f, json!({"Type": "Creature"}))
    });
    // "For each other creature you control": other than the enchanted one.
    let others = "0.2.kind.Static.effect.Continuous.mods.0.ModifyPT.1.Mul.1.Count";
    assert_seen("Conclave's Blessing", others, |f| and(f, json!("Other")));
    // A red creature or planeswalker, whoever owns it.
    let owned = |f: &J| and(f, json!({"OwnedBy": "You"}));
    let target = "0.0.kind.Spell.body.targets.0.what.Object";
    assert_seen("Chandra's Defeat", target, owned);
    let spells = "0.1.kind.Static.effect.CostModifier.applies_to.Spells";
    assert_seen("Stormscape Familiar", spells, owned);
}

#[test]
fn the_card_taken_is_told_from_the_cards_looked_at() {
    // "Look at the top six cards of your library. You may reveal a creature card ... from
    // among them and put it onto the battlefield": "it" isn't all six.
    let taken = "0.1.kind.Activated.body.effect.Seq.1";
    assert_seen("Loot, Exuberant Explorer", taken, |step| {
        let mut reveal = step.clone();
        let take = reveal.pointer_mut("/DigStep/Take").unwrap();
        let all = json!({"Move": {"what": {"Var": vars::DUG}, "to": take["to"]}});
        take["up_to"] = json!(false);
        take["to"]["zone"] = json!("Library");
        take["to"]["controller"] = J::Null;
        take["to"]["position"] = json!({"FromTop": 0});
        json!({"May": {"who": "You", "effect": {"Seq": [reveal, all]}}})
    });
}

#[test]
fn where_cards_are_searched_and_discarded_from_is_seen() {
    let elsewhere = |f: &J| and(f, json!({"InZone": "Graveyard"}));
    let search = "0.2.kind.Activated.body.effect.Seq.0.Search.filter.And.0.Or.1";
    assert_seen("Spinewoods Armadillo", search, elsewhere);
    let discarded = "0.0.kind.Triggered.trigger.Discards.filter";
    assert_seen("Waste Not", discarded, elsewhere);
    // "Search your library and/or graveyard": either is enough.
    let either = "0.0.kind.Spell.body.effect.Seq.1.May.effect.SearchCards.zones_optional";
    assert_seen("Vraska's Scorn", either, |_| json!(false));
}

#[test]
fn whose_things_an_instruction_is_about_is_seen() {
    all_seen(&[
        // "You may sacrifice a token or a land": yours (CR 701.21a).
        (
            "West Wind Avatar",
            "0.1.kind.Triggered.body.effect.Seq.0.May.effect.Sacrifice.filter.And.1.ControlledBy",
            json!("NotYou"),
        ),
        // "Until your next turn, spells your opponents cast cost {1} more to cast".
        (
            "Tax Collector",
            "0.0.kind.Triggered.body.modal.modes.0.effect.AddPlayerEffect.effect.CostModifier.who",
            json!("Opponent"),
        ),
        // The two piles made of the cards revealed, not those a player made of their own.
        (
            "Epiphany at the Drownyard",
            "0.0.kind.Spell.body.effect.Seq.2.Piles.Choose.of",
            json!("You"),
        ),
        // "Each player who drew a card this way".
        (
            "Kwain, Itinerant Meddler",
            "0.0.kind.Activated.body.effect.Seq.4.ForEachPlayer.effect.Seq.2.If.cond.Compare.1",
            json!("Le"),
        ),
    ]);
    // "When ~ leaves the battlefield, that player gains 6 life": the one who lost it.
    cr!("607.2e");
    let loses = "0.0.kind.Triggered.body.effect.Seq";
    assert_seen("Laquatus's Champion", loses, |s| json!([s[1]]));
}

#[test]
fn a_flip_that_is_won_is_called() {
    cr!("705.2");
    let flips = "0.1.kind.Activated.body.effect.FlipCoins.call";
    assert_seen("Tavern Scoundrel", flips, |_| json!(false));
}

#[test]
fn what_a_second_sentence_repeats_or_changes_is_seen() {
    let quality = json!({"Not": "Token"});
    // "Sacrifices half the creatures they control": those are the ones counted.
    let half = "0.2.kind.Spell.body.effect.If.then.ForEachPlayer.effect.AsPlayer.effect.Sacrifice";
    let counted = format!("{half}.count.Div.0.Count.And");
    assert_seen("Vona's Hunger", &counted, |f| json!([f[1]]));
    // "You choose the permanents for each player instead": the same permanents.
    let again = "0.0.kind.Spell.body.effect.If.then.Seq.1.KeepAndSacrificeRest.keep.1";
    assert_seen("Mythos of Snapdax", again, |f| and(f, quality.clone()));
    // "If a spell cast ... this way would be put into your graveyard, exile it instead",
    // however long it takes; "gain control of it. It gains haste until end of turn".
    let instead = "0.0.kind.Triggered.body.effect.Seq.1.AddReplacement";
    let gale = "Gale, Waterdeep Prodigy";
    assert_seen(gale, &format!("{instead}.duration"), |_| json!("ThisTurn"));
    assert_seen(
        gale,
        &format!("{instead}.def.action.MoveInstead.zone"),
        |_| json!("Hand"),
    );
    let control = "0.1.kind.Spell.body.effect.Seq.1.GainControl.duration";
    assert_seen("Spinal Embrace", control, |_| json!("EndOfTurn"));
}

#[test]
fn what_a_later_time_and_if_you_do_cover_is_seen() {
    // "At the beginning of the next combat this turn, gain control of that creature until end
    // of turn. Untap it. It gains haste until end of turn.": all of it then.
    let the_rest_at_once = |steps: &J| {
        let mut steps = steps.as_array().unwrap().clone();
        let later = &mut steps.last_mut().unwrap()["DelayedTrigger"]["body"]["effect"];
        let mut done = later["Seq"].as_array().unwrap().clone();
        *later = done.remove(0);
        steps.extend(done);
        J::Array(steps)
    };
    for name in ["The Wrath of Khan", "U.S.S. Farragut, Bold Explorer"] {
        let steps = "0.0.kind.Triggered.body.effect.Seq";
        assert_seen(name, steps, the_rest_at_once);
    }
    // "Sacrifice it and attach ~ to a creature you control. If you do, ...": both.
    let done = "0.1.kind.Triggered.body.effect.Seq.2.If.cond";
    for only in [json!("PrevHappened"), json!({"And": ["PrevHappened"]})] {
        assert_seen("Breath of Fury", done, |_| only.clone());
    }
}

#[test]
fn what_undoes_itself_or_can_never_be_is_seen() {
    let swapped = |v: &J| {
        let v = v.as_array().expect("a list");
        J::Array(v.iter().rev().cloned().collect())
    };
    // "Becomes a Treasure artifact with "..." and loses all other card types and abilities":
    // not the one it gets.
    let mods = "0.2.kind.Activated.body.effect.Modify.mods";
    assert_seen("Vraska, Betrayal's Sting", mods, swapped);
    // "If target player has fewer than nine poison counters, they get a number ... equal to
    // the difference": nine less theirs, not theirs less nine.
    let n = "0.3.kind.Activated.body.effect.If.then.AddPlayerCounters.n.Diff";
    assert_seen("Vraska, Betrayal's Sting", n, swapped);
    // Before anything was exiled, "those cards" are none; "that many" is of nothing.
    let steps = "0.0.kind.Spell.body.effect.Seq";
    assert_seen("Morningtide's Light", steps, |s| json!([s[1], s[0], s[2]]));
    all_seen(&[
        (
            "Light of Promise",
            "0.1.kind.Static.effect.Continuous.mods.0.AddAbility.kind.Triggered.body.effect.AddCounters.n",
            json!("Prev"),
        ),
        ("Meteor Shower", "0.0.kind.Spell.body.targets.0.max.Sum.0", json!("Prev")),
        // "You gain life equal to the life lost this way": casting a spell has no amount.
        (
            "Tormented Hero",
            "0.1.kind.Triggered.body.effect.Seq.1.GainLife.n",
            json!("EventAmount"),
        ),
        (
            "Genesis Device",
            "0.1.kind.Activated.body.effect.Seq.2.StoreValue.value.CountSel",
            json!("This"),
        ),
        // "~ has all activated and triggered abilities of the last chosen card".
        (
            "Koh, the Face Stealer",
            "0.2.kind.Activated.body.effect.NoteLinked.replace",
            json!(false),
        ),
        (
            "Koh, the Face Stealer",
            "0.3.kind.Static.effect.Continuous.mods.0.AddAbilitiesOf.which.except",
            json!("Any"),
        ),
        // Instant and sorcery cards aren't permanent cards.
        (
            "Invade the City",
            "0.0.kind.Spell.body.effect.KeywordActionEx.n.Max.0.Count.And.1",
            json!("PermanentCard"),
        ),
        // A token is no card and no spell, and a permanent is no spell.
        ("The Master, Multiplied", "0.1.kind.Static.effect.LegendRuleExempt.And.0", json!("Card")),
        ("The Master, Multiplied", "0.1.kind.Static.effect.LegendRuleExempt.And.0", json!("Spell")),
        ("Mirror Box", "0.0.kind.Static.effect.LegendRuleExempt.And.0", json!("Spell")),
        ("Upheaval", "0.0.kind.Spell.body.effect.Move.what.All", json!("Spell")),
        (
            "Precognition Field",
            "0.1.kind.Static.effect.PlayPermission.what.Or.1.And.1",
            json!("Permanent"),
        ),
        (
            "Marisi, Breaker of the Coil",
            "0.0.kind.Static.effect.Restriction.CantCast.what",
            json!("Permanent"),
        ),
        // "The cards exiled with it" are in exile.
        (
            "Toluz, Clever Conductor",
            "0.2.kind.Triggered.body.effect.Move.what.All.And.1",
            json!({"InZone": "Hand"}),
        ),
        // The spell cast this way enters once.
        (
            "Noctis, Prince of Lucis",
            "0.1.kind.Static.effect.PlayPermission.terms.on_cast.AddReplacement.uses",
            json!(0),
        ),
    ]);
}

#[test]
fn a_token_just_exiled_is_not_counted_as_a_card() {
    // "Exile target creature. Then if there are three or more cards exiled with ~": a token
    // is still in exile then, and no card.
    let count = "0.0.kind.Activated.body.effect.Seq.1.If.cond.Compare.0.Count";
    assert_seen(
        "Profane Procession // Tomb of the Dusk Rose",
        count,
        |f| json!({"And": [f["And"][1], f["And"][2]]}),
    );
}

#[test]
fn what_you_dont_control_you_dont_sacrifice() {
    // "Target creature you control deals damage ... Then sacrifice it": if it's still yours.
    // (The engine has the controller of each object named sacrifice it.)
    let then = "1.0.kind.Spell.body.effect.Seq.1";
    assert_seen("Callous Sell-Sword // Burn Together", then, |asks| {
        asks["If"]["then"].clone()
    });
}

#[test]
fn abilities_of_permanents_and_of_sources_are_told_apart() {
    // "An ability of a creature" is one of a permanent, "of an artifact source" of any
    // artifact card or spell too.
    cr!("109.2");
    let anywhere = |f: &J| json!({"And": [f["And"][1]]});
    let source = "0.0.kind.Triggered.trigger.AbilityActivated.source";
    assert_seen("Immolation Shaman", source, anywhere);
    let sources = "0.0.kind.Static.effect.AdditionalTrigger.sources";
    assert_seen(
        "Katara, the Fearless",
        sources,
        |f| json!({"And": [f["And"][0], f["And"][1]]}),
    );
    let spend = "body.effect.AddMana.restriction.AnyOf.1.ActivateAbilityOf";
    let creature = json!({"Type": "Creature"});
    let artifact = json!({"And": [{"Type": "Artifact"}, {"InZone": "Battlefield"}]});
    all_seen(&[
        (
            "Castle Garenbrig",
            &format!("0.2.kind.Activated.{spend}"),
            creature,
        ),
        (
            "Fabrication Foundry",
            &format!("0.0.kind.Activated.{spend}"),
            artifact,
        ),
    ]);
    // "Can't be countered by blue or black spells": abilities of theirs can counter them.
    let by =
        "0.0.kind.Spell.body.effect.Seq.0.AddPlayerEffect.effect.Rule.rule.CantBeCounteredBy.by";
    assert_seen("Autumn's Veil", by, |f| f["And"][0].clone());
}

#[test]
fn station_boxes_are_the_printed_ones() {
    cr!("722.2b", "722.2c");
    // The power/toughness box isn't in the text, so the round trip can't compare it: every
    // station card's ability makes it a creature with the printed power and toughness, once,
    // from the number of charge counters that its text prints.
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
        let mut boxes = Vec::new();
        let mut levels = Vec::new();
        for a in &def.front().chars.abilities {
            let kind = serde_json::to_value(&a.kind).unwrap();
            let here = set_pts(&kind);
            if !here.is_empty() {
                levels.push(kind["Static"]["condition"]["Compare"].clone());
            }
            boxes.extend(here);
        }
        match printed {
            (Some(p), Some(t)) => {
                assert_eq!(boxes, [json!([{"Const": p}, {"Const": t}])], "{}", c.name);
                let level = box_level(c.oracle_text.as_deref().unwrap_or_default());
                let counters = json!({"CountersOn": ["This", "charge"]});
                assert_eq!(
                    levels,
                    [json!([counters, "Ge", {"Const": level}])],
                    "{}",
                    c.name
                );
                n += 1;
            }
            _ => assert!(boxes.is_empty(), "{}: {boxes:?}", c.name),
        }
    }
    assert!(n > 30, "{n} station cards with a box");
}

/// The number of charge counters a station card's text prints for its power/toughness box:
/// "It's an artifact creature at 8+" in the reminder text or, without one, its only "8+".
fn box_level(text: &str) -> i64 {
    let digits = |s: &str| {
        let n: String = s.chars().take_while(char::is_ascii_digit).collect();
        n.parse::<i64>().ok()
    };
    if let Some((_, r)) = text.split_once("creature at ") {
        return digits(r).expect("a number");
    }
    let levels: Vec<i64> = (text.lines())
        .filter(|l| {
            l.trim_start_matches(|c: char| c.is_ascii_digit())
                .starts_with('+')
        })
        .filter_map(digits)
        .collect();
    assert_eq!(levels.len(), 1, "{text}");
    levels[0]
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
