//! CR 614.6, 614.13a, 707.5: permanents whose own ability replaces their entering with
//! instructions that put them onto the battlefield ("If this land would enter, sacrifice two
//! untapped lands instead. If you do, put this land onto the battlefield. If you don't, put
//! it into its owner's graveyard.": Lotus Vale, Mox Diamond and six more). That's what their
//! event becomes: they enter with the other objects of the event, as the copy they were
//! entering as and the way what had them enter says ("tapped"), and that finds them. Found by
//! the review of engine-fixes-dec23 (the comparison with the clean-room replacement
//! reference): the instructions put them onto the battlefield before the others, which saw
//! them there, as themselves, and lost to the spell or ability that had them enter; a token
//! never entered at all.

use crate::r105_util::card_from_text;
use crate::r506_common::{attack_target, block, declare, go_to, to_combat};
use crate::r601_audit_common::add_mana;
use crate::r614_audit_common::replacement_choices;
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        assert!(
            c.is_fully_supported(),
            "{name}: unsupported {:?}",
            c.unsupported_text()
        );
    }
}

/// P0 casts Genesis Wave ("Reveal the top X cards of your library. You may put any number of
/// permanent cards with mana value X or less from among them onto the battlefield. ...") for 8
/// with mana from their pool, putting the cards `names` onto the battlefield and applying the
/// first one's effect first. `then` are P0's choices as they enter. Returns the cards.
fn wave(t: &mut TestGame, names: &[&str], then: &[&[ObjectId]]) -> Vec<ObjectId> {
    supported(names);
    let mut cards: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(P0, n)).collect();
    cards.reverse();
    let spell = t.hand(P0, "Genesis Wave");
    add_mana(t, P0, ManaType::G, 11);
    let chosen: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
    t.answer_choose(P0, &chosen);
    for objs in then {
        let objs: Vec<Entity> = objs.iter().map(|o| Entity::Object(*o)).collect();
        t.answer_choose(P0, &objs);
    }
    t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
    t.cast(P0, spell).x(8).go();
    t.resolve();
    let (who, options) = replacement_choices(t)[0].clone();
    assert_eq!(who, P0);
    assert!(options[0].starts_with(names[0]), "{options:?}");
    cards
}

/// The objects P0 was offered in each choice whose prompt has one of these words.
fn offered(t: &TestGame, words: &[&str]) -> Vec<Vec<Entity>> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates, prompt, ..
            } if p == P0 && words.iter().any(|w| prompt.contains(w)) => Some(candidates),
            _ => None,
        })
        .collect()
}

fn entered(t: &TestGame, card: ObjectId) -> bool {
    t.on_battlefield(t.g.current(card))
}

fn in_p0s_graveyard(t: &TestGame, card: ObjectId) -> bool {
    t.zone(t.g.current(card)) == Zone::Graveyard(P0)
}

#[test]
fn lands_returned_together_arent_sacrificed_for_each_other() {
    cr!("614.6", "614.13a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Lotus Vale",
        "If you don't sacrifice the lands, Lotus Vale never enters — it goes directly to your graveyard."
    );
    ruling!(
        "Lake of the Dead",
        "You have to sacrifice a swamp before this card is put onto the battlefield. And you have to do this no matter how it is put onto the battlefield."
    );
    // Splendid Reclamation: "Return all land cards from your graveyard to the battlefield
    // tapped." The first Lotus Vale enters for the two Forests; the second can't have it
    // sacrificed. Nor can one entering with Lake of the Dead ("sacrifice a Swamp instead").
    for (first, lands) in [
        ("Lotus Vale", &["Forest", "Forest"] as &[&str]),
        ("Lake of the Dead", &["Swamp"]),
    ] {
        supported(&[first, "Lotus Vale", "Splendid Reclamation"]);
        let mut t = TestGame::new(2);
        let lands: Vec<ObjectId> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
        let enters = t.graveyard(P0, first);
        let other = t.graveyard(P0, "Lotus Vale");
        let spell = t.hand(P0, "Splendid Reclamation");
        add_mana(&mut t, P0, ManaType::G, 4);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
        t.cast(P0, spell).go();
        t.resolve();
        let options = replacement_choices(&t)[0].1.clone();
        assert!(options[0].starts_with(first), "{options:?}");
        assert!(entered(&t, enters), "{first}: {}", t.dump_log());
        assert!(in_p0s_graveyard(&t, other), "{first}: {}", t.dump_log());
        for l in lands {
            assert!(in_p0s_graveyard(&t, l), "{first}");
        }
        assert_eq!(t.g.battlefield.len(), 1, "{first}");
    }
}

