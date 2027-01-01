//! More situations that XMage's own tests led to (docs/xmage-tests/README.md) and in which this
//! engine was wrong, played on our own from the rules, the Oracle texts and the rulings.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn krovikan_vampire_returns_every_card_of_a_merged_or_melded_creature() {
    cr!("713.8c", "731.3", "731.3c");
    // Krovikan Vampire: "At the beginning of each end step, if a creature dealt damage by this
    // creature this turn died, put that card onto the battlefield under your control. Sacrifice
    // it when you lose control of this creature."
    for (names, melded) in [
        (["Hanweir Garrison", "Hanweir Battlements"], true),
        (["Gemrazer", "Grizzly Bears"], false),
    ] {
        for gone in [None, Some(0), Some(1)] {
            let mut t = TestGame::new(2);
            t.advance_to(P0, Step::PrecombatMain);
            let vampire = t.battlefield(P0, "Krovikan Vampire");
            let creature = if melded {
                let [a, b] = names.map(|n| t.exile(P1, n));
                let whole = card("Hanweir, the Writhing Township");
                merge::meld(&mut t.g, a, b, whole, P1).expect("meld")
            } else {
                let under = t.battlefield(P1, names[1]);
                let over = t.hand(P1, names[0]);
                merge::merge(&mut t.g, over, under, true);
                under
            };
            t.g.recompute();
            t.g.deal_damage(vampire, Entity::Object(creature), 1, false);
            t.settle();
            t.g.destroy(creature, None);
            t.settle();
            // One of the cards leaves the graveyard before the end step: it's lost track of.
            if let Some(i) = gone {
                let c = t.g.find_in_zone(Zone::Graveyard(P1), names[i])[0];
                t.g.move_object(c, Zone::Exile, events::MoveCause::Effect, None);
            }
            t.advance_to(P0, Step::End);
            t.resolve_all();
            for (i, n) in names.iter().enumerate() {
                let back = t.named_on_battlefield(n);
                assert_eq!(back.len(), usize::from(gone != Some(i)), "{n} {gone:?}");
                assert!(back.iter().all(|o| t.obj_now(*o).controller == P0));
            }
            t.g.destroy(vampire, None);
            t.resolve_all();
            for (i, n) in names.iter().enumerate() {
                assert!(t.named_on_battlefield(n).is_empty(), "{n}");
                assert_eq!(t.in_graveyard(P1, n), gone != Some(i), "{n}");
            }
        }
    }
}

/// What comes back of a merged creature that died is each of its cards that's still where it was
/// put then: not a token, nor a commander its owner has put into the command zone since. Leyline
/// of the Void ("If a card would be put into an opponent's graveyard from anywhere, exile it
/// instead.") exiles the card beneath a token that dies, which is found there, and all of a
/// creature that isn't a token, which doesn't die.
#[test]
fn krovikan_vampire_returns_only_the_cards_of_a_merged_creature_that_died() {
    cr!("111.7", "614.6", "700.4", "731.3c", "731.3e", "903.9a");
    for (bears, leyline) in [
        ("token", false),
        ("token", true),
        ("card", true),
        ("commander", false),
    ] {
        for gemrazer_on_top in [true, false] {
            let mut t = TestGame::with_config(
                2,
                game::GameConfig {
                    variant: game::Variant::Commander,
                    ..Default::default()
                },
            );
            t.advance_to(P0, Step::PrecombatMain);
            let vampire = t.battlefield(P0, "Krovikan Vampire");
            let mut creature = t.battlefield(P1, "Grizzly Bears");
            if bears == "token" {
                let before = t.g.battlefield.clone();
                let copy = ability::Effect::CreateTokenCopy {
                    of: ability::Sel::This,
                    count: ability::Value::c(1),
                    controller: ability::PlayerRef::You,
                    tapped: false,
                    attacking: false,
                    mods: vec![],
                };
                t.g.exec(&copy, &mut eval::Ctx::new(Some(creature), P1));
                t.g.move_object(creature, Zone::Exile, events::MoveCause::Effect, None);
                let new = |o: &&ObjectId| !before.contains(o);
                creature = *t.g.battlefield.iter().find(new).expect("a token");
            }
            t.g.objects[creature.0 as usize].is_commander = bears == "commander";
            if leyline {
                t.battlefield(P0, "Leyline of the Void");
            }
            let gemrazer = t.hand(P1, "Gemrazer");
            merge::merge(&mut t.g, gemrazer, creature, gemrazer_on_top);
            t.g.recompute();
            let is_token = t.obj_now(creature).is_token();
            assert_eq!(is_token, bears == "token" && !gemrazer_on_top);
            t.g.deal_damage(vampire, Entity::Object(creature), 1, false);
            t.settle();
            t.answer_yes(P1, true);
            t.g.destroy(creature, None);
            t.settle();
            t.advance_to(P0, Step::End);
            t.resolve_all();
            let died = !leyline || is_token;
            let back = ["Gemrazer", "Grizzly Bears"].map(|n| t.named_on_battlefield(n).len());
            let case = format!("{bears} {leyline} {gemrazer_on_top}");
            assert_eq!(back, [usize::from(died), 0], "{case}: {}", t.dump_log());
            let commanders = t.g.find_in_zone(Zone::Command, "Grizzly Bears").len();
            assert_eq!(commanders, usize::from(bears == "commander"), "{case}");
        }
    }
}

#[test]
fn alpine_moon_and_urborg_change_urborgs_types_in_timestamp_order() {
    cr!("613.1d", "613.1f", "613.7a", "613.8a");
    // Alpine Moon: "Lands your opponents control with the chosen name lose all land types and
    // abilities, and they gain ..." Urborg, Tomb of Yawgmoth: "Each land is a Swamp in addition
    // to its other land types." Both change types in layer 4, and neither depends on the other:
    // Urborg loses its abilities only in layer 6. So the one that came later applies last, as
    // judges wrote when Alpine Moon was new (July 20, 2018,
    // https://blogs.magicjudges.org/ftw/2018/07/20/m19-new-set-digest/).
    for moon_first in [true, false] {
        let mut t = TestGame::new(2);
        let named = decision::Answer::Text("Urborg, Tomb of Yawgmoth".into());
        t.answer(P0, DecisionKind::Name, named);
        let urborg = if moon_first {
            t.enter(P0, "Alpine Moon");
            t.enter(P1, "Urborg, Tomb of Yawgmoth")
        } else {
            let urborg = t.enter(P1, "Urborg, Tomb of Yawgmoth");
            t.enter(P0, "Alpine Moon");
            urborg
        };
        let island = t.battlefield(P1, "Island");
        t.settle();
        let swamp = |id| t.obj_now(id).chars.has_subtype("Swamp");
        assert_eq!(swamp(urborg), moon_first);
        assert!(swamp(island), "other lands are Swamps in either order");
        let own = &t.obj_now(urborg).chars.abilities;
        assert!(own.iter().all(|a| !a.text.contains("Each land is")));
        assert!(own.iter().any(|a| a.text.contains("any color")));
    }
}
