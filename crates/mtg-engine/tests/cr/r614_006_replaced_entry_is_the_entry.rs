//! CR 614.6: a permanent whose entering was replaced by an effect that puts it onto the
//! battlefield all the same (Mox Diamond's "you may discard a land card instead. If you do,
//! put this artifact onto the battlefield.") is the one the original instruction put there:
//! it enters as that instruction says (tapped, with a counter on it), and what else that
//! instruction says about "it" applies to it (register
//! `replaced-entry-is-the-entry-as-modified`).

use crate::r105_util::card_with;
use mtg_engine::ability::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn an_unearthed_mox_diamond_gains_haste_and_is_exiled() {
    cr!("614.6", "702.84a");
    ruling!(
        "Mishra, Tamer of Mak Fawa",
        "Unearth grants haste to the permanent that's returned to the battlefield (even if it's not a creature card)."
    );
    ruling!(
        "Mishra, Tamer of Mak Fawa",
        "At the beginning of the next end step, a permanent returned to the battlefield with unearth is exiled."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    for wait in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mishra, Tamer of Mak Fawa");
        let mox = t.graveyard(P0, "Mox Diamond");
        t.hand(P0, "Forest");
        for l in ["Swamp", "Mountain", "Wastes"] {
            t.battlefield(P0, l);
        }
        // Its own ability, then the unearth Mishra gives it.
        t.activate(P0, mox, 1, &[]).unwrap();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(t.on_battlefield(mox), "{}", t.dump_log());
        assert!(t.in_graveyard(P0, "Forest"));
        assert!(t.obj_now(mox).chars.has_keyword(KeywordKind::Haste));
        if wait {
            t.advance_to(P0, Step::End);
            t.resolve_all();
        } else {
            // "... or if it would leave the battlefield."
            let now = t.g.current(mox);
            t.g.destroy(now, None);
        }
        assert_eq!(t.zone(mox), Zone::Exile, "{}", t.dump_log());
    }
}

#[test]
fn a_warped_copy_of_mox_diamond_is_exiled() {
    cr!("614.6", "702.185a", "707.5");
    ruling!(
        "Sculpting Steel",
        "Any \"as enters\" or \"enters with\" abilities of the chosen artifact will also work."
    );
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "instead-of-entering-keeps-the-copy"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 3);
    // "Artifact cards and red creature cards in your hand have warp {2}{R}."
    t.battlefield(P0, "Tannuk, Steadfast Second");
    let original = t.battlefield(P1, "Mox Diamond");
    let steel = t.hand(P0, "Sculpting Steel");
    t.hand(P0, "Forest");
    t.cast(P0, steel)
        .method(CastMethod::Keyword(KeywordKind::Warp))
        .go();
    t.answer_choose(P0, &[Entity::Object(original)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.on_battlefield(steel), "{}", t.dump_log());
    assert_eq!(t.obj_now(steel).chars.name.as_str(), "Mox Diamond");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(steel), Zone::Exile, "{}", t.dump_log());
}

#[test]
fn putting_a_lotus_vale_onto_the_battlefield_is_done_whatever_becomes_of_it() {
    cr!("614.6", "118.12");
    ruling!(
        "Cultivator Colossus",
        "The process is repeated until you decline to put a land card onto the battlefield."
    );
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "if-you-do-holds-though-the-action-was-replaced"
    );
    // "When this creature enters, you may put a land card from your hand onto the battlefield
    // tapped. If you do, draw a card and repeat this process.": the player did it, even if
    // Lotus Vale, with one untapped land to sacrifice, went to the graveyard instead. (Where
    // it went counts for "if you didn't put a card onto the battlefield this way": see Rulik
    // Mons in `r118_012_if_you_do_replaced.rs`.)
    for (untapped, chosen) in [(2, true), (1, true), (2, false)] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Shock");
        let forests = t.lands(P0, "Forest", 7);
        let vale = t.hand(P0, "Lotus Vale");
        let colossus = t.hand(P0, "Cultivator Colossus");
        t.cast(P0, colossus).go();
        for (i, l) in forests.into_iter().enumerate() {
            t.g.obj_mut(l).tapped = i >= untapped;
        }
        t.answer_yes(P0, chosen);
        t.answer_choose(P0, &[Entity::Object(vale)]);
        t.resolve_all();
        let entered = chosen && untapped == 2;
        assert_eq!(t.on_battlefield(vale), entered, "{}", t.dump_log());
        // Tapped, as the instruction says.
        assert_eq!(t.obj_now(vale).tapped, entered, "{}", t.dump_log());
        assert_eq!(t.in_hand(P0, "Shock"), chosen, "{}", t.dump_log());
    }
}