#[test]
fn a_lotus_vale_isnt_devoured_by_a_creature_entering_with_it() {
    cr!("614.6", "614.13a", "702.82c");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Famished Worldsire",
        "Devour land is a variant of the devour ability. It allows you to sacrifice lands rather than creatures, but otherwise functions identically to devour."
    );
    // Famished Worldsire: "Devour land 3 (As this creature enters, you may sacrifice any
    // number of lands. It enters with three times that many +1/+1 counters on it.)", applied
    // after Lotus Vale's effect: only the Forest that's left is offered.
    let mut t = TestGame::new(2);
    let forests = t.lands(P0, "Forest", 3);
    let cards = wave(
        &mut t,
        &["Lotus Vale", "Famished Worldsire"],
        &[&forests[..2], &forests[2..]],
    );
    assert!(entered(&t, cards[0]) && entered(&t, cards[1]));
    assert_eq!(t.pt(t.g.current(cards[1])), (3, 3));
    let lands: Vec<Entity> = forests.iter().map(|f| Entity::Object(*f)).collect();
    assert_eq!(
        offered(&t, &["sacrifice", "devour"]),
        [lands.clone(), lands[2..].to_vec()]
    );
}

#[test]
fn lands_entering_with_a_lotus_vale_dont_count_it() {
    cr!("614.6", "614.12");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Rockfall Vale",
        "If this land enters the battlefield at the same time as any number of other lands, those other lands are not counted when determining if this land enters the battlefield tapped or untapped."
    );
    ruling!(
        "Copperline Gorge",
        "it doesn't take those lands into consideration when determining how many other lands you control."
    );
    // "This land enters tapped unless you control two or more other lands": one Forest is left
    // of three once two were sacrificed for Lotus Vale.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    let cards = wave(&mut t, &["Lotus Vale", "Rockfall Vale"], &[]);
    assert!(entered(&t, cards[0]));
    assert!(t.obj_now(cards[1]).tapped);
    // "This land enters tapped unless you control two or fewer other lands": two are left of
    // four.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 4);
    let cards = wave(&mut t, &["Lotus Vale", "Copperline Gorge"], &[]);
    assert!(entered(&t, cards[0]) && entered(&t, cards[1]));
    assert!(!t.obj_now(cards[1]).tapped);
}

#[test]
fn artifacts_entering_with_a_mox_diamond_cant_copy_it() {
    cr!("614.6", "614.12a", "707.5");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Saheeli Rai",
        "Replacement effects, such as that of Sculpting Steel, won't see the others on the battlefield as they are being applied."
    );
    ruling!(
        "Phyrexian Metamorph",
        "Phyrexian Metamorph can't become a copy of that permanent. You may choose only a permanent that's already on the battlefield."
    );
    // Saheeli Rai: "−7: Search your library for up to three artifact cards with different
    // names, put them onto the battlefield, then shuffle." Mox Diamond's effect is applied
    // first; Sculpting Steel and Phyrexian Metamorph can then copy only the Memnite.
    let names = ["Mox Diamond", "Sculpting Steel", "Phyrexian Metamorph"];
    supported(&names);
    supported(&["Saheeli Rai"]);
    let mut t = TestGame::new(2);
    let saheeli = t.battlefield(P0, "Saheeli Rai");
    t.g.add_counters(Entity::Object(saheeli), "loyalty", 7, None);
    let memnite = t.battlefield(P0, "Memnite");
    t.hand(P0, "Forest");
    let cards = names.map(|n| t.library_top(P0, n));
    t.answer_choose(P0, &cards.map(Entity::Object));
    t.answer_yes(P0, true);
    t.activate(P0, saheeli, 2, &[]).unwrap();
    t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
    t.resolve();
    let options = replacement_choices(&t)[0].1.clone();
    assert!(options[0].starts_with("Mox Diamond"), "{options:?}");
    assert!(entered(&t, cards[0]) && entered(&t, cards[1]));
    assert_eq!(
        offered(&t, &["copy"]),
        vec![vec![Entity::Object(memnite)]; 2],
        "{}",
        t.dump_log()
    );
}

