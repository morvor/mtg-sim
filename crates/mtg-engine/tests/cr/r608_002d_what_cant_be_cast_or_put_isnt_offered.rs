//! CR 608.2d: a "you may" isn't asked when none of what it offers can be done now, though the
//! ability resolves as it should: to cast a spell from among cards none of which can be cast, to
//! cast a copy that wasn't made, to copy an exiled card when there's none, to put onto the
//! battlefield what can't enter it (303.4g, 303.4i, 614.17d), or to return a token that has left
//! the battlefield (111.8). "If you don't" is then true. Found by the review of item
//! rulings-notes-3.

use crate::r506_common::custom_card;
use crate::r603_audit_common::supported;
use crate::r608_002d_what_is_gone_isnt_offered::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The sets of objects P0 has been offered to choose from since decision `from`.
fn choices(t: &TestGame, from: usize) -> Vec<Vec<Entity>> {
    (t.asked()[from..].iter())
        .filter(|(p, _)| *p == P0)
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn casting_isnt_offered_from_among_cards_none_of_which_can_be_cast() {
    cr!("608.2d", "608.2g", "601.3", "118.12");
    interp!("impossible-choice-options-not-offered");
    // In Search of Greatness: "At the beginning of your upkeep, you may cast a permanent spell from
    // your hand with mana value equal to 1 plus the greatest mana value among other permanents you
    // control without paying its mana cost. If you don't, scry 1." Steel Golem (mana value 3):
    // "You can't cast creature spells."
    const GREATNESS: &str = "In Search of Greatness";
    supported(GREATNESS);
    supported("Steel Golem");
    for (others, hand, castable) in [
        ("Grizzly Bears", "Centaur Courser", true),
        ("Grizzly Bears", "Hill Giant", false),
        ("Grizzly Bears", "Divination", false),
        ("Steel Golem", "Hill Giant", false),
        ("Steel Golem", "Icy Manipulator", true),
    ] {
        for take in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, GREATNESS);
            t.battlefield(P0, others);
            let card = t.hand(P0, hand);
            to_upkeep(&mut t);
            assert_eq!(t.stack_len(), 1);
            let from = t.asked().len();
            t.answer_yes(P0, take);
            t.answer_choose(P0, &[e(card)]);
            t.resolve();
            let case = format!("{others} {hand}");
            assert_eq!(questions(&t, from), usize::from(castable), "{case}");
            let cast = castable && take;
            assert_eq!(
                t.zone(card),
                if cast { Zone::Stack } else { Zone::Hand(P0) }
            );
            let scries = (t.asked()[from..].iter())
                .filter(|(p, d)| *p == P0 && matches!(d, Decision::Scry { .. }))
                .count();
            assert_eq!(scries, usize::from(!cast), "{case}");
        }
    }
    // Glamdring: "Whenever equipped creature deals combat damage to a player, you may cast an
    // instant or sorcery spell from your hand with mana value less than or equal to that damage
    // without paying its mana cost."
    supported("Glamdring");
    for (hand, castable) in [
        (vec!["Shock", "Divination"], true),
        (vec!["Divination", "Savannah Lions", "Forest"], false),
        // (There's no creature card in P0's graveyard.)
        (vec!["Raise Dead"], false),
        (vec![], false),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let sword = t.battlefield(P0, "Glamdring");
        t.g.attach(sword, e(bears));
        t.settle();
        for c in &hand {
            t.hand(P0, c);
        }
        // (Glamdring gives first strike.)
        attacks(&mut t, bears, &[], Step::FirstStrikeDamage);
        assert_eq!(t.life(P1), 18);
        assert_eq!(resolve_agreeing(&mut t), usize::from(castable), "{hand:?}");
    }
}