#[test]
fn a_mox_diamond_spell_that_resolved_was_cast() {
    cr!("614.6");
    ruling!(
        "Containment Priest",
        "Containment Priest's last ability won't affect any creatures that were cast"
    );
    ruling!(
        "Containment Priest",
        "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    // "Whenever another nontoken creature you control enters, if it wasn't cast, create a token
    // that's a copy of that creature ...", and "Whenever a creature enters, if it was cast,
    // exile it ...".
    for (watcher, cast) in [
        ("Containment Priest", true),
        ("Containment Priest", false),
        ("Preston, the Vanisher", true),
        ("Preston, the Vanisher", false),
        ("Mirror of Life Trapping", true),
        ("Mirror of Life Trapping", false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "March of the Machines");
        t.battlefield(P0, "Glorious Anthem");
        t.battlefield(P0, watcher);
        let mox = t.hand(P0, "Mox Diamond");
        // The second one for the token copying it.
        t.hand(P0, "Forest");
        t.hand(P0, "Forest");
        if cast {
            t.cast(P0, mox).go();
        } else {
            t.lands(P0, "Island", 3);
            let spell = t.hand(P0, "Show and Tell");
            t.cast(P0, spell).go();
            // Each player may take part.
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(mox)]);
        }
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve_all();
        let exiled = match watcher {
            "Containment Priest" => !cast,
            "Mirror of Life Trapping" => cast,
            _ => false,
        };
        let zone = if exiled {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(t.zone(mox), zone, "{watcher} {cast}: {}", t.dump_log());
        let copies = usize::from(watcher == "Preston, the Vanisher" && !cast);
        let moxen = usize::from(!exiled) + copies;
        let there = t.named_on_battlefield("Mox Diamond").len();
        assert_eq!(there, moxen, "{watcher} {cast}: {}", t.dump_log());
    }
}

/// P0 casts `spell`, targeting `targets`, with the mana of `mana`, and it resolves with the
/// lands `untapped` as P0's only untapped ones.
fn cast_with_untapped(
    t: &mut TestGame,
    spell: &str,
    targets: &[ObjectId],
    mana: &[&str],
    untapped: &[&str],
) {
    for l in mana {
        t.battlefield(P0, l);
    }
    for o in targets {
        t.answer_targets(P0, &[Entity::Object(*o)]);
    }
    let spell = t.hand(P0, spell);
    t.cast(P0, spell).go();
    for l in untapped {
        t.battlefield(P0, l);
    }
    t.resolve_all();
}

#[test]
fn a_lotus_vale_put_onto_the_battlefield_tapped_enters_tapped() {
    cr!("614.6", "616.1");
    ruling!(
        "Spelunking",
        "If a land you control is simply put onto the battlefield tapped without a replacement effect being applied, it always enters untapped if you control Spelunking."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    // "Return all land cards from your graveyard to the battlefield tapped.", without and with
    // "Lands you control enter untapped.", whichever effect is applied first.
    for first in ["", "Spelunking", "Lotus Vale"] {
        let mut t = TestGame::new(2);
        let vale = t.graveyard(P0, "Lotus Vale");
        if !first.is_empty() {
            t.battlefield(P0, "Spelunking");
            let index = usize::from(first == "Lotus Vale");
            t.answer(P0, DecisionKind::Replacement, Answer::Index(index));
        }
        cast_with_untapped(
            &mut t,
            "Splendid Reclamation",
            &[],
            &["Forest"; 4],
            &["Plains"; 2],
        );
        let orders: Vec<Vec<String>> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseReplacement { options } => Some(options),
                _ => None,
            })
            .collect();
        match first {
            "" => assert!(orders.is_empty(), "{orders:?}"),
            _ => {
                assert_eq!(orders.len(), 1, "{orders:?}");
                let index = usize::from(first == "Lotus Vale");
                assert!(orders[0][index].starts_with(first), "{orders:?}");
            }
        }
        assert!(t.on_battlefield(vale), "{first}: {}", t.dump_log());
        assert!(t.named_on_battlefield("Plains").is_empty());
        let tapped = first.is_empty();
        assert_eq!(t.obj_now(vale).tapped, tapped, "{first}: {}", t.dump_log());
    }
}