#[test]
fn a_lotus_vale_put_into_the_graveyard_instead_isnt_there_for_a_land_entering_with_it() {
    cr!("614.6", "614.12a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Genesis Wave",
        "All of the permanents put onto the battlefield this way enter at the same time."
    );
    // Echoing Deeps: "You may have this land enter tapped as a copy of any land card in a
    // graveyard, except it's a Cave in addition to its other types." A Lotus Vale that isn't
    // paid for goes to the graveyard as Echoing Deeps enters: it can't be the one copied.
    let mut t = TestGame::new(2);
    let wilds = t.graveyard(P0, "Evolving Wilds");
    let cards = wave(&mut t, &["Lotus Vale", "Echoing Deeps"], &[&[wilds]]);
    assert!(in_p0s_graveyard(&t, cards[0]));
    assert!(entered(&t, cards[1]));
    assert_eq!(
        t.obj_now(cards[1]).chars.name.as_str(),
        "Evolving Wilds",
        "{}",
        t.dump_log()
    );
    assert_eq!(offered(&t, &["copy"]), [[Entity::Object(wilds)]]);
}

#[test]
fn a_permanent_entering_as_a_copy_stays_one_when_the_copied_instead_puts_it_there() {
    cr!("707.5", "614.6");
    interp!("copy-put-onto-the-battlefield-by-the-instead-it-copied");
    ruling!(
        "Sculpting Steel",
        "Any \"as enters\" or \"enters with\" abilities of the chosen artifact will also work."
    );
    supported(&[
        "Vesuva",
        "Echoing Deeps",
        "Sculpting Steel",
        "Copy Artifact",
    ]);
    // Vesuva, played: "You may have this land enter tapped as a copy of any land on the
    // battlefield." Copying Lotus Vale, for two lands.
    let mut t = TestGame::new(2);
    let vale = t.battlefield(P0, "Lotus Vale");
    let forests = t.lands(P0, "Forest", 2);
    let vesuva = t.hand(P0, "Vesuva");
    t.answer_choose(P0, &[Entity::Object(vale)]);
    t.answer_choose(
        P0,
        &[Entity::Object(forests[0]), Entity::Object(forests[1])],
    );
    t.play_land(P0, vesuva).unwrap();
    assert!(entered(&t, vesuva), "{}", t.dump_log());
    assert_eq!(t.obj_now(vesuva).chars.name.as_str(), "Lotus Vale");
    assert!(t.obj_now(vesuva).tapped);
    assert_eq!(t.named_on_battlefield("Lotus Vale").len(), 2);
    // Without two untapped lands it goes to the graveyard.
    let mut t = TestGame::new(2);
    let vale = t.battlefield(P1, "Lotus Vale");
    let vesuva = t.hand(P0, "Vesuva");
    t.answer_choose(P0, &[Entity::Object(vale)]);
    t.play_land(P0, vesuva).unwrap();
    assert!(in_p0s_graveyard(&t, vesuva));
    // Echoing Deeps, returned from the graveyard with the Lotus Vale card it copies there:
    // "enter tapped as a copy of any land card in a graveyard, except it's a Cave in addition
    // to its other types".
    let mut t = TestGame::new(2);
    let forests = t.lands(P0, "Forest", 2);
    let vale = t.graveyard(P0, "Lotus Vale");
    let deeps = t.hand(P0, "Echoing Deeps");
    t.answer_choose(P0, &[Entity::Object(vale)]);
    t.answer_choose(
        P0,
        &[Entity::Object(forests[0]), Entity::Object(forests[1])],
    );
    t.play_land(P0, deeps).unwrap();
    let copy = t.obj_now(deeps);
    assert!(entered(&t, deeps) && copy.tapped);
    assert_eq!(copy.chars.name.as_str(), "Lotus Vale");
    assert!(copy.chars.has_subtype("Cave"));
    // Artifacts copying Mox Diamond ("you may discard a land card instead"): Sculpting Steel,
    // and Copy Artifact, "except it's an enchantment in addition to its other types".
    for (name, enchantment) in [("Sculpting Steel", false), ("Copy Artifact", true)] {
        let mut t = TestGame::new(2);
        let mox = t.battlefield(P0, "Mox Diamond");
        t.lands(P0, "Island", 3);
        let forest = t.hand(P0, "Forest");
        let spell = t.hand(P0, name);
        t.cast(P0, spell).go();
        t.answer_choose(P0, &[Entity::Object(mox)]);
        t.answer_yes(P0, true);
        t.resolve();
        assert!(entered(&t, spell), "{name}: {}", t.dump_log());
        assert!(in_p0s_graveyard(&t, forest), "{name}");
        let copy = t.obj_now(spell);
        assert_eq!(copy.chars.name.as_str(), "Mox Diamond", "{name}");
        assert!(copy.is(CardType::Artifact), "{name}");
        assert_eq!(copy.is(CardType::Enchantment), enchantment, "{name}");
        assert!(!copy.tapped, "{name}");
    }
}