#[test]
fn a_spell_for_life_or_within_a_total_isnt_offered_when_none_can_be_cast() {
    cr!("608.2d", "608.2g", "601.3", "118.8", "119.4");
    interp!("impossible-choice-options-not-offered");
    // Bismuth Mindrender: "Whenever this creature deals combat damage to a player, that player
    // exiles cards from the top of their library until they exile a nonland card. You may cast that
    // card by paying life equal to the spell's mana value rather than paying its mana cost." With
    // less life than that it can't be paid, and Naturalize has nothing to target.
    supported("Bismuth Mindrender");
    for (found, life, castable) in [
        ("Hill Giant", 5, true),
        ("Hill Giant", 3, false),
        ("Naturalize", 5, false),
    ] {
        let mut t = TestGame::new(2);
        let mindrender = t.battlefield(P0, "Bismuth Mindrender");
        let card = t.library_top(P1, found);
        t.g.players[P0.idx()].life = life;
        attacks(&mut t, mindrender, &[], Step::CombatDamage);
        let case = format!("{found} {life}");
        assert_eq!(resolve_agreeing(&mut t), usize::from(castable), "{case}");
        let zone = if castable { Zone::Stack } else { Zone::Exile };
        assert_eq!(t.zone(card), zone, "{case}");
        assert_eq!(t.life(P0), if castable { 1 } else { life }, "{case}");
    }
    // Anrakyr the Traveller: "Whenever Anrakyr the Traveller attacks, you may cast an artifact spell
    // from your hand or graveyard by paying life equal to its mana value rather than paying its mana
    // cost." Only what can be cast is there to choose: Mind Stone for 2 life, not Icy Manipulator
    // for 4, nor what isn't an artifact.
    supported("Anrakyr the Traveller");
    for (hand, castable) in [
        (vec!["Mind Stone", "Icy Manipulator", "Savannah Lions"], 1),
        (vec!["Icy Manipulator", "Savannah Lions"], 0),
        (vec![], 0),
    ] {
        let mut t = TestGame::new(2);
        let anrakyr = t.battlefield(P0, "Anrakyr the Traveller");
        let cards: Vec<Entity> = hand.iter().map(|c| e(t.hand(P0, c))).collect();
        t.g.players[P0.idx()].life = 3;
        attacks(&mut t, anrakyr, &[], Step::DeclareAttackers);
        let from = t.asked().len();
        t.answer_choose(P0, &cards[..castable]);
        assert_eq!(resolve_agreeing(&mut t), castable, "{hand:?}");
        let offered: Vec<Vec<Entity>> = cards[..castable].iter().map(|c| vec![*c]).collect();
        assert_eq!(choices(&t, from), offered, "{hand:?}");
        assert_eq!(t.stack_len(), castable, "{hand:?}");
    }
    // Reinterpret: "Counter target spell. You may cast a spell with equal or lesser mana value from
    // your hand without paying its mana cost." Hill Giant's is 4.
    supported("Reinterpret");
    for (hand, castable) in [
        (
            vec!["Centaur Courser", "Shivan Dragon", "Raise Dead", "Forest"],
            1,
        ),
        (vec!["Shivan Dragon", "Raise Dead", "Forest"], 0),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 4);
        let giant = t.hand(P1, "Hill Giant");
        let giant = t.cast_with(P1, giant, &[]).expect("cast");
        let reinterpret = t.hand(P0, "Reinterpret");
        rich(&mut t);
        t.g.turn.priority = Some(P0);
        t.cast_with(P0, reinterpret, &[e(giant)]).expect("cast");
        let cards: Vec<Entity> = hand.iter().map(|c| e(t.hand(P0, c))).collect();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &cards[..castable]);
        t.resolve();
        assert_eq!(questions(&t, from), castable, "{hand:?}");
        let offered: Vec<Vec<Entity>> = cards[..castable].iter().map(|c| vec![*c]).collect();
        assert_eq!(choices(&t, from), offered, "{hand:?}");
        assert!(t.in_graveyard(P1, "Hill Giant"));
        assert_eq!(t.stack_len(), castable, "{hand:?}");
    }
    // Invoke Calamity: "You may cast up to two instant and/or sorcery spells with total mana value 6
    // or less from your graveyard and/or hand without paying their mana costs." Tormenting Voice has
    // an additional cost, to discard a card, that can't be paid without another card.
    supported("Invoke Calamity");
    for (hand, castable) in [
        (vec!["Divination"], true),
        (vec!["Tormenting Voice", "Forest"], true),
        (vec!["Tormenting Voice"], false),
        (vec!["Raise Dead", "Savannah Lions"], false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let calamity = t.hand(P0, "Invoke Calamity");
        rich(&mut t);
        t.cast_with(P0, calamity, &[]).expect("cast");
        let cards: Vec<Entity> = hand.iter().map(|c| e(t.hand(P0, c))).collect();
        t.answer_choose(P0, &cards[..1]);
        assert_eq!(resolve_agreeing(&mut t), usize::from(castable), "{hand:?}");
        assert_eq!(t.stack_len(), usize::from(castable), "{hand:?}");
    }
    // Rod of Absorption: "Whenever a player casts an instant or sorcery spell, exile it instead of
    // putting it into a graveyard as it resolves. {X}, {T}, Sacrifice this artifact: You may cast any
    // number of spells from among cards exiled with this artifact with total mana value X or less
    // without paying their mana costs."
    supported("Rod of Absorption");
    for (exiled, x, castable) in [(true, 3, true), (true, 2, false), (false, 3, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let rod = t.battlefield(P0, "Rod of Absorption");
        rich(&mut t);
        if exiled {
            let divination = t.hand(P0, "Divination");
            t.cast_with(P0, divination, &[]).expect("cast");
            t.resolve_all();
            assert!(t.in_exile("Divination"));
        }
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        t.g.turn.priority = Some(P0);
        t.activate(P0, rod, 0, &[]).expect("activated");
        let card = t.g.exile.first().copied();
        t.answer_choose(P0, &card.map(e).into_iter().collect::<Vec<_>>());
        let case = format!("{exiled} {x}");
        assert_eq!(resolve_agreeing(&mut t), usize::from(castable), "{case}");
        assert_eq!(t.stack_len(), usize::from(castable), "{case}");
    }
}

#[test]
fn a_copy_that_wasnt_made_isnt_offered_to_be_cast() {
    cr!("608.2d", "707.12", "608.2c");
    interp!("impossible-choice-options-not-offered");
    // Jacob Frye: "Whenever one or more Assassins you control deal combat damage to a player, exile
    // up to one target Assassin card or card with freerunning from your graveyard. If you do, copy
    // it. You may cast the copy."
    supported("Jacob Frye");
    for target in [true, false] {
        let mut t = TestGame::new(2);
        let jacob = t.battlefield(P0, "Jacob Frye");
        let assassin = t.graveyard(P0, "Royal Assassin");
        let targets: Vec<Entity> = target.then_some(e(assassin)).into_iter().collect();
        t.answer_targets(P0, &targets);
        attacks(&mut t, jacob, &[], Step::CombatDamage);
        rich(&mut t);
        assert_eq!(resolve_agreeing(&mut t), usize::from(target));
        let want = if target {
            vec![Zone::Exile, Zone::Stack]
        } else {
            vec![Zone::Graveyard(P0)]
        };
        assert_eq!(everywhere(&t, "Royal Assassin"), want);
    }
    // Blue Mage's Cane: "Whenever this creature attacks, exile up to one target instant or sorcery
    // card from defending player's graveyard. If you do, copy it. You may cast the copy by paying
    // {3} rather than paying its mana cost." Whether it can be cast is judged by what it costs so.
    supported("Blue Mage's Cane");
    for (target, mana, offered) in [(true, 3, true), (true, 2, false), (false, 3, false)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let cane = t.battlefield(P0, "Blue Mage's Cane");
        t.g.attach(cane, e(bears));
        t.settle();
        let wind = t.graveyard(P1, "Mind Spring");
        let wind = if target { vec![e(wind)] } else { vec![] };
        t.answer_targets(P0, &wind);
        attacks(&mut t, bears, &[], Step::DeclareAttackers);
        t.lands(P0, "Mountain", mana);
        assert_eq!(
            resolve_agreeing(&mut t),
            usize::from(offered),
            "{target} {mana}"
        );
        assert_eq!(t.stack_len(), usize::from(offered), "{target} {mana}");
    }
}

#[test]
fn an_exiled_card_isnt_offered_to_be_copied_when_there_is_none() {
    cr!("608.2d", "607.2a", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Isochron Scepter: "Imprint — When this artifact enters, you may exile an instant card with mana
    // value 2 or less from your hand. {2}, {T}: You may copy the exiled card. If you do, you may
    // cast the copy without paying its mana cost."
    supported("Isochron Scepter");
    for (imprint, gone) in [(true, false), (true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let shock = t.hand(P0, "Shock");
        let scepter = t.enter(P0, "Isochron Scepter");
        t.settle();
        t.answer_yes(P0, imprint);
        t.answer_choose(P0, &[e(shock)]);
        t.resolve_all();
        let zone = if imprint { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(shock), zone);
        rich(&mut t);
        t.g.turn.priority = Some(P0);
        t.activate(P0, scepter, 0, &[]).expect("activated");
        if gone {
            let id = t.g.current(shock);
            t.g.move_object(id, Zone::Graveyard(P0), events::MoveCause::Effect, None);
            t.settle();
        }
        // Whether to copy it, and whether to cast the copy.
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        let copied = imprint && !gone;
        assert_eq!(
            questions(&t, from),
            if copied { 2 } else { 0 },
            "{imprint} {gone}"
        );
        assert_eq!(t.stack_len(), usize::from(copied), "{imprint} {gone}");
    }
    // Spellweaver Helix: "Imprint — When this artifact enters, you may exile two target sorcery cards
    // from a single graveyard. Whenever a player casts a card, if it has the same name as one of the
    // cards exiled with this artifact, you may copy the other. If you do, you may cast the copy
    // without paying its mana cost."
    supported("Spellweaver Helix");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let divination = t.graveyard(P1, "Divination");
        let spike = t.graveyard(P1, "Lava Spike");
        t.answer_targets(P0, &[e(divination), e(spike)]);
        t.answer_yes(P0, true);
        t.enter(P0, "Spellweaver Helix");
        t.resolve_all();
        assert_eq!(t.zone(spike), Zone::Exile);
        rich(&mut t);
        t.g.turn.priority = Some(P0);
        let mine = t.hand(P0, "Divination");
        t.cast_with(P0, mine, &[]).expect("cast");
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if gone {
            let id = t.g.current(spike);
            t.g.move_object(id, Zone::Graveyard(P1), events::MoveCause::Effect, None);
            t.settle();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        assert_eq!(questions(&t, from), if gone { 0 } else { 2 });
        assert_eq!(t.stack_len(), if gone { 1 } else { 2 });
        t.resolve_all();
        assert_eq!(t.life(P1), if gone { 20 } else { 17 });
    }
}

#[test]
fn a_token_that_has_left_isnt_offered_to_be_returned() {
    cr!("608.2d", "111.8", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Gilraen, Dúnedain Protector: "{2}, {T}: Exile another target creature you control. You may
    // return that card to the battlefield under its owner's control. If you don't, at the beginning
    // of the next end step, return that card to the battlefield under its owner's control with a
    // vigilance counter and a lifelink counter on it."
    const GILRAEN: &str = "Gilraen, Dúnedain Protector";
    supported(GILRAEN);
    for (token, take) in [(false, true), (false, false), (true, true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let gilraen = t.battlefield(P0, GILRAEN);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let exiled = match token {
            true => token_copy(&mut t, bears),
            false => bears,
        };
        rich(&mut t);
        t.g.turn.priority = Some(P0);
        t.activate(P0, gilraen, 0, &[e(exiled)]).expect("activated");
        let from = t.asked().len();
        t.answer_yes(P0, take);
        t.resolve();
        assert_eq!(questions(&t, from), usize::from(!token), "{token} {take}");
        let there = |t: &TestGame| t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(there(&t), usize::from(token || take), "{token} {take}");
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        assert_eq!(there(&t), 1, "{token} {take}");
        let back = t.named_on_battlefield("Grizzly Bears")[0];
        let counters = u32::from(!token && !take);
        assert_eq!(t.counters(back, "vigilance"), counters, "{token} {take}");
    }
}

#[test]
fn a_later_part_about_what_an_earlier_one_will_have_found_is_no_reason_not_to_offer() {
    cr!("608.2d", "118.3", "118.12");
    // The cost of Body Thief ("When you cast this spell, you may exile a creature you control and
    // put a takeover counter on it.", The Master, Formed Anew) before an "if you do", which no
    // card has: it's offered while there's a card to exile, though which one will get the counter
    // isn't known yet.
    let text =
        "At the beginning of your upkeep, you may exile a creature card from your graveyard \
                and put a takeover counter on it. If you do, draw a card.";
    for (card_there, take) in [(true, true), (true, false), (false, true)] {
        let mut t = TestGame::new(2);
        let def = custom_card("Test Thief", "Creature — Rogue", Some((1, 1)), text);
        t.custom(P0, def, Zone::Battlefield);
        let bears = card_there.then(|| t.graveyard(P0, "Grizzly Bears"));
        to_upkeep(&mut t);
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, take);
        t.resolve();
        let case = format!("{card_there} {take}");
        assert_eq!(questions(&t, from), usize::from(card_there), "{case}");
        let done = card_there && take;
        assert_eq!(t.hand_size(P0), usize::from(done), "{case}");
        if let Some(bears) = bears {
            let now = t.g.current(bears);
            assert_eq!(t.zone(now) == Zone::Exile, take, "{case}");
            assert_eq!(t.counters(now, "takeover"), u32::from(take), "{case}");
        }
    }
}

#[test]
fn what_cant_enter_the_battlefield_isnt_offered_to_be_put_there() {
    cr!("608.2d", "303.4g", "614.17d");
    interp!("impossible-choice-options-not-offered");
    interp!("unenterable-aura-not-chosen");
    // Silent Sentinel: "Whenever this creature attacks, you may return target enchantment card from
    // your graveyard to the battlefield." Utopia Sprawl enchants a Forest.
    supported("Silent Sentinel");
    for (forest, offered) in [(Some(P0), true), (Some(P1), true), (None, false)] {
        let mut t = TestGame::new(2);
        let sentinel = t.battlefield(P0, "Silent Sentinel");
        let sprawl = t.graveyard(P0, "Utopia Sprawl");
        if let Some(p) = forest {
            t.battlefield(p, "Forest");
        }
        t.answer_targets(P0, &[e(sprawl)]);
        attacks(&mut t, sentinel, &[], Step::DeclareAttackers);
        assert_eq!(resolve_agreeing(&mut t), usize::from(offered), "{forest:?}");
        assert_eq!(t.on_battlefield(sprawl), offered, "{forest:?}");
    }
    // Yedora, Grave Gardener: "Whenever another nontoken creature you control dies, you may return
    // it to the battlefield face down under its owner's control." Grafdigger's Cage: "Creature
    // cards in graveyards and libraries can't enter the battlefield."
    supported("Yedora, Grave Gardener");
    supported("Grafdigger's Cage");
    for cage in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Yedora, Grave Gardener");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
        if cage {
            t.battlefield(P1, "Grafdigger's Cage");
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!cage));
        assert_eq!(t.on_battlefield(bears), !cage);
    }
    // Yedora's "It's a Forest land", and Worms of the Earth's "Lands can't enter the battlefield".
    supported("Worms of the Earth");
    for worms in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Yedora, Grave Gardener");
        let bears = t.battlefield(P0, "Grizzly Bears");
        if worms {
            t.battlefield(P1, "Worms of the Earth");
        }
        t.settle();
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(!worms));
        assert_eq!(t.on_battlefield(bears), !worms);
    }
    // Bone Dancer: "Whenever this creature attacks and isn't blocked, you may put the top creature
    // card of defending player's graveyard onto the battlefield under your control. If you do, this
    // creature assigns no combat damage this turn."
    supported("Bone Dancer");
    for (card, cage) in [
        (Some("Grizzly Bears"), false),
        (Some("Grizzly Bears"), true),
        (Some("Shock"), false),
        (None, false),
    ] {
        let mut t = TestGame::new(2);
        let dancer = t.battlefield(P0, "Bone Dancer");
        let card = card.map(|name| t.graveyard(P1, name));
        if cage {
            t.battlefield(P1, "Grafdigger's Cage");
        }
        attacks(&mut t, dancer, &[], Step::DeclareBlockers);
        let put = resolve_agreeing(&mut t);
        let bears = card.is_some_and(|c| t.on_battlefield(c));
        assert_eq!(bears, put == 1);
        assert_eq!(
            bears,
            !cage && !t.named_on_battlefield("Grizzly Bears").is_empty()
        );
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), if bears { 20 } else { 18 });
    }
    // From among cards: Burgeoning's "Whenever an opponent plays a land, you may put a land card
    // from your hand onto the battlefield", with Worms of the Earth's "Lands can't enter the
    // battlefield".
    supported("Burgeoning");
    for worms in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P0, "Burgeoning");
        let island = t.hand(P0, "Island");
        let land = t.hand(P1, "Forest");
        t.play_land(P1, land).expect("played");
        t.settle();
        if worms {
            t.battlefield(P1, "Worms of the Earth");
            t.settle();
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!worms));
        assert_eq!(t.on_battlefield(island), !worms);
    }
    // Kaalia of the Vast: "Whenever Kaalia attacks an opponent, you may put an Angel, Demon, or
    // Dragon creature card from your hand onto the battlefield tapped and attacking that opponent."
    supported("Kaalia of the Vast");
    for (hand, offered) in [("Serra Angel", true), ("Hill Giant", false)] {
        let mut t = TestGame::new(2);
        let kaalia = t.battlefield(P0, "Kaalia of the Vast");
        let card = t.hand(P0, hand);
        attacks(&mut t, kaalia, &[], Step::DeclareAttackers);
        assert_eq!(resolve_agreeing(&mut t), usize::from(offered), "{hand}");
        assert_eq!(t.on_battlefield(card), offered, "{hand}");
    }
}

