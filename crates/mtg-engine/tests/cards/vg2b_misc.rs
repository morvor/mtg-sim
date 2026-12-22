//! verified-gap-2 (chunk B): activated abilities whose cost discards, pays life or
//! sacrifices and whose effect isn't a draw: pumps and grants ("discard a card at
//! random", "discard a creature card ... +X/+X where X is its mana value", bloodrush,
//! channel, grandeur), "can't block", "can't be blocked except by ...", "all creatures
//! able to block ... do so", goad, transform, tap or untap, gaining control, becoming a
//! creature or a Forest, returning a land or creature card from a graveyard, explore,
//! connive, proliferate, copying an ability, "each opponent sacrifices", and lifelink
//! grants with activation limits. Each row checks what the Oracle text gives, to what
//! and for how long, with a decoy for each target restriction, cost filter and
//! activation restriction.

use super::vg2b_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether `id` can block at all now.
fn can_block_now(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    t.g.can_block_at_all(id)
}

#[test]
fn vg2b_discard_cost_pumps() {
    cr!("602.2", "118.3", "701.9a", "611.2a");
    let rows: &[Row] = &[
        ("Pardic Lancer", || {
            // "Discard a card at random: ~ gets +1/+0 and gains first strike until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pardic Lancer");
            assert!(refused(&mut t, P0, s, "random", &[]), "no card to discard");
            let c = t.hand(P0, "Shock");
            pump_self(&mut t, s, "random", (1, 0), &[K::FirstStrike]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            assert!(entity_choices(&t, P0).is_empty(), "at random");
        }),
        ("Erstwhile Trooper", || {
            // "Discard a creature card: ~ gets +2/+2 and gains trample until end of turn.
            // Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Erstwhile Trooper");
            let shock = t.hand(P0, "Shock");
            assert!(
                refused(&mut t, P0, s, "creature card", &[]),
                "no creature card"
            );
            let a = t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Hill Giant");
            choose(&mut t, P0, &[a]);
            act(&mut t, P0, s, "creature card", &[]).expect("activating");
            chose_among(&t, a, &[a], &[shock]);
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 4));
            assert!(t.obj_now(s).has_keyword(K::Trample));
            assert!(
                refused(&mut t, P0, s, "creature card", &[]),
                "once each turn"
            );
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 2));
            assert!(!t.obj_now(s).has_keyword(K::Trample), "until end of turn");
        }),
        ("Pulsating Illusion", || {
            // "Discard a card: ~ gets +4/+4 until end of turn. Activate only once each
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pulsating Illusion");
            let c = t.hand(P0, "Shock");
            t.hand(P0, "Opt");
            choose(&mut t, P0, &[c]);
            pump_self(&mut t, s, "+4/+4", (4, 4), &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pulsating Illusion");
            in_hand(&mut t, P0, &["Shock", "Opt"]);
            act(&mut t, P0, s, "+4/+4", &[]).expect("activating");
            t.resolve_all();
            assert!(refused(&mut t, P0, s, "+4/+4", &[]), "once each turn");
            assert_eq!(t.pt(s), (4, 5));
        }),
        ("Volrath the Fallen", || {
            // "{1}{B}, Discard a creature card: ~ gets +X/+X until end of turn, where X is
            // the discarded card's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Volrath the Fallen");
            pay(&mut t, P0, "1B");
            let shock = t.hand(P0, "Shock");
            let giant = t.hand(P0, "Hill Giant");
            choose(&mut t, P0, &[giant]);
            pump_self(&mut t, s, "discarded card", (4, 4), &[]);
            chose_among(&t, giant, &[giant], &[shock]);
            assert!(now_in(&t, giant, Zone::Graveyard(P0)));
        }),
        ("Inner Demons Gangsters", || {
            // "Discard a card: ~ gets +1/+0 and gains menace until end of turn. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Inner Demons Gangsters");
            in_hand(&mut t, P0, &["Shock", "Opt"]);
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "menace", &[]), "only as a sorcery");
            p0_main(&mut t);
            pump_self(&mut t, s, "menace", (1, 0), &[K::Menace]);
            hands(&t, &[1, 0]);
        }),
        ("Oona's Prowler", || {
            // "Discard a card: ~ gets -2/-0 until end of turn. Any player may activate
            // this ability."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oona's Prowler");
            let c = t.hand(P1, "Shock");
            let mine = t.hand(P0, "Opt");
            act(&mut t, P1, s, "-2/-0", &[]).expect("P1 activates it");
            assert!(now_in(&t, c, Zone::Graveyard(P1)), "P1 discards");
            assert!(now_in(&t, mine, Zone::Hand(P0)));
            t.resolve_all();
            assert_eq!(t.pt(s), (1, 1));
            next_turn(&mut t);
            assert_eq!(t.pt(s), (3, 1));
        }),
        ("Cephalid Inkshrouder", || {
            // "Discard a card: ~ gains shroud until end of turn and can't be blocked this
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cephalid Inkshrouder");
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.hand(P0, "Shock");
            act(&mut t, P0, s, "shroud", &[]).expect("activating");
            t.resolve_all();
            assert!(t.obj_now(s).has_keyword(K::Shroud));
            attacking(&mut t, &[s]);
            assert!(!can_block(&mut t, blocker, s), "can't be blocked");
            // Both end with the turn.
            t.advance_to(P0, Step::PrecombatMain);
            assert!(!t.obj_now(s).has_keyword(K::Shroud), "until end of turn");
            attacking(&mut t, &[s]);
            assert!(can_block(&mut t, blocker, s), "this turn only");
        }),
        ("Ghost Tactician", || {
            // "{W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ghost Tactician");
            pay(&mut t, P0, "W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.hand(P0, "Shock");
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+0",
                &[],
                &[],
                &[(s, (1, 0)), (b, (1, 0))],
                &[theirs],
            );
        }),
        ("Viashino Lashclaw", || {
            // "{T}, Discard a card: Creatures you control gain haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Viashino Lashclaw");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.hand(P0, "Shock");
            group_effect(
                &mut t,
                P0,
                s,
                "haste",
                &[],
                &[K::Haste],
                &[(s, (0, 0)), (b, (0, 0))],
                &[theirs],
            );
        }),
        ("Viashino Shanktail", || {
            // "Bloodrush — {2}{R}, Discard ~: Target attacking creature gets +3/+1 and
            // gains first strike until end of turn."
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            pay(&mut t, P0, "2R");
            let s = t.hand(P0, "Viashino Shanktail");
            attacking(&mut t, &[a]);
            pump_target(
                &mut t,
                P0,
                s,
                "attacking",
                a,
                &[idle],
                (3, 1),
                &[K::FirstStrike],
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Wasteland Viper", || {
            // "Bloodrush — {G}, Discard ~: Target attacking creature gets +1/+2 and gains
            // deathtouch until end of turn."
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            pay(&mut t, P0, "G");
            let s = t.hand(P0, "Wasteland Viper");
            attacking(&mut t, &[a]);
            pump_target(
                &mut t,
                P0,
                s,
                "attacking",
                a,
                &[idle],
                (1, 2),
                &[K::Deathtouch],
            );
        }),
        ("Wrecking Ogre", || {
            // "Bloodrush — {3}{R}{R}, Discard ~: Target attacking creature gets +3/+3 and
            // gains double strike until end of turn."
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            pay(&mut t, P0, "3RR");
            let s = t.hand(P0, "Wrecking Ogre");
            attacking(&mut t, &[a]);
            pump_target(
                &mut t,
                P0,
                s,
                "attacking",
                a,
                &[idle],
                (3, 3),
                &[K::DoubleStrike],
            );
        }),
        ("Stegron the Dinosaur Man", || {
            // "Dinosaur Formula — {1}{R}, Discard ~: Until end of turn, target creature you
            // control gets +3/+1 and becomes a Dinosaur in addition to its other types."
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            pay(&mut t, P0, "1R");
            let s = t.hand(P0, "Stegron the Dinosaur Man");
            pump_target_and(
                &mut t,
                P0,
                s,
                "dinosaur",
                a,
                &[theirs],
                (3, 1),
                &[],
                |t, a| {
                    let c = &t.obj_now(a).chars;
                    assert!(c.has_subtype("Dinosaur") && c.has_subtype("Bear"));
                },
            );
            assert!(
                !t.obj_now(a).chars.has_subtype("Dinosaur"),
                "until end of turn"
            );
        }),
        ("Slumbering Tora", || {
            // "{2}, Discard a Spirit or Arcane card: ~ becomes an X/X Cat artifact creature
            // until end of turn, where X is the discarded card's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slumbering Tora");
            pay(&mut t, P0, "2");
            let bears = t.hand(P0, "Grizzly Bears");
            let arcane = t.hand(P0, "Glacial Ray");
            let spirit = t.hand(P0, "Kami of Ancient Law");
            choose(&mut t, P0, &[arcane]);
            act(&mut t, P0, s, "cat", &[]).expect("activating");
            chose_among(&t, arcane, &[arcane, spirit], &[bears]);
            t.resolve_all();
            let o = t.obj_now(s);
            assert!(o.is_creature() && o.chars.has_subtype("Cat"));
            assert!(o.is(mtg_engine::types::CardType::Artifact));
            assert_eq!(t.pt(s), (2, 2), "Glacial Ray's mana value");
            next_turn(&mut t);
            assert!(!t.obj_now(s).is_creature());
        }),
        ("Toymaker", || {
            // "{1}, {T}, Discard a card: Target noncreature artifact becomes an artifact
            // creature with power and toughness each equal to its mana value until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Toymaker");
            pay(&mut t, P0, "1");
            let stone = t.battlefield(P1, "Mind Stone");
            let thopter = t.battlefield(P0, "Ornithopter");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            t.hand(P0, "Shock");
            act(&mut t, P0, s, "artifact creature", &[ob(stone)]).expect("activating");
            offers(&t, P0, &[stone], &[thopter, anthem, s]);
            t.resolve_all();
            assert!(t.obj_now(stone).is_creature());
            assert_eq!(t.pt(stone), (2, 2), "Mind Stone's mana value");
            next_turn(&mut t);
            assert!(!t.obj_now(stone).is_creature());
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_discard_cost_effects() {
    cr!("602.2", "118.3", "115.1", "701.44a", "701.15a");
    let rows: &[Row] = &[
        ("Bola Warrior", || {
            // "{R}, {T}, Discard a card: Target creature can't block this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bola Warrior");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            t.hand(P0, "Shock");
            act(&mut t, P0, s, "can't block", &[ob(b)]).expect("activating");
            offers(&t, P0, &[b, other], &[stone]);
            t.resolve_all();
            assert!(!can_block_now(&mut t, b));
            assert!(can_block_now(&mut t, other));
            t.advance_to(P1, Step::PrecombatMain);
            assert!(can_block_now(&mut t, b), "this turn only");
        }),
        ("Shinen of Fear's Chill", || {
            // "Channel — {1}{B}, Discard ~: Target creature can't block this turn."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1B");
            let s = t.hand(P0, "Shinen of Fear's Chill");
            let b = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "can't block", &[ob(b)]).expect("activating");
            offers(&t, P0, &[b, other], &[stone]);
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            assert!(!can_block_now(&mut t, b));
            assert!(can_block_now(&mut t, other));
            t.advance_to(P1, Step::PrecombatMain);
            assert!(can_block_now(&mut t, b), "this turn only");
        }),
        ("Firefright Mage", || {
            // "{1}{R}, {T}, Discard a card: Target creature can't be blocked this turn
            // except by artifact creatures and/or red creatures."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Firefright Mage");
            pay(&mut t, P0, "1R");
            let a = t.battlefield(P0, "Grizzly Bears");
            let green = t.battlefield(P1, "Grizzly Bears");
            let red = t.battlefield(P1, "Raging Goblin");
            let art = t.battlefield(P1, "Ornithopter");
            let stone = t.battlefield(P1, "Mind Stone");
            t.hand(P0, "Shock");
            act(&mut t, P0, s, "except by", &[ob(a)]).expect("activating");
            offers(&t, P0, &[a, green], &[stone]);
            t.resolve_all();
            attacking(&mut t, &[a]);
            assert!(!can_block(&mut t, green, a), "a green creature");
            assert!(can_block(&mut t, red, a), "a red creature");
            assert!(can_block(&mut t, art, a), "an artifact creature");
            t.advance_to(P0, Step::PrecombatMain);
            attacking(&mut t, &[a]);
            assert!(can_block(&mut t, green, a), "this turn only");
        }),
        ("Shinen of Life's Roar", || {
            // "Channel — {2}{G}{G}, Discard ~: All creatures able to block target creature
            // this turn do so."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2GG");
            let s = t.hand(P0, "Shinen of Life's Roar");
            // (A 3/3, so it survives its blockers and attacks again the next turn.)
            let a = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let b1 = t.battlefield(P1, "Savannah Lions");
            let b2 = t.battlefield(P1, "Ornithopter");
            let tapped = t.battlefield(P1, "Raging Goblin");
            t.g.tap(tapped);
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "able to block", &[ob(a)]).expect("activating");
            offers(&t, P0, &[a, other, b1], &[stone]);
            t.resolve_all();
            let att = [(a, Entity::Player(P1)), (other, Entity::Player(P1))];
            declare(&mut t, &att);
            t.advance_to(P0, Step::DeclareBlockers);
            let c = t.g.combat.as_ref().expect("combat");
            let blocking: Vec<(ObjectId, ObjectId)> = c
                .blockers
                .iter()
                .flat_map(|bi| bi.blocking.iter().map(move |x| (bi.id, *x)))
                .collect();
            assert!(blocking.contains(&(b1, a)) && blocking.contains(&(b2, a)));
            assert!(!blocking.iter().any(|(b, _)| *b == tapped));
            assert!(!blocking.iter().any(|(_, x)| *x == other));
            // The next turn nobody has to block it.
            t.advance_to(P0, Step::PrecombatMain);
            declare(&mut t, &[(a, Entity::Player(P1))]);
            t.advance_to(P0, Step::DeclareBlockers);
            let c = t.g.combat.as_ref().expect("combat");
            assert!(c.blockers.is_empty(), "this turn only");
        }),
        ("Saiba Trespassers", || {
            // "Channel — {3}{U}, Discard ~: Tap up to two target creatures you don't
            // control. Those creatures don't untap during their controller's next untap
            // step."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "3U");
            let s = t.hand(P0, "Saiba Trespassers");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Savannah Lions");
            let mine = t.battlefield(P0, "Craw Wurm");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to two", &[]).expect("activating");
            offers(&t, P0, &[a, b, idle], &[mine]);
            ruling!(
                "Saiba Trespassers",
                "Discarding the card is part of the cost to activate a channel ability."
            );
            assert!(
                now_in(&t, s, Zone::Graveyard(P0)),
                "discarded as it's activated"
            );
            t.resolve_all();
            assert!(t.obj_now(a).tapped && t.obj_now(b).tapped && !t.obj_now(idle).tapped);
            t.advance_to(P1, Step::Upkeep);
            assert!(
                t.obj_now(a).tapped && t.obj_now(b).tapped,
                "skipped their untap"
            );
            t.advance_to(P1, Step::End);
            t.advance_to(P1, Step::Upkeep);
            assert!(
                !t.obj_now(a).tapped && !t.obj_now(b).tapped,
                "only the next one"
            );
        }),
        ("Overtaker", || {
            // "{3}{U}, {T}, Discard a card: Untap target creature and gain control of it
            // until end of turn. That creature gains haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Overtaker");
            pay(&mut t, P0, "3U");
            let c = t.battlefield(P1, "Hill Giant");
            t.g.tap(c);
            let stone = t.battlefield(P1, "Mind Stone");
            t.hand(P0, "Shock");
            act(&mut t, P0, s, "gain control", &[ob(c)]).expect("activating");
            offers(&t, P0, &[c], &[stone]);
            t.resolve_all();
            assert!(!t.obj_now(c).tapped, "untapped");
            assert_eq!(t.obj_now(c).controller, P0);
            assert!(t.obj_now(c).has_keyword(K::Haste));
            next_turn(&mut t);
            assert_eq!(t.obj_now(c).controller, P1, "until end of turn");
            assert!(!t.obj_now(c).has_keyword(K::Haste));
        }),
        ("Mind Over Matter", || {
            // "Discard a card: You may tap or untap target artifact, creature, or land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mind Over Matter");
            let c = t.battlefield(P1, "Hill Giant");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            let land = t.battlefield(P1, "Forest");
            in_hand(&mut t, P0, &["Shock", "Opt", "Duress"]);
            option(&mut t, P0, 0);
            act(&mut t, P0, s, "tap or untap", &[ob(c)]).expect("activating");
            offers(&t, P0, &[c, stone, land], &[anthem]);
            t.resolve_all();
            assert!(t.obj_now(c).tapped, "tapped");
            // "You may": declined, it stays tapped.
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "tap or untap", &[ob(c)]).expect("activating");
            t.resolve_all();
            assert!(t.obj_now(c).tapped, "declined: neither");
            option(&mut t, P0, 1);
            act(&mut t, P0, s, "tap or untap", &[ob(c)]).expect("activating");
            t.resolve_all();
            assert!(!t.obj_now(c).tapped, "untapped");
            hands(&t, &[0, 0]);
        }),
        ("Trickster Mage", || {
            // "{U}, {T}, Discard a card: You may tap or untap target artifact, creature,
            // or land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trickster Mage");
            pay(&mut t, P0, "U");
            let land = t.battlefield(P1, "Forest");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            let c = t.battlefield(P1, "Hill Giant");
            t.hand(P0, "Shock");
            option(&mut t, P0, 0);
            act(&mut t, P0, s, "tap or untap", &[ob(land)]).expect("activating");
            offers(&t, P0, &[land, stone, c], &[anthem]);
            t.resolve_all();
            assert!(t.obj_now(land).tapped);
            hands(&t, &[0, 0]);
            // "You may": declined, the land stays untapped.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trickster Mage");
            pay(&mut t, P0, "U");
            let land = t.battlefield(P1, "Forest");
            t.hand(P0, "Shock");
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "tap or untap", &[ob(land)]).expect("activating");
            t.resolve_all();
            assert!(!t.obj_now(land).tapped, "declined: neither");
            hands(&t, &[0, 0]);
        }),
        ("Deepwood Elder", || {
            // "{X}{G}{G}, {T}, Discard a card: X target lands become Forests until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deepwood Elder");
            pay(&mut t, P0, "2GG");
            let a = t.battlefield(P1, "Island");
            let b = t.battlefield(P1, "Mountain");
            let idle = t.battlefield(P1, "Swamp");
            let c = t.battlefield(P1, "Grizzly Bears");
            t.hand(P0, "Shock");
            x_is(&mut t, P0, 2);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "forests", &[]).expect("activating");
            offers(&t, P0, &[a, b, idle], &[c]);
            t.resolve_all();
            for l in [a, b] {
                let ch = &t.obj_now(l).chars;
                assert!(ch.has_subtype("Forest"));
                assert!(!ch.has_subtype("Island") && !ch.has_subtype("Mountain"));
            }
            assert!(t.obj_now(idle).chars.has_subtype("Swamp"));
            next_turn(&mut t);
            assert!(t.obj_now(a).chars.has_subtype("Island"));
        }),
        ("Ultimo, Civilization's End", || {
            // "{2}{B}, Discard ~: Each opponent sacrifices a creature of their choice."
            let mut t = TestGame::new(3);
            pay(&mut t, P0, "2B");
            let s = t.hand(P0, "Ultimo, Civilization's End");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Grizzly Bears");
            let a2 = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P2, "Savannah Lions");
            choose(&mut t, P1, &[a2]);
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            t.resolve_all();
            assert!(t.on_battlefield(mine));
            assert!(t.on_battlefield(a) && !t.on_battlefield(a2), "P1's choice");
            assert!(!t.on_battlefield(b));
        }),
        ("Altanak, the Thrice-Called", || {
            // "{1}{G}, Discard ~: Return target land card from your graveyard to the
            // battlefield tapped."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1G");
            let s = t.hand(P0, "Altanak, the Thrice-Called");
            let l = t.graveyard(P0, "Forest");
            let c = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Island");
            act(&mut t, P0, s, "land card", &[ob(l)]).expect("activating");
            offers(&t, P0, &[l], &[c, theirs]);
            t.resolve_all();
            assert!(t.on_battlefield(l) && t.obj_now(l).tapped);
            assert_eq!(t.obj_now(l).controller, P0);
        }),
        ("Floral Evoker", || {
            // "{G}, Discard a creature card: Return target land card from your graveyard to
            // the battlefield tapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Floral Evoker");
            pay(&mut t, P0, "G");
            let shock = t.hand(P0, "Shock");
            let l = t.graveyard(P0, "Forest");
            let c = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Island");
            assert!(
                refused(&mut t, P0, s, "land card", &[ob(l)]),
                "no creature card"
            );
            let bears = t.hand(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "land card", &[ob(l)]).expect("activating");
            offers(&t, P0, &[l], &[c, theirs]);
            chose_among(&t, bears, &[bears], &[shock]);
            t.resolve_all();
            assert!(t.on_battlefield(l) && t.obj_now(l).tapped);
        }),
        ("Eiganjo, Seat of the Empire", || {
            // "Channel — {2}{W}, Discard ~: It deals 4 damage to target attacking or
            // blocking creature. This ability costs {1} less to activate for each
            // legendary creature you control."
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P1, "Jugan, the Rising Star");
            let l = pay(&mut t, P0, "1W");
            let s = t.hand(P0, "Eiganjo, Seat of the Empire");
            let att = t.battlefield(P1, "Hill Giant");
            let att2 = t.battlefield(P1, "Savannah Lions");
            let idle = t.battlefield(P1, "Craw Wurm");
            let blocker = t.battlefield(P0, "Spined Wurm");
            let mine_idle = t.battlefield(P0, "Grizzly Bears");
            p0_blocks(&mut t, &[att, att2], &[(blocker, att2)]);
            act(&mut t, P0, s, "4 damage", &[ob(att)]).expect("activating");
            offers(&t, P0, &[att, att2, blocker], &[idle, mine_idle]);
            assert!(all_tapped(&t, &l), "{{2}}{{W}} less {{1}}");
            t.resolve_all();
            assert!(!t.on_battlefield(att), "4 damage to the 3/3");
            assert_eq!(marked(&t, idle), 0);
        }),
        ("Skoa, Embermage", || {
            // "Grandeur — Discard another card named Skoa, Embermage, Sacrifice two
            // Mountains: Skoa deals 4 damage to any target."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skoa, Embermage");
            let other = t.hand(P0, "Grizzly Bears");
            let m1 = t.battlefield(P0, "Mountain");
            let m2 = t.battlefield(P0, "Mountain");
            let forest = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mountain");
            assert!(
                refused(&mut t, P0, s, "4 damage", &[pl(P1)]),
                "no other Skoa"
            );
            let skoa = t.hand(P0, "Skoa, Embermage");
            choose(&mut t, P0, &[skoa]);
            choose(&mut t, P0, &[m1, m2]);
            act(&mut t, P0, s, "4 damage", &[pl(P1)]).expect("activating");
            chose_among(&t, skoa, &[skoa], &[other]);
            chose_among(&t, m1, &[m1, m2], &[forest, theirs]);
            t.resolve_all();
            lives(&t, &[20, 16]);
            assert!(now_in(&t, skoa, Zone::Graveyard(P0)));
            all_in(&t, &[m1, m2], Zone::Graveyard(P0));
        }),
        ("Tomb Robber", || {
            // "{1}, Discard a card: ~ explores."
            ruling!(
                "Tomb Robber",
                "If it's a land card, they'll put it into their hand. Otherwise, they'll put a +1/+1 counter on that creature"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tomb Robber");
            pay(&mut t, P0, "3");
            in_hand(&mut t, P0, &["Shock", "Opt", "Duress"]);
            let top = stack(&mut t, P0, &["Forest", "Grizzly Bears", "Hill Giant"]);
            act(&mut t, P0, s, "explores", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Hand(P0)), "a land: to hand");
            assert!(revealed(&t, "Forest"));
            assert_eq!(t.counters(s, "+1/+1"), 0);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "explores", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(t.counters(s, "+1/+1"), 1, "a nonland card: a counter");
            assert!(revealed(&t, "Grizzly Bears"));
            assert!(
                now_in(&t, top[1], Zone::Graveyard(P0)),
                "put into the graveyard"
            );
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "explores", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(t.counters(s, "+1/+1"), 2);
            assert_eq!(top_n(&t, P0, 1), vec![top[2]], "or left on top");
            hands(&t, &[1, 0]);
        }),
        ("Heir of Falkenrath // Heir to the Night", || {
            // "Discard a card: Transform ~. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heir of Falkenrath // Heir to the Night");
            assert!(
                refused(&mut t, P0, s, "transform", &[]),
                "no card to discard"
            );
            in_hand(&mut t, P0, &["Shock", "Opt"]);
            act(&mut t, P0, s, "transform", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(t.obj_now(s).chars.name.as_str(), "Heir to the Night");
            assert!(t.obj_now(s).has_keyword(K::Flying));
            assert_eq!(t.pt(s), (3, 2));
            mtg_engine::dfc::transform(&mut t.g, s);
            t.g.recompute();
            assert!(refused(&mut t, P0, s, "transform", &[]), "once each turn");
            hands(&t, &[1, 0]);
        }),
        ("Maeve, Insidious Singer", || {
            // "{2}{U}: Goad target creature. Whenever that creature attacks one of your
            // opponents this turn, you draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Maeve, Insidious Singer");
            pay(&mut t, P0, "2U");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "goad", &[ob(b)]).expect("activating");
            offers(&t, P0, &[b, other], &[stone]);
            t.resolve_all();
            assert_eq!(t.obj_now(b).goaded_by, vec![P0]);
            attacking(&mut t, &[b, other]);
            t.resolve_all();
            hands(&t, &[1, 0]);
            // "This turn": attacking again on P0's next turn draws nothing more (only the
            // draw step's card).
            t.advance_to(P0, Step::PrecombatMain);
            hands(&t, &[2, 1]);
            attacking(&mut t, &[b]);
            t.resolve_all();
            hands(&t, &[2, 1]);
            // P1's creature, goaded on P1's turn, has to attack and attacks P0: not one of
            // P0's opponents, so no card. It stays goaded until P0's next turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Maeve, Insidious Singer");
            pay(&mut t, P0, "2U");
            let c = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            act(&mut t, P0, s, "goad", &[ob(c)]).expect("activating");
            t.resolve_all();
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert_eq!(
                t.g.combat.as_ref().and_then(|cb| cb.attack_target(c)),
                Some(Entity::Player(P0)),
                "goaded: it attacks"
            );
            hands(&t, &[0, 0]);
            t.advance_to(P1, Step::End);
            assert_eq!(t.obj_now(c).goaded_by, vec![P0]);
            t.advance_to(P0, Step::Upkeep);
            assert!(t.obj_now(c).goaded_by.is_empty(), "until P0's next turn");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_life_cost_misc() {
    cr!("602.2", "119.4", "701.50a");
    let rows: &[Row] = &[
        ("Phyrexian Colossus", || {
            // "Pay 8 life: Untap ~."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Phyrexian Colossus");
            t.g.tap(s);
            t.g.players[0].life = 7;
            assert!(refused(&mut t, P0, s, "untap", &[]), "7 life");
            t.g.players[0].life = 20;
            act(&mut t, P0, s, "untap", &[]).expect("activating");
            lives(&t, &[12, 20]);
            t.resolve_all();
            assert!(!t.obj_now(s).tapped);
        }),
        ("M.O.D.O.K.", || {
            // "Mental Organism — Pay 3 life: M.O.D.O.K. connives. Activate only during your
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "M.O.D.O.K.");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "connives", &[]), "P1's turn");
            t.set_step(P0, Step::End);
            choose_moved(&mut t, P0, &[top[0]]);
            act(&mut t, P0, s, "connives", &[]).expect("activating");
            lives(&t, &[17, 20]);
            t.resolve_all();
            assert!(
                now_in(&t, top[0], Zone::Graveyard(P0)),
                "drew, then discarded it"
            );
            assert_eq!(t.counters(s, "+1/+1"), 1, "a nonland card");
            hands(&t, &[0, 0]);
        }),
        ("Fleshless Gladiator", || {
            // "Corrupted — {2}{B}: Return this card from your graveyard to the battlefield
            // tapped. You lose 1 life. Activate only if an opponent has three or more
            // poison counters."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Fleshless Gladiator");
            pay(&mut t, P0, "2B");
            set_poison(&mut t, P1, 2);
            set_poison(&mut t, P0, 5);
            assert!(refused(&mut t, P0, s, "return", &[]), "two poison counters");
            set_poison(&mut t, P1, 3);
            act(&mut t, P0, s, "return", &[]).expect("activating");
            t.resolve_all();
            assert!(t.on_battlefield(s) && t.obj_now(s).tapped);
            lives(&t, &[19, 20]);
        }),
        ("Strands of Night", || {
            // "{B}{B}, Pay 2 life, Sacrifice a Swamp: Return target creature card from your
            // graveyard to the battlefield."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Strands of Night");
            pay(&mut t, P0, "BB");
            let island = t.battlefield(P0, "Island");
            let theirs_l = t.battlefield(P1, "Swamp");
            let swamp = t.battlefield(P0, "Swamp");
            let c = t.graveyard(P0, "Hill Giant");
            let nc = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            choose(&mut t, P0, &[swamp]);
            act(&mut t, P0, s, "creature card", &[ob(c)]).expect("activating");
            offers(&t, P0, &[c], &[nc, theirs]);
            chose_among(&t, swamp, &[swamp], &[island, theirs_l]);
            lives(&t, &[18, 20]);
            t.resolve_all();
            assert!(t.on_battlefield(c));
            assert_eq!(t.obj_now(c).controller, P0);
        }),
        ("Scientist Supreme of A.I.M.", || {
            // "Pay 2 life: Copy target activated or triggered ability you control from an
            // artifact source. You may choose new targets for the copy. Activate only
            // during your turn and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scientist Supreme of A.I.M.");
            let bauble = t.battlefield(P0, "Mishra's Bauble");
            let gob = t.battlefield(P0, "Prodigal Sorcerer");
            let theirs = t.battlefield(P1, "Mishra's Bauble");
            t.lands(P0, "Wastes", 1);
            let a = act(&mut t, P0, bauble, "look", &[pl(P1)])
                .expect("activating")
                .expect("on the stack");
            let p = act(&mut t, P0, gob, "damage", &[pl(P1)])
                .expect("activating")
                .expect("on the stack");
            let o = act(&mut t, P1, theirs, "look", &[pl(P0)])
                .expect("activating")
                .expect("on the stack");
            act(&mut t, P0, s, "copy target", &[ob(a)]).expect("activating");
            offers(&t, P0, &[a], &[p, o]);
            lives(&t, &[18, 20]);
            assert!(
                refused(&mut t, P0, s, "copy target", &[ob(a)]),
                "once each turn"
            );
            t.resolve_all();
            lives(&t, &[18, 19]);
            hands(&t, &[0, 0]);
            next_turn(&mut t);
            t.resolve_all();
            hands(&t, &[2, 1]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scientist Supreme of A.I.M.");
            let bauble = t.battlefield(P0, "Mishra's Bauble");
            p1_turn(&mut t);
            let a = act(&mut t, P0, bauble, "look", &[pl(P1)])
                .expect("activating")
                .expect("on the stack");
            assert!(
                refused(&mut t, P0, s, "copy target", &[ob(a)]),
                "only during your turn"
            );
            // "You may choose new targets for the copy": Rod of Ruin's 1 damage aimed at
            // P1, the copy's at P2.
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Scientist Supreme of A.I.M.");
            let rod = t.battlefield(P0, "Rod of Ruin");
            t.lands(P0, "Wastes", 3);
            let a = act(&mut t, P0, rod, "damage", &[pl(P1)])
                .expect("activating")
                .expect("on the stack");
            act(&mut t, P0, s, "copy target", &[ob(a)]).expect("activating");
            // (As the copy is made: new targets, P2.)
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P2)]);
            t.resolve_all();
            lives(&t, &[18, 19, 19]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_proliferate() {
    cr!("602.2", "701.34a");
    let rows: &[Row] = &[
        ("Copper Longlegs", || {
            // "{1}{G}, Sacrifice ~: Proliferate."
            ruling!(
                "Copper Longlegs",
                "To proliferate, you can choose any permanent that has a counter, including ones controlled by opponents."
            );
            ruling!(
                "Copper Longlegs",
                "You don't have to choose every permanent or player that has a counter"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Copper Longlegs");
            pay(&mut t, P0, "1G");
            let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
            let theirs = with_p1p1(&mut t, P1, "Grizzly Bears", 2);
            let bare = t.battlefield(P0, "Hill Giant");
            set_poison(&mut t, P1, 1);
            choose(&mut t, P0, &[mine, theirs]);
            act(&mut t, P0, s, "proliferate", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[mine, theirs], &[bare, s]);
            assert_eq!(t.counters(mine, "+1/+1"), 2);
            assert_eq!(
                t.counters(theirs, "+1/+1"),
                3,
                "an opponent's permanent may be chosen"
            );
            assert_eq!(t.g.player(P1).counter("poison"), 1, "not chosen");
        }),
        ("Filigree Vector", || {
            // "{1}, {T}, Sacrifice another artifact: Proliferate."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Filigree Vector");
            pay(&mut t, P0, "1");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs_a = t.battlefield(P1, "Mind Stone");
            let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
            set_poison(&mut t, P1, 1);
            assert!(
                refused(&mut t, P0, s, "proliferate", &[]),
                "no other artifact"
            );
            let stone = t.battlefield(P0, "Mind Stone");
            choose(&mut t, P0, &[stone]);
            t.answer_choose(P0, &[ob(mine), pl(P1)]);
            act(&mut t, P0, s, "proliferate", &[]).expect("activating");
            chose_among(&t, stone, &[stone], &[s, bears, theirs_a]);
            t.resolve_all();
            assert_eq!(t.counters(mine, "+1/+1"), 2);
            assert_eq!(
                t.g.player(P1).counter("poison"),
                2,
                "a player may be chosen"
            );
        }),
        ("High Perfect Morcant", || {
            // "Tap three untapped Elves you control: Proliferate. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "High Perfect Morcant");
            let e1 = t.battlefield(P0, "Llanowar Elves");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Llanowar Elves");
            let mine = with_p1p1(&mut t, P0, "Hill Giant", 1);
            assert!(refused(&mut t, P0, s, "proliferate", &[]), "two Elves");
            let e2 = t.battlefield(P0, "Llanowar Elves");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "proliferate", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[s, e1, e2]);
            choose(&mut t, P0, &[mine]);
            act(&mut t, P0, s, "proliferate", &[]).expect("activating");
            chose_among(&t, e1, &[s, e1, e2], &[bears, theirs]);
            t.resolve_all();
            assert_eq!(t.counters(mine, "+1/+1"), 2);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_lifelink_and_life_pumps() {
    cr!("602.2", "611.2a");
    let rows: &[Row] = &[
        ("The Destined White Mage", || {
            // "{W}, {T}: Another target creature you control gains lifelink until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Destined White Mage");
            pay(&mut t, P0, "W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            pump_target(
                &mut t,
                P0,
                s,
                "lifelink",
                b,
                &[s, theirs],
                (0, 0),
                &[K::Lifelink],
            );
        }),
        ("Bre of Clan Stoutarm", || {
            // "{1}{W}, {T}: Another target creature you control gains flying and lifelink
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bre of Clan Stoutarm");
            pay(&mut t, P0, "1W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            pump_target(
                &mut t,
                P0,
                s,
                "lifelink",
                b,
                &[s, theirs],
                (0, 0),
                &[K::Flying, K::Lifelink],
            );
        }),
        ("Sydri, Galvanic Genius", || {
            // "{W}{B}: Target artifact creature gains deathtouch and lifelink until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sydri, Galvanic Genius");
            pay(&mut t, P0, "WB");
            let a = t.battlefield(P1, "Ornithopter");
            let c = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            pump_target(
                &mut t,
                P0,
                s,
                "deathtouch",
                a,
                &[c, stone],
                (0, 0),
                &[K::Deathtouch, K::Lifelink],
            );
        }),
        ("Attended Healer", || {
            // "{2}{W}: Another target Cleric gains lifelink until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Attended Healer");
            pay(&mut t, P0, "2W");
            let cleric = t.battlefield(P1, "Niambi, Esteemed Speaker");
            let b = t.battlefield(P0, "Grizzly Bears");
            pump_target(
                &mut t,
                P0,
                s,
                "lifelink",
                cleric,
                &[s, b],
                (0, 0),
                &[K::Lifelink],
            );
        }),
        ("Alabaster Mage", || {
            // "{1}{W}: Target creature you control gains lifelink until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Alabaster Mage");
            pay(&mut t, P0, "1W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            pump_target(
                &mut t,
                P0,
                s,
                "lifelink",
                b,
                &[theirs],
                (0, 0),
                &[K::Lifelink],
            );
        }),
        ("Glorifier of Dusk", || {
            // "Pay 2 life: ~ gains vigilance until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glorifier of Dusk");
            pump_self(&mut t, s, "vigilance", (0, 0), &[K::Vigilance]);
            lives(&t, &[18, 20]);
        }),
        ("Resplendent Angel", || {
            // "{3}{W}{W}{W}: Until end of turn, ~ gets +2/+2 and gains lifelink."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Resplendent Angel");
            pay(&mut t, P0, "3WWW");
            pump_self(&mut t, s, "lifelink", (2, 2), &[K::Lifelink]);
        }),
        ("Saradoc, Master of Buckland", || {
            // "Tap two other untapped Halflings you control: ~ gets +2/+0 and gains
            // lifelink until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Saradoc, Master of Buckland");
            let h1 = token(&mut t, P0, "Halfling");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = token(&mut t, P1, "Halfling");
            assert!(
                refused(&mut t, P0, s, "lifelink", &[]),
                "one other Halfling"
            );
            let h2 = token(&mut t, P0, "Halfling");
            choose(&mut t, P0, &[h1, h2]);
            pump_self_and(&mut t, s, "lifelink", (2, 0), &[K::Lifelink], |_, _| {});
            // (The Halflings untapped in the untap step pump_self_and moved to.)
            let c = choice_offering(&t, h1);
            assert!(c.contains(&ob(h2)) && !c.contains(&ob(bears)) && !c.contains(&ob(theirs)));
            assert!(!c.contains(&ob(s)), "other");
        }),
        ("The Wind Crystal", || {
            // "{4}{W}{W}, {T}: Creatures you control gain flying and lifelink until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Wind Crystal");
            pay(&mut t, P0, "4WW");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "lifelink",
                &[],
                &[K::Flying, K::Lifelink],
                &[(b, (0, 0))],
                &[theirs],
            );
        }),
        ("Sauron, the Lidless Eye", || {
            // "{1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each opponent
            // loses 2 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Sauron, the Lidless Eye");
            pay(&mut t, P0, "1BR");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "+2/+0",
                &[],
                &[],
                &[(s, (2, 0)), (b, (2, 0))],
                &[theirs],
            );
            lives(&t, &[20, 18, 18]);
        }),
        ("Putrid Leech", || {
            // "Pay 2 life: ~ gets +2/+2 until end of turn. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Putrid Leech");
            act(&mut t, P0, s, "+2/+2", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 4));
            lives(&t, &[18, 20]);
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "once each turn");
            lives(&t, &[18, 20]);
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 2));
        }),
        ("Cutthroat Contender", || {
            // "Pay 1 life: ~ gets +1/+0 until end of turn. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cutthroat Contender");
            let before = t.pt(s);
            act(&mut t, P0, s, "+1/+0", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(t.pt(s), (before.0 + 1, before.1));
            lives(&t, &[19, 20]);
            assert!(refused(&mut t, P0, s, "+1/+0", &[]), "once each turn");
            next_turn(&mut t);
            assert_eq!(t.pt(s), before);
        }),
        ("Sewer Rats", || {
            // "{B}, Pay 1 life: ~ gets +1/+0 until end of turn. Activate no more than three
            // times each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sewer Rats");
            pay(&mut t, P0, "BBBB");
            for _ in 0..3 {
                act(&mut t, P0, s, "+1/+0", &[]).expect("activating");
                t.resolve_all();
            }
            assert_eq!(t.pt(s), (4, 1));
            lives(&t, &[17, 20]);
            assert!(refused(&mut t, P0, s, "+1/+0", &[]), "a fourth time");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (1, 1));
        }),
        ("Soul Kiss", || {
            // "{B}, Pay 1 life: Enchanted creature gets +2/+2 until end of turn. Activate no
            // more than three times each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soul Kiss");
            let b = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            attach(&mut t, s, b);
            pay(&mut t, P0, "BBBB");
            for _ in 0..3 {
                act(&mut t, P0, s, "+2/+2", &[]).expect("activating");
                t.resolve_all();
            }
            assert_eq!(t.pt(b), (8, 8));
            assert_eq!(t.pt(other), (3, 3));
            lives(&t, &[17, 20]);
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "a fourth time");
            next_turn(&mut t);
            assert_eq!(t.pt(b), (2, 2));
        }),
        ("Crowd of True Believers", || {
            // "{T}: Target creature you control that's attacking alone gets +1/+0 until end
            // of turn. You gain 1 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crowd of True Believers");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            attacking(&mut t, &[a, b]);
            assert!(refused(&mut t, P0, s, "alone", &[ob(a)]), "not alone");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crowd of True Believers");
            let a = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            attacking(&mut t, &[a]);
            pump_target_and(
                &mut t,
                P0,
                s,
                "alone",
                a,
                &[idle, s],
                (1, 0),
                &[],
                |t, _| lives(t, &[21, 20]),
            );
        }),
    ];
    run_rows(rows);
}