#[test]
fn a_copy_keeps_what_its_copy_effect_says_when_the_copied_instead_puts_it_there() {
    cr!("707.5", "707.9b", "614.6");
    interp!("copy-put-onto-the-battlefield-by-the-instead-it-copied");
    ruling!(
        "Cursed Mirror",
        "Any \"As [this creature] enters the battlefield\" or \"[This creature] enters the battlefield with\" abilities of the copied creature will also work."
    );
    supported(&["Cursed Mirror", "Wall of Stolen Identity"]);
    // March of the Machines: "Each noncreature artifact is an artifact creature with power and
    // toughness each equal to its mana value." Cursed Mirror: "As this artifact enters, you
    // may have it become a copy of any creature on the battlefield until end of turn, except
    // it has haste." Wall of Stolen Identity: "... except it's a Wall in addition to its other
    // types and has defender. When you do, tap the copied creature ..."
    for (name, mana, keyword) in [
        ("Cursed Mirror", ManaType::R, KeywordKind::Haste),
        (
            "Wall of Stolen Identity",
            ManaType::U,
            KeywordKind::Defender,
        ),
    ] {
        let mirror = name == "Cursed Mirror";
        let mut t = TestGame::new(2);
        t.battlefield(P1, "March of the Machines");
        t.battlefield(P0, "Glorious Anthem");
        let mox = t.battlefield(P0, "Mox Diamond");
        let forest = t.hand(P0, "Forest");
        let spell = t.hand(P0, name);
        add_mana(&mut t, P0, mana, 4);
        t.cast(P0, spell).go();
        if mirror {
            t.answer_yes(P0, true);
        }
        t.answer_choose(P0, &[Entity::Object(mox)]);
        t.answer_yes(P0, true);
        t.resolve();
        assert!(entered(&t, spell), "{name}: {}", t.dump_log());
        assert!(in_p0s_graveyard(&t, forest), "{name}");
        let copy = t.obj_now(spell);
        assert_eq!(copy.chars.name.as_str(), "Mox Diamond", "{name}");
        assert!(copy.has_keyword(keyword), "{name}");
        t.resolve_all();
        assert_eq!(t.obj(mox).tapped, !mirror, "{name}");
        t.advance_to(P1, Step::Upkeep);
        let name_now = if mirror { name } else { "Mox Diamond" };
        assert_eq!(t.obj_now(spell).chars.name.as_str(), name_now);
    }
}

#[test]
fn a_creature_discarded_onto_the_battlefield_as_a_mox_diamond_needs_another_land_card() {
    cr!("614.13a", "707.5", "614.6");
    interp!(
        "copy-put-onto-the-battlefield-by-the-instead-it-copied",
        "as-enters-choices-that-move-nothing-may-take-leaving-objects"
    );
    ruling!(
        "Loxodon Smiter",
        "If you discard Loxodon Smiter and put it onto the battlefield, you've still discarded a card. Abilities that trigger when you discard a card (such as the one from Liliana's Caress) will still trigger."
    );
    supported(&["Infinite Reflection", "Ensoul Artifact", "Loxodon Smiter"]);
    // P0's animated Mox Diamond is enchanted with Infinite Reflection ("Nontoken creatures you
    // control enter as a copy of enchanted creature."); P1's Mind Rot has P0 discard Loxodon
    // Smiter ("... put it onto the battlefield instead of putting it into your graveyard")
    // and a land card. That land card can't be discarded for Mox Diamond's ability too;
    // another can. Each card discarded costs P0 2 life (Liliana's Caress).
    for others in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Liliana's Caress");
        let mox = t.battlefield(P0, "Mox Diamond");
        for aura in ["Ensoul Artifact", "Infinite Reflection"] {
            let aura = t.battlefield(P0, aura);
            assert!(t.g.attach(aura, Entity::Object(mox)));
            t.g.recompute();
        }
        let smiter = t.hand(P0, "Loxodon Smiter");
        let forest = t.hand(P0, "Forest");
        for _ in 0..others {
            t.hand(P0, "Plains");
        }
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Swamp", 3);
        let rot = t.hand(P1, "Mind Rot");
        t.cast(P1, rot).target(P0).go();
        t.answer_choose(P0, &[Entity::Object(smiter), Entity::Object(forest)]);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(in_p0s_graveyard(&t, forest));
        assert_eq!(t.hand_size(P0), 0);
        if others == 1 {
            assert!(entered(&t, smiter), "{}", t.dump_log());
            assert_eq!(t.obj_now(smiter).chars.name.as_str(), "Mox Diamond");
            assert!(t.in_graveyard(P0, "Plains"));
        } else {
            assert!(in_p0s_graveyard(&t, smiter), "{}", t.dump_log());
        }
        assert_eq!(t.life(P0), 20 - 2 * (2 + others));
    }
}