#[test]
fn putting_it_onto_the_battlefield_isnt_an_option_when_it_cant_enter() {
    cr!("608.2d", "303.4g");
    interp!("impossible-choice-options-not-offered");
    interp!("unenterable-aura-not-chosen");
    // Illuna, Apex of Wishes: "Whenever this creature mutates, exile cards from the top of your
    // library until you exile a nonland permanent card. Put that card onto the battlefield or into
    // your hand."
    supported("Illuna, Apex of Wishes");
    for (found, forest, offered) in [
        ("Utopia Sprawl", true, true),
        ("Utopia Sprawl", false, false),
        ("Hill Giant", false, true),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if forest {
            t.battlefield(P1, "Forest");
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        let card = t.library_top(P0, found);
        let illuna = t.hand(P0, "Illuna, Apex of Wishes");
        rich(&mut t);
        t.cast(P0, illuna)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(bears)
            .go();
        t.answer(P0, DecisionKind::Option, Answer::Index(0)); // on top
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.resolve();
        let options = (t.asked()[from..].iter())
            .filter(|(p, d)| {
                *p == P0
                    && matches!(d, Decision::ChooseOption { options, .. }
                        if options[0].contains("battlefield"))
            })
            .count();
        assert_eq!(options, usize::from(offered), "{found} {forest}");
        let zone = if offered {
            Zone::Battlefield
        } else {
            Zone::Hand(P0)
        };
        assert_eq!(t.zone(card), zone, "{found} {forest}");
    }
}

#[test]
fn an_aura_that_cant_enchant_it_isnt_offered_to_be_put_there_attached_to_it() {
    cr!("608.2d", "303.4i");
    interp!("impossible-choice-options-not-offered");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Evershrike",
        "You can't put an Aura onto the battlefield this way unless that Aura can legally be attached to Evershrike."
    );
    // Evershrike: "{X}{W/B}{W/B}: Return this card from your graveyard to the battlefield. You may
    // put an Aura card with mana value X or less from your hand onto the battlefield attached to it.
    // If you don't, exile this creature." Utopia Sprawl enchants a Forest.
    supported("Evershrike");
    for (hand, offered) in [
        (vec!["Utopia Sprawl"], 0),
        (vec!["Utopia Sprawl", "Pacifism"], 1),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Forest");
        let evershrike = t.graveyard(P0, "Evershrike");
        let cards: Vec<ObjectId> = hand.iter().map(|c| t.hand(P0, c)).collect();
        rich(&mut t);
        t.g.turn.priority = Some(P0);
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        t.activate(P0, evershrike, 0, &[]).expect("activated");
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), offered, "{hand:?}");
        assert!(choices(&t, from).iter().all(|c| !c.contains(&e(cards[0]))));
        assert_eq!(t.zone(cards[0]), Zone::Hand(P0));
        let zone = [Zone::Exile, Zone::Battlefield][offered];
        assert_eq!(t.zone(evershrike), zone, "{hand:?}");
    }
    // Reins of the Vinesteed (green): "When enchanted creature dies, you may return this card from
    // your graveyard to the battlefield attached to a creature that shares a creature type with that
    // creature." Mirran Crusader, another Human Knight, has protection from green.
    ruling!(
        "Reins of the Vinesteed",
        "You can't return Reins of the Vinesteed to the battlefield attached to a creature that has protection from green, for example."
    );
    supported("Reins of the Vinesteed");
    for (others, offered) in [
        (vec!["Grizzly Bears"], false),
        (vec!["Grizzly Bears", "Mirran Crusader"], false),
        (vec!["Mirran Crusader", "Black Knight"], true),
    ] {
        let mut t = TestGame::new(2);
        let knight = t.battlefield(P0, "Silver Knight");
        let reins = t.battlefield(P0, "Reins of the Vinesteed");
        t.g.attach(reins, e(knight));
        t.settle();
        let others: Vec<ObjectId> = others.iter().map(|c| t.battlefield(P1, c)).collect();
        t.g.destroy(knight, None);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(offered), "{others:?}");
        let now = t.obj_now(reins);
        let want = match offered {
            true => (Zone::Battlefield, Some(e(others[1]))),
            false => (Zone::Graveyard(P0), None),
        };
        assert_eq!((now.zone, now.attached_to), want);
    }
}

