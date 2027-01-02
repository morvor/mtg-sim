//! verified-gap-2 (chunk E): activated abilities that return cards from a graveyard to the
//! battlefield (target cards, all cards of a kind, the ability's own card from the
//! graveyard) or put a card from a hand onto the battlefield. Each row checks the card is on
//! the battlefield under the right player's control, tapped where the text says so (a new
//! object, CR 400.7), the decoys of each filter (another kind of card, P1's card for "your
//! graveyard", a card put into the graveyard another way for "from the battlefield this
//! turn") left where they were, "you may" declinable, and each cost and activation
//! restriction.

use super::vg2e_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Whether `p` was asked a yes/no question ("you may").
fn may_asked(t: &TestGame, p: PlayerId) -> bool {
    t.offered()
        .iter()
        .any(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
}

/// Asserts the card `id` (followed through its zone change) is on the battlefield under
/// `p`'s control, tapped or not.
fn on_bf(t: &TestGame, id: ObjectId, p: PlayerId, tapped: bool) {
    let name = t.obj_now(id).chars.name.to_string();
    assert_eq!(t.zone(id), Zone::Battlefield, "{name} on the battlefield");
    assert_eq!(t.obj_now(id).controller, p, "{name} under {p:?}'s control");
    assert_eq!(t.obj_now(id).tapped, tapped, "{name} tapped: {tapped}");
}

/// `p` activates `src`'s ability containing `text` targeting `target` (a card in a
/// graveyard); the choice offered it and `also`, none of `decoys`; it resolves; the
/// decoys stayed where they were.
fn reanimates(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    let before = zones(t, decoys);
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    stayed(t, &before);
}

#[test]
fn vg2e_return_target_from_graveyard_to_battlefield() {
    cr!("602.2", "115.1c", "400.7", "110.2", "506.8a", "506.8g");
    let rows: &[Row] = &[
        ("Loyal Retainers", || {
            // "Sacrifice this creature: Return target legendary creature card from your
            // graveyard to the battlefield. Activate only during your turn, before attackers
            // are declared." A nonlegendary creature card, a legendary noncreature card and
            // P1's legendary creature card aren't offered; refused on P1's turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Loyal Retainers");
            let c = t.graveyard(P0, "Isamaru, Hound of Konda");
            let other = t.graveyard(P0, "Hill Giant");
            let land = t.graveyard(P0, "Eiganjo Castle");
            let theirs = t.graveyard(P1, "Konda, Lord of Eiganjo");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "legendary creature card", &[ob(c)]),
                "P1's turn"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            reanimates(
                &mut t,
                P0,
                s,
                "legendary creature card",
                c,
                &[],
                &[other, land, theirs],
            );
            on_bf(&t, c, P0, false);
            assert!(t.in_graveyard(P0, "Loyal Retainers"), "sacrificed");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Loyal Retainers");
            let c = t.graveyard(P0, "Isamaru, Hound of Konda");
            let b = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[b]);
            assert!(
                refused(&mut t, P0, s, "legendary", &[ob(c)]),
                "attackers declared"
            );
        }),
        ("Othelm, Sigardian Outcast", || {
            // "{2}, {T}: Choose target creature card in your graveyard that was put there from
            // the battlefield this turn. Return it to the battlefield tapped." A creature card
            // milled this turn, one put there earlier (not this turn), a noncreature card put
            // there from the battlefield this turn and P1's creature that died this turn
            // aren't offered. The next turn the card no longer qualifies.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Othelm, Sigardian Outcast");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let earlier = t.graveyard(P0, "Craw Wurm");
            stack(&mut t, P0, &["Savannah Lions"]);
            let milled = t.g.mill(P0, 1)[0];
            let stone = t.battlefield(P0, "Mind Stone");
            assert!(destroy(&mut t, stone, false));
            let stone_card = t.g.player(P0).graveyard.last().copied().unwrap();
            assert!(destroy(&mut t, b, false) && destroy(&mut t, theirs, false));
            let card = t.g.player(P0).graveyard.last().copied().unwrap();
            let tc = t.g.player(P1).graveyard.last().copied().unwrap();
            reanimates(
                &mut t,
                P0,
                s,
                "put there from the battlefield",
                card,
                &[],
                &[milled, earlier, stone_card, tc],
            );
            on_bf(&t, card, P0, true);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Othelm, Sigardian Outcast");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            destroy(&mut t, b, false);
            let card = t.g.player(P0).graveyard.last().copied().unwrap();
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "put there from the battlefield", &[ob(card)]),
                "not this turn"
            );
        }),
        ("Journey to Eternity // Atzal, Cave of Eternity", || {
            // Atzal: "{3}{B}{G}, {T}: Return target creature card from your graveyard to the
            // battlefield."
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Journey to Eternity // Atzal, Cave of Eternity");
            pay(&mut t, P0, "3BG");
            let c = t.graveyard(P0, "Hill Giant");
            let other = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            reanimates(
                &mut t,
                P0,
                s,
                "creature card from your graveyard",
                c,
                &[],
                &[other, theirs],
            );
            on_bf(&t, c, P0, false);
        }),
        ("Gravewaker", || {
            // "{5}{B}{B}: Return target creature card from your graveyard to the battlefield
            // tapped." It can't return itself from the graveyard.
            ruling!(
                "Gravewaker",
                "It can\u{2019}t return itself from your graveyard."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gravewaker");
            pay(&mut t, P0, "5BB");
            let c = t.graveyard(P0, "Hill Giant");
            let other = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            reanimates(&mut t, P0, s, "creature card", c, &[], &[other, theirs]);
            on_bf(&t, c, P0, true);
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Gravewaker");
            pay(&mut t, P0, "5BB");
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(s)]),
                "from the graveyard"
            );
        }),
        ("Seedship Broodtender", || {
            // "{3}{B}{G}, Sacrifice this creature: Return target creature or Spacecraft card
            // from your graveyard to the battlefield. Activate only as a sorcery." Each half;
            // an artifact that's neither isn't offered.
            for spacecraft in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Seedship Broodtender");
                pay(&mut t, P0, "3BG");
                let c = t.graveyard(P0, "Hill Giant");
                let ship = t.graveyard(P0, "Squadron Carrier");
                let other = t.graveyard(P0, "Mind Stone");
                let theirs = t.graveyard(P1, "Grizzly Bears");
                t.set_step(P1, Step::PrecombatMain);
                assert!(
                    refused(&mut t, P0, s, "spacecraft", &[ob(c)]),
                    "only as a sorcery"
                );
                t.set_step(P0, Step::PrecombatMain);
                let (tg, also) = if spacecraft { (ship, c) } else { (c, ship) };
                reanimates(&mut t, P0, s, "spacecraft", tg, &[also], &[other, theirs]);
                on_bf(&t, tg, P0, false);
            }
        }),
        ("Broodheart Engine", || {
            // "{2}{B}{G}, {T}, Sacrifice this artifact: Return target creature or Vehicle card
            // from your graveyard to the battlefield. Activate only as a sorcery." Each half;
            // an artifact that's neither isn't offered.
            for vehicle in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Broodheart Engine");
                pay(&mut t, P0, "2BG");
                let c = t.graveyard(P0, "Hill Giant");
                let v = t.graveyard(P0, "Capenna Express");
                let other = t.graveyard(P0, "Mind Stone");
                let theirs = t.graveyard(P1, "Grizzly Bears");
                t.set_step(P1, Step::PrecombatMain);
                assert!(
                    refused(&mut t, P0, s, "vehicle card", &[ob(c)]),
                    "only as a sorcery"
                );
                t.set_step(P0, Step::PrecombatMain);
                let (tg, also) = if vehicle { (v, c) } else { (c, v) };
                reanimates(&mut t, P0, s, "vehicle card", tg, &[also], &[other, theirs]);
                on_bf(&t, tg, P0, false);
                assert!(t.in_graveyard(P0, "Broodheart Engine"), "sacrificed");
            }
        }),
        ("Lord Windgrace", || {
            // "−3: Return up to two target land cards from your graveyard to the
            // battlefield." Two, or none; a nonland card and P1's land card aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lord Windgrace");
            let l1 = t.graveyard(P0, "Forest");
            let l2 = t.graveyard(P0, "Island");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Swamp");
            t.answer_targets(P0, &[ob(l1), ob(l2)]);
            act(&mut t, P0, s, "up to two target land cards", &[]).unwrap();
            let (c, min, max) = target_asks(&t, P0).pop().unwrap();
            assert!(c.contains(&ob(l1)) && c.contains(&ob(l2)));
            assert!(!c.contains(&ob(other)) && !c.contains(&ob(theirs)));
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            on_bf(&t, l1, P0, false);
            on_bf(&t, l2, P0, false);
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert_eq!(t.counters(s, "loyalty"), 2, "5 − 3");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_return_self_or_all_from_graveyard() {
    cr!("602.2", "113.6m", "400.7", "110.2");
    let rows: &[Row] = &[
        ("Aftermath Analyst", || {
            // "{3}{G}, Sacrifice this creature: Return all land cards from your graveyard to
            // the battlefield tapped." Not the nonland card, not P1's land card.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aftermath Analyst");
            pay(&mut t, P0, "3G");
            let l1 = t.graveyard(P0, "Forest");
            let l2 = t.graveyard(P0, "Eiganjo Castle");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Swamp");
            run(&mut t, P0, s, "all land cards", &[]);
            on_bf(&t, l1, P0, true);
            on_bf(&t, l2, P0, true);
            assert_eq!(t.zone(other), Zone::Graveyard(P0));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert!(t.in_graveyard(P0, "Aftermath Analyst"), "sacrificed");
        }),
        ("Knights' Charge", || {
            // "{6}{W}{B}, Sacrifice this enchantment: Return all Knight creature cards from
            // your graveyard to the battlefield." Not a non-Knight, not P1's Knight.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Knights' Charge");
            pay(&mut t, P0, "6WB");
            let k1 = t.graveyard(P0, "Order of the Sacred Torch");
            let k2 = t.graveyard(P0, "Kjeldoran Knight");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Stromgald Cabal");
            run(&mut t, P0, s, "all knight creature cards", &[]);
            on_bf(&t, k1, P0, false);
            on_bf(&t, k2, P0, false);
            assert_eq!(t.zone(other), Zone::Graveyard(P0));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
        }),
        ("Falkenrath Forebear", || {
            // "{B}, Sacrifice two Blood tokens: Return this card from your graveyard to the
            // battlefield." One Blood and a Food can't pay; it works only from the graveyard.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Falkenrath Forebear");
            pay(&mut t, P0, "B");
            let b1 = predef(&mut t, P0, "Blood");
            let food = predef(&mut t, P0, "Food");
            assert!(refused(&mut t, P0, s, "two blood tokens", &[]), "one Blood");
            let b2 = predef(&mut t, P0, "Blood");
            run(&mut t, P0, s, "two blood tokens", &[]);
            on_bf(&t, s, P0, false);
            token_gone(&t, b1);
            token_gone(&t, b2);
            assert!(t.on_battlefield(food));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Falkenrath Forebear");
            pay(&mut t, P0, "B");
            predef(&mut t, P0, "Blood");
            predef(&mut t, P0, "Blood");
            assert!(
                refused(&mut t, P0, s, "two blood tokens", &[]),
                "not on the battlefield"
            );
        }),
        ("Haunt of the Dead Marshes", || {
            // "{2}{B}: Return this card from your graveyard to the battlefield tapped.
            // Activate only if you control a legendary creature." A legendary land and P1's
            // legendary creature don't count.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Haunt of the Dead Marshes");
            pay(&mut t, P0, "2B");
            t.battlefield(P0, "Eiganjo Castle");
            t.battlefield(P1, "Isamaru, Hound of Konda");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "no legendary creature"
            );
            t.battlefield(P0, "Konda, Lord of Eiganjo");
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            on_bf(&t, s, P0, true);
        }),
        ("Sandman, Shifting Scoundrel", || {
            // "{3}{G}{G}: Return this card and target land card from your graveyard to the
            // battlefield tapped." Both tapped; a nonland card and P1's land card aren't
            // offered.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Sandman, Shifting Scoundrel");
            pay(&mut t, P0, "3GG");
            let l = t.graveyard(P0, "Forest");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Swamp");
            reanimates(&mut t, P0, s, "target land card", l, &[], &[other, theirs]);
            on_bf(&t, s, P0, true);
            on_bf(&t, l, P0, true);
        }),
        ("Feasting Troll King", || {
            // "Sacrifice three Foods: Return this card from your graveyard to the
            // battlefield. Activate only during your turn." Two Foods and a Treasure can't
            // pay; refused on P1's turn.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Feasting Troll King");
            let f: Vec<ObjectId> = (0..2).map(|_| predef(&mut t, P0, "Food")).collect();
            let tr = predef(&mut t, P0, "Treasure");
            assert!(refused(&mut t, P0, s, "three foods", &[]), "two Foods");
            let f3 = predef(&mut t, P0, "Food");
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "three foods", &[]), "P1's turn");
            t.set_step(P0, Step::PrecombatMain);
            run(&mut t, P0, s, "three foods", &[]);
            on_bf(&t, s, P0, false);
            for id in f.iter().chain([&f3]) {
                token_gone(&t, *id);
            }
            assert!(t.on_battlefield(tr));
        }),
        ("Nim Devourer", || {
            // "{B}{B}: Return this card from your graveyard to the battlefield, then sacrifice
            // a creature. Activate only during your upkeep." Refused in the main phase and in
            // P1's upkeep; in P0's upkeep it returns, then P0 sacrifices a creature (the
            // Bears, chosen).
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Nim Devourer");
            pay(&mut t, P0, "BB");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "main phase"
            );
            t.set_step(P1, Step::Upkeep);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P1's upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            choose(&mut t, P0, &[b]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            on_bf(&t, s, P0, false);
            assert!(
                t.in_graveyard(P0, "Grizzly Bears"),
                "then sacrificed a creature"
            );
        }),
        ("Sephiroth, Fallen Hero", || {
            // "The Reunion — {3}, Sacrifice a modified creature: Return this card from your
            // graveyard to the battlefield tapped." A creature with a counter is modified; an
            // unmodified one and one enchanted by P1's Aura aren't, nor is a noncreature with a
            // counter.
            ruling!(
                "Sephiroth, Fallen Hero",
                "An Aura controlled by another player does not cause a creature you control to be modified."
            );
            ruling!(
                "Sephiroth, Fallen Hero",
                "A creature with a counter on it is considered modified no matter what kind of counter it is"
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Sephiroth, Fallen Hero");
            pay(&mut t, P0, "3");
            let plain = t.battlefield(P0, "Hill Giant");
            let aura_d = t.battlefield(P0, "Craw Wurm");
            let aura = t.battlefield(P1, "Holy Strength");
            attach(&mut t, aura, aura_d);
            let art = with_counters(&mut t, P0, "Mind Stone", "charge", 1);
            assert!(
                refused(&mut t, P0, s, "modified creature", &[]),
                "no modified creature"
            );
            let m = with_counters(&mut t, P0, "Grizzly Bears", "-1/-1", 1);
            choose(&mut t, P0, &[m]);
            run(&mut t, P0, s, "modified creature", &[]);
            chose_among_moved(&t, m, &[m], &[plain, aura_d, art]);
            on_bf(&t, s, P0, true);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_put_from_hand_onto_battlefield() {
    cr!("602.2", "110.2", "506.8a", "506.8g");
    let rows: &[Row] = &[
        ("Sorin, Imperious Bloodlord", || {
            // "−3: You may put a Vampire creature card from your hand onto the battlefield." A
            // non-Vampire isn't offered; it may be declined.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sorin, Imperious Bloodlord");
            let v = t.hand(P0, "Vampire Nighthawk");
            let other = t.hand(P0, "Hill Giant");
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[v]);
            run(&mut t, P0, s, "vampire creature card", &[]);
            on_bf(&t, v, P0, false);
            chose_among(&t, v, &[v], &[other]);
            assert!(may_asked(&t, P0), "may");
            assert_eq!(t.counters(s, "loyalty"), 1);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sorin, Imperious Bloodlord");
            let v = t.hand(P0, "Vampire Nighthawk");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "vampire creature card", &[]);
            assert_eq!(t.zone(v), Zone::Hand(P0), "declined");
        }),
        ("Akul the Unrepentant", || {
            // "Sacrifice three other creatures: You may put a creature card from your hand
            // onto the battlefield. Activate only as a sorcery and only once each turn." Akul
            // itself and a noncreature can't be among the three; the land card in hand isn't
            // offered to put; once this turn, again next turn (and the "may" declined).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Akul the Unrepentant");
            let f: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
            let stone = t.battlefield(P0, "Mind Stone");
            let c = t.hand(P0, "Craw Wurm");
            let land = t.hand(P0, "Forest");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "sacrifice three", &[]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            choose(&mut t, P0, &f[..3]);
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "sacrifice three", &[]);
            chose_among(&t, f[0], &f, &[s, stone]);
            on_bf(&t, c, P0, false);
            chose_among_moved(&t, c, &[c], &[land]);
            assert_eq!(t.zone(land), Zone::Hand(P0));
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "sacrifice three", &[]),
                "once each turn"
            );
            p0_next_main(&mut t);
            let c2 = t.hand(P0, "Hill Giant");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "sacrifice three", &[]);
            assert_eq!(t.zone(c2), Zone::Hand(P0), "next turn; declined");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Akul the Unrepentant");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "sacrifice three", &[]), "two others");
        }),
        ("Didgeridoo", || {
            // "{3}: You may put a Minotaur permanent card from your hand onto the
            // battlefield." Optional: declined, the card stays.
            ruling!(
                "Didgeridoo",
                "Putting the card onto the battlefield is optional."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Didgeridoo");
            pay(&mut t, P0, "6");
            let m = t.hand(P0, "Hurloon Minotaur");
            let other = t.hand(P0, "Hill Giant");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "minotaur permanent card", &[]);
            assert_eq!(t.zone(m), Zone::Hand(P0), "declined");
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[m]);
            run(&mut t, P0, s, "minotaur permanent card", &[]);
            on_bf(&t, m, P0, false);
            chose_among(&t, m, &[m], &[other]);
        }),
        ("Krosan Wayfarer", || {
            // "Sacrifice this creature: You may put a land card from your hand onto the
            // battlefield." Optional.
            ruling!(
                "Krosan Wayfarer",
                "Putting the card onto the battlefield is optional."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krosan Wayfarer");
            let l = t.hand(P0, "Forest");
            let other = t.hand(P0, "Hill Giant");
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[l]);
            run(&mut t, P0, s, "land card", &[]);
            on_bf(&t, l, P0, false);
            chose_among(&t, l, &[l], &[other]);
            assert!(t.in_graveyard(P0, "Krosan Wayfarer"), "sacrificed");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krosan Wayfarer");
            let l = t.hand(P0, "Forest");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "land card", &[]);
            assert_eq!(t.zone(l), Zone::Hand(P0), "declined");
        }),
        ("Skyshroud Ranger", || {
            // "{T}: You may put a land card from your hand onto the battlefield. Activate
            // only as a sorcery." Optional; refused on P1's turn.
            ruling!(
                "Skyshroud Ranger",
                "Putting the card onto the battlefield is optional."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skyshroud Ranger");
            let l = t.hand(P0, "Forest");
            let other = t.hand(P0, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "land card", &[]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[l]);
            run(&mut t, P0, s, "land card", &[]);
            on_bf(&t, l, P0, false);
            chose_among(&t, l, &[l], &[other]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skyshroud Ranger");
            let l = t.hand(P0, "Forest");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "land card", &[]);
            assert_eq!(t.zone(l), Zone::Hand(P0), "declined");
        }),
        ("Belbe's Portal", || {
            // "As this artifact enters, choose a creature type. {3}, {T}: You may put a
            // creature card of the chosen type from your hand onto the battlefield." Goblin
            // chosen: a Giant and a Goblin noncreature card (a Kindred Goblin enchantment)
            // aren't offered; optional.
            ruling!(
                "Belbe's Portal",
                "Putting the card onto the battlefield is optional."
            );
            let mut t = TestGame::new(2);
            pick_ctype(&mut t, P0, "Goblin");
            let s = t.enter(P0, "Belbe's Portal");
            pay(&mut t, P0, "3");
            let g = t.hand(P0, "Goblin Piker");
            let other = t.hand(P0, "Hill Giant");
            let kindred = t.hand(P0, "Boggart Shenanigans");
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[g]);
            run(&mut t, P0, s, "chosen type", &[]);
            on_bf(&t, g, P0, false);
            chose_among_moved(&t, g, &[g], &[other, kindred]);
            let mut t = TestGame::new(2);
            pick_ctype(&mut t, P0, "Goblin");
            let s = t.enter(P0, "Belbe's Portal");
            pay(&mut t, P0, "3");
            let g = t.hand(P0, "Goblin Piker");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "chosen type", &[]);
            assert_eq!(t.zone(g), Zone::Hand(P0), "declined");
        }),
        ("Norwood Priestess", || {
            // "{T}: You may put a green creature card from your hand onto the battlefield.
            // Activate only during your turn, before attackers are declared." A red creature
            // card and a green noncreature card aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Norwood Priestess");
            let c = t.hand(P0, "Craw Wurm");
            let other = t.hand(P0, "Hill Giant");
            let growth = t.hand(P0, "Giant Growth");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "green creature card", &[]),
                "P1's turn"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "green creature card", &[]);
            on_bf(&t, c, P0, false);
            chose_among_moved(&t, c, &[c], &[other, growth]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Norwood Priestess");
            let c = t.hand(P0, "Craw Wurm");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "green creature card", &[]);
            assert_eq!(t.zone(c), Zone::Hand(P0), "declined");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Norwood Priestess");
            t.hand(P0, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[b]);
            assert!(
                refused(&mut t, P0, s, "green creature card", &[]),
                "attackers declared"
            );
        }),
        ("Mindwrack Liege", || {
            // "{U/R}{U/R}{U/R}{U/R}: You may put a blue or red creature card from your hand
            // onto the battlefield." Each color; a green creature card and a red or blue
            // noncreature card aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mindwrack Liege");
            pay(&mut t, P0, "UURRUURR");
            let blue = t.hand(P0, "Coral Merfolk");
            let red = t.hand(P0, "Hill Giant");
            let green = t.hand(P0, "Craw Wurm");
            let shock = t.hand(P0, "Shock");
            let unsummon = t.hand(P0, "Unsummon");
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[blue]);
            run(&mut t, P0, s, "blue or red creature card", &[]);
            on_bf(&t, blue, P0, false);
            chose_among_moved(&t, blue, &[blue, red], &[green, shock, unsummon]);
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[red]);
            run(&mut t, P0, s, "blue or red creature card", &[]);
            on_bf(&t, red, P0, false);
            assert_eq!(t.zone(green), Zone::Hand(P0));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mindwrack Liege");
            pay(&mut t, P0, "UURR");
            let blue = t.hand(P0, "Coral Merfolk");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "blue or red creature card", &[]);
            assert_eq!(t.zone(blue), Zone::Hand(P0), "declined");
        }),
    ];
    run_rows(rows);
}