#[test]
fn a_token_copy_of_a_mox_diamond_enters_if_a_land_card_is_discarded() {
    cr!("614.6", "707.5");
    interp!("copy-put-onto-the-battlefield-by-the-instead-it-copied");
    ruling!(
        "Saheeli Rai",
        "Any “as [this permanent] enters the battlefield” or “[this permanent] enters the battlefield with” abilities of the chosen permanent will also work."
    );
    // Saheeli Rai: "−2: Create a token that's a copy of target artifact or creature you
    // control, except it's an artifact in addition to its other types. That token gains
    // haste. Exile it at the beginning of the next end step."
    for land in [true, false] {
        let mut t = TestGame::new(2);
        let saheeli = t.battlefield(P0, "Saheeli Rai");
        let mox = t.battlefield(P0, "Mox Diamond");
        if land {
            t.hand(P0, "Forest");
        }
        t.activate(P0, saheeli, 1, &[Entity::Object(mox)]).unwrap();
        t.answer_yes(P0, true);
        t.resolve();
        let tokens = |t: &TestGame| -> Vec<ObjectId> {
            t.named_on_battlefield("Mox Diamond")
                .into_iter()
                .filter(|o| t.g.obj(*o).is_token())
                .collect()
        };
        assert_eq!(tokens(&t).len(), usize::from(land), "{}", t.dump_log());
        assert_eq!(t.in_graveyard(P0, "Forest"), land);
        let created = t.g.history.tokens_created.get(&P0).copied().unwrap_or(0);
        assert_eq!(created, u32::from(land));
        if land {
            let token = tokens(&t)[0];
            assert!(t.g.obj(token).has_keyword(KeywordKind::Haste));
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(tokens(&t).is_empty(), "exiled at the end step");
            assert!(t.on_battlefield(mox));
        }
    }
}

#[test]
fn what_had_a_mox_diamond_or_lotus_vale_enter_finds_it() {
    cr!("614.6", "609.3");
    ruling!(
        "Nahiri, the Harbinger",
        "If you find a noncreature artifact with Nahiri’s third ability, it will still gain haste, even though it won’t be meaningful unless that artifact becomes a creature."
    );
    ruling!(
        "Mox Diamond",
        "If you don't discard a land card, Mox Diamond never enters."
    );
    supported(&["Nahiri, the Harbinger", "Cultivator Colossus"]);
    // Nahiri: "−8: Search your library for an artifact or creature card, put it onto the
    // battlefield, then shuffle. It gains haste. Return it to your hand at the beginning of
    // the next end step."
    let mut t = TestGame::new(2);
    let nahiri = t.battlefield(P0, "Nahiri, the Harbinger");
    t.g.add_counters(Entity::Object(nahiri), "loyalty", 8, None);
    t.hand(P0, "Forest");
    let mox = t.library_top(P0, "Mox Diamond");
    t.activate(P0, nahiri, 2, &[]).unwrap();
    t.answer_choose(P0, &[Entity::Object(mox)]);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(entered(&t, mox), "{}", t.dump_log());
    assert!(t.obj_now(mox).has_keyword(KeywordKind::Haste));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(mox)), Zone::Hand(P0));

    // Cultivator Colossus: "When this creature enters, you may put a land card from your hand
    // onto the battlefield tapped. If you do, draw a card and repeat this process." With two
    // untapped lands for Lotus Vale, a card is drawn; without them it wasn't put there.
    for lands in [2, 0] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", lands);
        t.library_top(P0, "Shock");
        let vale = t.hand(P0, "Lotus Vale");
        let colossus = t.enter(P0, "Cultivator Colossus");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(vale)]);
        t.resolve_all();
        assert_eq!(entered(&t, vale), lands == 2, "{}", t.dump_log());
        assert_eq!(t.in_hand(P0, "Shock"), lands == 2, "{}", t.dump_log());
        assert!(t.on_battlefield(colossus) == (lands == 2));
    }
}