#[test]
fn a_cast_is_offered_whatever_its_cost_can_be_paid_with() {
    cr!("608.2d", "608.2g", "601.3", "118.3");
    interp!("impossible-choice-options-not-offered");
    // Toshiro Umezawa: "Whenever a creature an opponent controls dies, you may cast target instant
    // card from your graveyard." It costs what it costs to cast: mana from sources that sacrifice
    // themselves, life for Phyrexian mana, cards or creatures in place of mana, an alternative cost
    // or additional costs all count.
    const TOSHIRO: &str = "Toshiro Umezawa";
    supported(TOSHIRO);
    let pikers = ["Goblin Piker"; 4];
    let lands = |name: &'static str, n: usize| vec![name; n];
    // (the card; what else P0 has on the battlefield; the lands tapped; how many other cards are in
    // P0's graveyard; P0's life; whether it can be cast)
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&str, Vec<&str>, bool, usize, i32, bool)> = vec![
        ("Dark Ritual", vec![], false, 0, 20, false),
        ("Dark Ritual", vec!["Lotus Petal"], false, 0, 20, true),
        ("Dark Ritual", vec!["Blood Pet"], false, 0, 20, true),
        ("Dark Ritual", lands("Forest", 3), false, 0, 20, false),
        // {G/P}, and {1}{B/P}{B/P}.
        ("Mutagenic Growth", vec![], false, 0, 2, true),
        ("Mutagenic Growth", vec![], false, 0, 1, false),
        ("Dismember", vec!["Forest"], false, 0, 4, true),
        ("Dismember", vec!["Forest"], false, 0, 3, false),
        // Delve ({4}{B}), convoke ({2}{R}{R}; Toshiro could help too).
        ("Murderous Cut", vec!["Swamp"], false, 4, 20, true),
        ("Murderous Cut", vec!["Swamp"], false, 3, 20, false),
        ("Stoke the Flames", pikers[..3].to_vec(), false, 0, 20, true),
        (
            "Stoke the Flames",
            pikers[..2].to_vec(),
            false,
            0,
            20,
            false,
        ),
        // "If you control a Swamp, you may pay 4 life"; "you may sacrifice two Mountains"; "you may
        // return two Islands you control to their owner's hand".
        ("Snuff Out", vec!["Swamp"], true, 0, 4, true),
        ("Snuff Out", vec!["Swamp"], true, 0, 3, false),
        ("Snuff Out", vec!["Forest"], true, 0, 20, false),
        ("Fireblast", lands("Mountain", 2), true, 0, 20, true),
        ("Fireblast", lands("Mountain", 1), true, 0, 20, false),
        ("Gush", lands("Island", 2), true, 0, 20, true),
        // X can be 0.
        ("Stroke of Genius", lands("Island", 3), false, 0, 20, true),
        ("Stroke of Genius", lands("Island", 2), false, 0, 20, false),
        // No mana cost, which can't be paid (CR 118.6); nothing to counter (CR 601.2c).
        ("Evermind", lands("Island", 5), false, 0, 20, false),
        ("Counterspell", lands("Island", 5), false, 0, 20, false),
        // "As an additional cost to cast this spell, sacrifice a land."
        ("Crop Rotation", vec!["Forest"], false, 0, 20, true),
        ("Crop Rotation", vec!["Lotus Petal"], false, 0, 20, false),
        // A cost that's increased or reduced.
        (
            "Dark Ritual",
            vec!["Swamp", "Thalia, Guardian of Thraben"],
            false,
            0,
            20,
            false,
        ),
        (
            "Dark Ritual",
            vec!["Swamp", "Forest", "Thalia, Guardian of Thraben"],
            false,
            0,
            20,
            true,
        ),
        ("Altar's Reap", vec!["Swamp"], false, 0, 20, false),
        (
            "Altar's Reap",
            vec!["Swamp", "Goblin Electromancer"],
            false,
            0,
            20,
            true,
        ),
    ];
    for (name, there, tapped, others, life, castable) in cases {
        supported(name);
        let mut t = TestGame::new(2);
        t.battlefield(P0, TOSHIRO);
        for c in &there {
            let id = t.battlefield(P0, c);
            if tapped {
                t.g.tap(id);
            }
        }
        for _ in 0..others {
            t.graveyard(P0, "Island");
        }
        t.g.players[P0.idx()].life = life;
        let instant = t.graveyard(P0, name);
        let giant = t.battlefield(P1, "Hill Giant");
        t.battlefield(P1, "Hill Giant");
        t.settle();
        t.g.destroy(giant, None);
        t.answer_targets(P0, &[e(instant)]);
        t.settle();
        let case = format!("{name} {there:?} {tapped} {others} {life}");
        assert_eq!(resolve_agreeing(&mut t), usize::from(castable), "{case}");
        let want = if castable {
            Zone::Stack
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.zone(instant), want, "{case}");
    }
}