#[test]
fn a_mox_diamond_enters_with_the_counters_the_effect_puts_on_it() {
    cr!("614.6", "122.6");
    interp!("replaced-entry-is-the-entry-as-modified");
    // "Return target permanent card from your graveyard to the battlefield with a hexproof
    // counter and an indestructible counter on it."
    let mut t = TestGame::new(2);
    let mox = t.graveyard(P0, "Mox Diamond");
    t.hand(P0, "Forest");
    t.answer_yes(P0, true);
    let mana = ["Plains", "Swamp", "Forest", "Wastes", "Wastes", "Wastes"];
    cast_with_untapped(&mut t, "Perennation", &[mox], &mana, &[]);
    assert!(t.on_battlefield(mox), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Forest"), "{}", t.dump_log());
    for kind in ["hexproof", "indestructible"] {
        assert_eq!(t.counters(mox, kind), 1, "{kind}: {}", t.dump_log());
    }
}

#[test]
fn the_instruction_says_what_a_permanent_whose_entering_was_replaced_is() {
    cr!("614.6", "611.2e");
    ruling!(
        "Arbiter of the Ideal",
        "The permanent will be an enchantment as it enters the battlefield and will cause constellation abilities of permanents you control to trigger."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    // "... If it's an artifact, creature, or land card, you may put it onto the battlefield with
    // a manifestation counter on it. That permanent is an enchantment in addition to its other
    // types."
    let mut t = TestGame::new(2);
    // "Whenever this creature or another enchantment you control enters, draw a card."
    t.battlefield(P0, "Eidolon of Blossoms");
    let arbiter = t.battlefield(P0, "Arbiter of the Ideal");
    t.lands(P0, "Plains", 2);
    t.library_top(P0, "Shock");
    let vale = t.library_top(P0, "Lotus Vale");
    t.g.tap(arbiter);
    t.g.untap(arbiter);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.on_battlefield(vale), "{}", t.dump_log());
    let chars = &t.obj_now(vale).chars;
    assert!(chars.is(CardType::Enchantment) && chars.is(CardType::Land));
    assert_eq!(t.counters(vale, "manifestation"), 1);
    assert!(t.in_hand(P0, "Shock"), "{}", t.dump_log());

    // "Return up to one target artifact card, up to one target land card, and up to one target
    // non-Aura enchantment card from your graveyard to the battlefield. They are 5/5 Elemental
    // creatures in addition to their other types."
    let mut t = TestGame::new(2);
    let mox = t.graveyard(P0, "Mox Diamond");
    let vale = t.graveyard(P0, "Lotus Vale");
    let field = t.graveyard(P0, "Field of Dreams");
    t.hand(P0, "Mountain");
    t.answer_yes(P0, true);
    let mana = [
        "Forest", "Plains", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes",
    ];
    cast_with_untapped(
        &mut t,
        "Relive the Past",
        &[mox, vale, field],
        &mana,
        &["Island"; 2],
    );
    for o in [mox, vale, field] {
        assert!(t.on_battlefield(o), "{}", t.dump_log());
        assert_eq!(t.pt(o), (5, 5), "{}", t.dump_log());
        assert!(t.obj_now(o).chars.has_subtype("Elemental"));
    }
}

#[test]
fn a_replaced_entry_has_what_the_instruction_and_the_effect_say_of_it() {
    cr!("614.6");
    interp!("replaced-entry-is-the-entry-as-modified");
    // "If this artifact would enter, instead put it onto the battlefield tapped with a charge
    // counter on it." (custom: no printed effect of this kind says how the permanent enters),
    // returned by Perennation "with a hexproof counter and an indestructible counter on it",
    // from another player's graveyard with Beacon of Unrest "under your control".
    let effect = Effect::Move {
        what: Sel::This,
        to: Destination {
            tapped: true,
            with_counters: vec![("charge".into(), Value::c(1))],
            ..Destination::battlefield()
        },
    };
    let def = ReplacementDef {
        event: ReplacementEvent::EntersBattlefield(Filter::Source),
        action: ReplacementAction::Instead(Box::new(effect)),
        self_replacement: false,
        optional: false,
    };
    let ability = AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(def))),
        "",
    );
    let relic = || card_with("Slow Relic", "", "Artifact", None, vec![ability.clone()]);
    let perennation = ["Plains", "Swamp", "Forest", "Wastes", "Wastes", "Wastes"];
    let beacon = ["Swamp"; 5];
    for (spell, owner, mana, counters) in [
        ("Perennation", P0, &perennation[..], 1),
        ("Beacon of Unrest", P1, &beacon[..], 0),
    ] {
        let mut t = TestGame::new(2);
        let relic = t.custom(owner, relic(), Zone::Graveyard(owner));
        cast_with_untapped(&mut t, spell, &[relic], mana, &[]);
        assert!(t.on_battlefield(relic), "{spell}: {}", t.dump_log());
        assert_eq!(t.obj_now(relic).controller, P0, "{spell}");
        assert!(t.obj_now(relic).tapped, "{spell}: {}", t.dump_log());
        assert_eq!(t.counters(relic, "charge"), 1, "{spell}");
        for kind in ["hexproof", "indestructible"] {
            assert_eq!(t.counters(relic, kind), counters, "{spell}: {kind}");
        }
    }
}