#[test]
fn a_mox_diamond_spell_becomes_the_permanent_its_ability_puts_onto_the_battlefield() {
    cr!("608.3g", "702.185a", "614.6");
    supported(&[
        "Tannuk, Steadfast Second",
        "Satoru, the Infiltrator",
        "March of the Machines",
        "Phyrexian Metamorph",
        "Containment Priest",
    ]);
    // Tannuk: "Artifact cards and red creature cards in your hand have warp {2}{R}." The
    // permanent a Mox Diamond cast for its warp cost becomes is exiled at the beginning of the
    // next end step.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tannuk, Steadfast Second");
    t.lands(P0, "Mountain", 3);
    t.hand(P0, "Forest");
    let mox = t.hand(P0, "Mox Diamond");
    t.cast(P0, mox)
        .method(CastMethod::Keyword(KeywordKind::Warp))
        .go();
    t.answer_yes(P0, true);
    t.resolve();
    assert!(entered(&t, mox), "{}", t.dump_log());
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(mox)), Zone::Exile);

    // It was cast. Satoru: "Whenever Satoru and/or one or more other nontoken creatures you
    // control enter, if none of them were cast or no mana was spent to cast them, draw a
    // card." With March of the Machines ("Each noncreature artifact is an artifact creature
    // ..."), {3}{U} was spent on the Phyrexian Metamorph that copied Mox Diamond, and P1's
    // Containment Priest ("If a nontoken creature would enter and it wasn't cast, exile it
    // instead.") doesn't exile it.
    for cast in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Satoru, the Infiltrator");
        t.battlefield(P0, "Glorious Anthem");
        t.battlefield(P0, "March of the Machines");
        if cast {
            t.battlefield(P1, "Containment Priest");
        }
        let mox = t.battlefield(P0, "Mox Diamond");
        t.library_top(P0, "Shock");
        t.hand(P0, "Forest");
        let metamorph = t.hand(P0, "Phyrexian Metamorph");
        if cast {
            t.lands(P0, "Island", 4);
            t.cast(P0, metamorph).go();
        }
        t.answer_choose(P0, &[Entity::Object(mox)]);
        t.answer_yes(P0, true);
        if cast {
            t.resolve();
        } else {
            t.g.move_object(
                metamorph,
                Zone::Battlefield,
                mtg_engine::events::MoveCause::Effect,
                Some(P0),
            );
            t.g.flush_events();
        }
        t.resolve_all();
        assert!(entered(&t, metamorph), "cast {cast}: {}", t.dump_log());
        assert_eq!(t.obj_now(metamorph).chars.name.as_str(), "Mox Diamond");
        assert_eq!(
            t.in_hand(P0, "Shock"),
            !cast,
            "cast {cast}: {}",
            t.dump_log()
        );
    }
}

#[test]
fn what_the_returning_spell_says_a_mox_diamond_is_applies_to_it() {
    cr!("611.2e", "614.6");
    supported(&["Abuelo's Awakening", "Mox Diamond"]);
    // "Return target artifact or non-Aura enchantment card from your graveyard to the
    // battlefield with X additional +1/+1 counters on it. It's a 1/1 Spirit creature with
    // flying in addition to its other types."
    let mut t = TestGame::new(2);
    let mox = t.graveyard(P0, "Mox Diamond");
    let forest = t.hand(P0, "Forest");
    let spell = t.hand(P0, "Abuelo's Awakening");
    add_mana(&mut t, P0, ManaType::W, 4);
    t.cast(P0, spell).x(0).target(mox).go();
    t.answer_yes(P0, true);
    t.resolve();
    assert!(entered(&t, mox), "{}", t.dump_log());
    assert!(in_p0s_graveyard(&t, forest));
    let now = t.obj_now(mox);
    assert!(now.is(CardType::Artifact) && now.is(CardType::Creature));
    assert!(now.chars.has_subtype("Spirit") && now.has_keyword(KeywordKind::Flying));
    assert_eq!(t.pt(t.g.current(mox)), (1, 1));
}