#[test]
fn only_the_ways_in_which_it_can_be_cast_are_offered() {
    cr!("608.2d", "608.2g", "118.9", "601.2b");
    interp!("impossible-choice-options-not-offered");
    // Snuff Out ({3}{B}): "If you control a Swamp, you may pay 4 life rather than pay this spell's
    // mana cost."
    for (tapped, life, ways) in [(false, 20, 2), (true, 20, 1), (false, 3, 1)] {
        for way in 0..ways {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Toshiro Umezawa");
            for id in t.lands(P0, "Swamp", 4) {
                if tapped {
                    t.g.tap(id);
                }
            }
            t.g.players[P0.idx()].life = life;
            let card = t.graveyard(P0, "Snuff Out");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Hill Giant");
            t.settle();
            t.g.destroy(giant, None);
            t.answer_targets(P0, &[e(card)]);
            t.settle();
            let from = t.asked().len();
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(way));
            t.resolve();
            assert_eq!(t.zone(card), Zone::Stack);
            let asked = (t.asked()[from..].iter()).find_map(|(p, d)| match d {
                Decision::ChooseOption { options, .. } if *p == P0 => Some(options.len()),
                _ => None,
            });
            assert_eq!(asked, (ways == 2).then_some(2), "{tapped} {life}");
            let for_life = if ways == 2 { way == 1 } else { tapped };
            let paid = if for_life { 4 } else { 0 };
            assert_eq!(t.life(P0), life - paid, "{tapped} {life} {way}");
        }
    }
}