#[test]
fn a_permanent_put_onto_the_battlefield_tapped_or_with_counters_enters_that_way() {
    cr!("110.5b", "122.6", "614.6");
    interp!("own-instead-keeps-how-the-instruction-has-it-enter");
    ruling!(
        "Breeding Pool",
        "If an effect puts this land onto the battlefield tapped, you may pay 2 life, but it still enters tapped."
    );
    ruling!(
        "Sin, Spira's Punishment",
        "Similarly, any \"as [this permanent] enters\" or \"[this permanent] enters with\" abilities that the token has copied will also work."
    );
    // Splendid Reclamation: "Return all land cards from your graveyard to the battlefield
    // tapped." Neither Lotus Vale's sacrifice nor Breeding Pool's 2 life has it enter untapped.
    supported(&["Splendid Reclamation", "Lotus Vale", "Breeding Pool"]);
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 2);
    let vale = t.graveyard(P0, "Lotus Vale");
    let pool = t.graveyard(P0, "Breeding Pool");
    let spell = t.hand(P0, "Splendid Reclamation");
    add_mana(&mut t, P0, ManaType::G, 4);
    t.answer_yes(P0, true);
    t.cast(P0, spell).go();
    t.resolve();
    assert_eq!(t.life(P0), 18);
    for land in [vale, pool] {
        assert!(entered(&t, land), "{}", t.dump_log());
        assert!(t.obj_now(land).tapped);
    }
    // Sin: "exile a permanent card from your graveyard at random, then create a tapped token
    // that's a copy of that card."
    supported(&["Sin, Spira's Punishment"]);
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 2);
    t.graveyard(P0, "Lotus Vale");
    t.enter(P0, "Sin, Spira's Punishment");
    t.resolve_all();
    let vales = t.named_on_battlefield("Lotus Vale");
    assert_eq!(vales.len(), 1, "{}", t.dump_log());
    assert!(t.g.obj(vales[0]).is_token() && t.obj(vales[0]).tapped);
    // Perennation: "Return target permanent card from your graveyard to the battlefield with a
    // hexproof counter and an indestructible counter on it."
    supported(&["Perennation"]);
    for (name, land) in [("Lotus Vale", false), ("Mox Diamond", true)] {
        let mut t = TestGame::new(2);
        if land {
            t.hand(P0, "Forest");
        } else {
            t.lands(P0, "Forest", 2);
        }
        let card = t.graveyard(P0, name);
        let spell = t.hand(P0, "Perennation");
        for (mana, n) in [(ManaType::W, 4), (ManaType::B, 1), (ManaType::G, 1)] {
            add_mana(&mut t, P0, mana, n);
        }
        t.cast(P0, spell).target(card).go();
        t.answer_yes(P0, true);
        t.resolve();
        assert!(entered(&t, card), "{name}: {}", t.dump_log());
        let now = t.g.current(card);
        for kind in ["hexproof", "indestructible"] {
            assert_eq!(t.counters(now, kind), 1, "{name}");
        }
        assert!(!t.obj(now).tapped, "{name}");
    }
}

#[test]
fn spelunking_untaps_a_lotus_vale_put_there_tapped_if_applied_after_its_own_effect() {
    cr!("614.5", "614.6", "616.1", "616.1f");
    interp!("own-instead-keeps-how-the-instruction-has-it-enter");
    // Spelunking: "Lands you control enter untapped." Applied before Lotus Vale's own effect,
    // it modifies an entering that then doesn't happen, and it doesn't apply again.
    supported(&["Spelunking", "Splendid Reclamation"]);
    for (index, first, tapped) in [(1, "Lotus Vale", false), (0, "Spelunking", true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Spelunking");
        t.lands(P0, "Forest", 2);
        let vale = t.graveyard(P0, "Lotus Vale");
        let spell = t.hand(P0, "Splendid Reclamation");
        add_mana(&mut t, P0, ManaType::G, 4);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(index));
        t.cast(P0, spell).go();
        t.resolve();
        let orders = replacement_choices(&t);
        assert_eq!(orders.len(), 1, "{orders:?}");
        assert!(orders[0].1[index].starts_with(first), "{orders:?}");
        assert!(entered(&t, vale), "{}", t.dump_log());
        assert_eq!(t.obj_now(vale).tapped, tapped, "{first} first");
    }
}

/// P0's Mox Diamond, a creature by March of the Machines ("Each noncreature artifact is an
/// artifact creature with power and toughness each equal to its mana value.") and 1/1 by
/// Glorious Anthem, is enchanted by Infinite Reflection: "Nontoken creatures you control enter
/// as a copy of enchanted creature." P0 has a land card to discard for one.
fn creatures_enter_as_mox_diamonds(t: &mut TestGame) {
    supported(&[
        "Infinite Reflection",
        "March of the Machines",
        "Mox Diamond",
    ]);
    t.battlefield(P1, "March of the Machines");
    t.battlefield(P0, "Glorious Anthem");
    let mox = t.battlefield(P0, "Mox Diamond");
    let aura = t.battlefield(P0, "Infinite Reflection");
    assert!(t.g.attach(aura, Entity::Object(mox)));
    t.g.recompute();
    t.hand(P0, "Forest");
}

#[test]
fn a_creature_put_onto_the_battlefield_attacking_or_blocking_does_as_a_mox_diamond() {
    cr!("508.4", "509.4", "614.6");
    interp!(
        "own-instead-keeps-how-the-instruction-has-it-enter",
        "copy-put-onto-the-battlefield-by-the-instead-it-copied"
    );
    ruling!(
        "Ilharg, the Raze-Boar",
        "You choose which player, planeswalker, or battle the new creature is attacking."
    );
    ruling!(
        "Aetherplasm",
        "The creature you put onto the battlefield from your hand is blocking the attacking creature"
    );
    // Ilharg: "Whenever Ilharg attacks, you may put a creature card from your hand onto the
    // battlefield tapped and attacking."
    supported(&["Ilharg, the Raze-Boar", "Aetherplasm"]);
    let mut t = TestGame::new(2);
    let ilharg = t.battlefield(P0, "Ilharg, the Raze-Boar");
    creatures_enter_as_mox_diamonds(&mut t);
    let bears = t.hand(P0, "Grizzly Bears");
    to_combat(&mut t, P0);
    declare(&mut t, &[(ilharg, Entity::Player(P1))]);
    go_to(&mut t, Step::DeclareAttackers);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    let now = t.g.current(bears);
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    assert_eq!(t.obj(now).chars.name.as_str(), "Mox Diamond");
    assert!(t.obj(now).tapped);
    assert_eq!(attack_target(&t, now), Some(Entity::Player(P1)));
    // Aetherplasm: "Whenever this creature blocks a creature, you may return this creature to
    // its owner's hand. If you do, you may put a creature card from your hand onto the
    // battlefield blocking that creature."
    let mut t = TestGame::new(2);
    let plasm = t.battlefield(P0, "Aetherplasm");
    creatures_enter_as_mox_diamonds(&mut t);
    let bears = t.hand(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    to_combat(&mut t, P1);
    declare(&mut t, &[(giant, Entity::Player(P0))]);
    block(&mut t, P0, &[(plasm, giant)]);
    go_to(&mut t, Step::DeclareBlockers);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    let now = t.g.current(bears);
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    assert_eq!(t.obj(now).chars.name.as_str(), "Mox Diamond");
    let combat = t.g.combat.as_ref().unwrap();
    assert_eq!(combat.blockers_of(giant), [now]);
}

/// An Aura with Mox Diamond's ability (a custom one: no printed Aura has such an ability).
fn diamond_shackles() -> CardDef {
    card_from_text(
        "Diamond Shackles",
        "{W}",
        "Enchantment — Aura",
        None,
        "Enchant creature\nIf this Aura would enter, you may discard a land card instead. If you do, put this Aura onto the battlefield. If you don't, put it into its owner's graveyard.",
    )
}

#[test]
fn an_aura_put_onto_the_battlefield_attached_to_a_creature_enters_attached_to_it() {
    cr!("303.4f", "614.6");
    interp!("own-instead-keeps-how-the-instruction-has-it-enter");
    // Nomad Mythmaker: "{W}, {T}: Put target Aura card from a graveyard onto the battlefield
    // under your control attached to a creature you control." The Aura enters attached to the
    // creature chosen for it.
    supported(&["Nomad Mythmaker"]);
    let mut t = TestGame::new(2);
    let mythmaker = t.battlefield(P0, "Nomad Mythmaker");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let aura = t.custom(P0, diamond_shackles(), Zone::Graveyard(P0));
    t.hand(P0, "Forest");
    add_mana(&mut t, P0, ManaType::W, 1);
    t.activate(P0, mythmaker, 0, &[Entity::Object(aura)])
        .unwrap();
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(entered(&t, aura), "{}", t.dump_log());
    assert_eq!(t.obj_now(aura).attached_to, Some(Entity::Object(giant)));
    assert!(t.on_battlefield(bears));
}

#[test]
fn an_aura_put_onto_the_battlefield_attached_to_an_undefined_creature_stays_where_it_is() {
    cr!("303.4i", "614.6");
    interp!("own-instead-keeps-how-the-instruction-has-it-enter");
    // Nomad Mythmaker's controller has no creature as its ability resolves: the Aura stays in
    // the graveyard, though it could enchant the opponent's creature.
    let mut t = TestGame::new(2);
    let mythmaker = t.battlefield(P0, "Nomad Mythmaker");
    t.battlefield(P1, "Hill Giant");
    let aura = t.custom(P0, diamond_shackles(), Zone::Graveyard(P0));
    t.hand(P0, "Forest");
    add_mana(&mut t, P0, ManaType::W, 1);
    t.activate(P0, mythmaker, 0, &[Entity::Object(aura)])
        .unwrap();
    t.g.destroy(mythmaker, None);
    t.settle();
    t.answer_yes(P0, true);
    t.resolve();
    assert!(!entered(&t, aura), "{}", t.dump_log());
    assert_eq!(t.obj_now(aura).zone, Zone::Graveyard(P0));
}
