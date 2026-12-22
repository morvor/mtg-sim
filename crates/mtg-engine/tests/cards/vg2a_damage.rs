//! verified-gap-2 (chunk A): activated abilities that deal damage outside combat, one row
//! per real card: amounts fixed, equal to a power (its own, the sacrificed creature's,
//! half of it rounded down, last known information after it was sacrificed), counted
//! ("the number of creatures you control with defender", "half that player's life
//! total"), targets restricted ("target creature with flying", "target planeswalker",
//! "target opponent", "target player or planeswalker", "target creature that was dealt
//! damage this turn"), groups ("each creature", "each player", "each attacking or
//! blocking creature target player controls"), coin flips, and "target creature deals
//! damage to itself". Each row checks who was dealt how much (CR 120.3) and what the
//! target choice offered.

use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Activates `src`'s ability containing `text` targeting `target`; checks the choice
/// offered `target` and none of `not`, and resolves it.
fn hit(t: &mut TestGame, src: ObjectId, text: &str, target: Entity, not: &[Entity]) {
    act(t, P0, src, text, &[target]).expect("activating");
    let c = offered(t, P0);
    assert!(c.contains(&target), "{target:?} offered");
    for n in not {
        assert!(!c.contains(n), "{n:?} not offered");
    }
    t.resolve_all();
}

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn vg2a_damage_by_power() {
    cr!("602.2", "120.3", "115.1", "608.2h", "113.7a", "701.21a");
    let rows: &[Row] = &[
        ("Cinder Shade", || {
            // "{B}: ~ gets +1/+1 until end of turn. / {R}, Sacrifice ~: It deals damage
            // equal to its power to target creature." (its last known power, CR 608.2h)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cinder Shade");
            pay(&mut t, P0, "BBR");
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            t.resolve_all();
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            hit(&mut t, s, "sacrifice", o(w), &[Entity::Player(P1), o(a)]);
            assert!(t.in_graveyard(P0, "Cinder Shade"));
            assert_eq!(marked(&t, w), 3, "power 3");
        }),
        ("Minotaur Illusionist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minotaur Illusionist");
            pay(&mut t, P0, "R");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            hit(&mut t, s, "sacrifice", o(w), &[Entity::Player(P1), o(a)]);
            assert_eq!(marked(&t, w), 3);
        }),
        ("Flame Elemental", || {
            // "{R}, {T}, Sacrifice ~: It deals damage equal to its power to target
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flame Elemental");
            pay(&mut t, P0, "R");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            hit(&mut t, s, "damage", o(w), &[Entity::Player(P1), o(a)]);
            assert!(t.in_graveyard(P0, "Flame Elemental"));
            assert_eq!(marked(&t, w), 3);
        }),
        ("Ghitu Fire-Eater", || {
            // "{T}, Sacrifice ~: It deals damage equal to its power to any target."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ghitu Fire-Eater");
            let w = t.battlefield(P1, "Craw Wurm");
            hit(&mut t, s, "damage", Entity::Player(P1), &[]);
            offers(&t, P0, &[w], &[]);
            assert_eq!(t.life(P1), 18);
        }),
        ("Airdrop Condor", || {
            // "{1}{R}, Sacrifice a Goblin creature: ~ deals damage equal to the sacrificed
            // creature's power to any target."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Airdrop Condor");
            pay(&mut t, P0, "1R");
            t.battlefield(P0, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "damage", &[Entity::Player(P1)]),
                "no Goblin"
            );
            let g = t.battlefield(P0, "Goblin Cavaliers");
            hit(&mut t, s, "damage", Entity::Player(P1), &[]);
            assert!(!t.on_battlefield(g));
            assert_eq!(t.life(P1), 17, "the Goblin's power, 3");
        }),
        ("Freyalise Supplicant", || {
            // "{T}, Sacrifice a red or white creature: ~ deals damage to any target equal to
            // half the sacrificed creature's power, rounded down."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Freyalise Supplicant");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "damage", &[Entity::Player(P1)]),
                "a green creature won't do, nor the opponent's red one"
            );
            let r = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[o(r)]);
            hit(&mut t, s, "damage", Entity::Player(P1), &[]);
            assert!(!t.on_battlefield(r));
            assert_eq!(t.life(P1), 19, "half of 3, rounded down");
            // A white creature will do too.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Freyalise Supplicant");
            let w = t.battlefield(P0, "Dromoka Warrior");
            t.answer_choose(P0, &[o(w)]);
            hit(&mut t, s, "damage", Entity::Player(P1), &[]);
            assert!(!t.on_battlefield(w));
            assert_eq!(t.life(P1), 19, "half of the white 3/1's 3");
        }),
        ("Jagged-Scar Archers", || {
            // "~'s power and toughness are each equal to the number of Elves you control.
            // {T}: ~ deals damage equal to its power to target creature with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jagged-Scar Archers");
            t.battlefield(P0, "Willow Elf");
            t.battlefield(P0, "Willow Elf");
            let a = t.battlefield(P1, "Air Elemental");
            let g = t.battlefield(P1, "Hill Giant");
            hit(&mut t, s, "flying", o(a), &[o(g), Entity::Player(P1)]);
            assert_eq!(marked(&t, a), 3, "three Elves");
        }),
        ("Sif's Spearmaster", || {
            // "{T}: ~ deals damage equal to its power to target opponent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sif's Spearmaster");
            add_counters(&mut t, s, "+1/+1", 2);
            let w = t.battlefield(P1, "Craw Wurm");
            hit(
                &mut t,
                s,
                "opponent",
                Entity::Player(P1),
                &[Entity::Player(P0), o(w)],
            );
            assert_eq!(t.life(P1), 17);
        }),
        ("Kiku, Night's Flower", || {
            // "{2}{B}{B}, {T}: Target creature deals damage to itself equal to its power."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kiku, Night's Flower");
            pay(&mut t, P0, "2BB");
            let h = t.battlefield(P1, "Rotted Hystrix");
            let a = t.battlefield(P1, "Mind Stone");
            hit(&mut t, s, "itself", o(h), &[Entity::Player(P1), o(a)]);
            assert_eq!(marked(&t, h), 3);
            assert_eq!(t.life(P1), 20);
        }),
        ("Bloodfire Infusion", || {
            // "Enchant creature you control / {R}, Sacrifice enchanted creature: ~ deals
            // damage equal to the sacrificed creature's power to each creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodfire Infusion");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P0, "Hill Giant");
            attach(&mut t, s, g);
            let w = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            let h = t.battlefield(P1, "Rotted Hystrix");
            act(&mut t, P0, s, "each creature", &[]).unwrap();
            assert!(!t.on_battlefield(g), "sacrificed");
            t.resolve_all();
            assert_eq!(marked(&t, w), 3);
            assert_eq!(marked(&t, h), 3);
            assert!(!t.on_battlefield(b), "3 damage to the Bears too");
            assert_eq!(t.life(P1), 20);
        }),
        ("Rust Harvester", || {
            // "{2}, {T}, Exile an artifact card from your graveyard: Put a +1/+1 counter on
            // this creature, then it deals damage equal to its power to any target." "It"
            // is the Harvester, not the exiled card.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rust Harvester");
            pay(&mut t, P0, "2");
            t.graveyard(P0, "Darksteel Colossus");
            hit(&mut t, s, "damage", Entity::Player(P1), &[]);
            assert!(t.in_exile("Darksteel Colossus"));
            assert_eq!(t.pt(s), (2, 2));
            assert_eq!(
                t.life(P1),
                18,
                "the Harvester's power, 2 (not the Colossus's 11)"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_damage_fixed_and_counted() {
    cr!("602.2", "120.3", "115.1", "306.8", "705.2", "107.1a");
    let rows: &[Row] = &[
        ("Dizzying Gaze", || {
            // "Enchant creature you control / {R}: Enchanted creature deals 1 damage to
            // target creature with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dizzying Gaze");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, b);
            let d = t.battlefield(P1, "Air Elemental");
            let g = t.battlefield(P1, "Hill Giant");
            hit(&mut t, s, "flying", o(d), &[o(g), Entity::Player(P1)]);
            assert_eq!(marked(&t, d), 1);
        }),
        ("Sparkhunter Masticore", || {
            // "{1}: ~ deals 1 damage to target planeswalker."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sparkhunter Masticore");
            pay(&mut t, P0, "1");
            let pw = t.battlefield(P1, "Garruk, Unleashed");
            let w = t.battlefield(P1, "Craw Wurm");
            hit(
                &mut t,
                s,
                "planeswalker",
                o(pw),
                &[o(w), Entity::Player(P1)],
            );
            assert_eq!(t.counters(pw, "loyalty"), 3);
        }),
        ("Burning Palm Efreet", || {
            // "{1}{R}{R}: ~ deals 2 damage to target creature with flying and that creature
            // loses flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Burning Palm Efreet");
            pay(&mut t, P0, "1RR");
            let a = t.battlefield(P1, "Air Elemental");
            let g = t.battlefield(P1, "Hill Giant");
            hit(&mut t, s, "flying", o(a), &[o(g)]);
            assert_eq!(marked(&t, a), 2);
            assert!(!t.obj_now(a).has_keyword(K::Flying), "loses flying");
            next_turn(&mut t);
            assert!(t.obj_now(a).has_keyword(K::Flying));
        }),
        ("Vent Sentinel", || {
            // "{1}{R}, {T}: ~ deals damage to target player or planeswalker equal to the
            // number of creatures you control with defender."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vent Sentinel");
            pay(&mut t, P0, "1R");
            t.battlefield(P0, "Walking Wall");
            t.battlefield(P1, "Walking Wall");
            t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            hit(
                &mut t,
                s,
                "player or planeswalker",
                Entity::Player(P1),
                &[o(w)],
            );
            assert_eq!(t.life(P1), 18, "two creatures of yours with defender");
        }),
        ("Heartless Hidetsugu", || {
            // "{T}: ~ deals damage to each player equal to half that player's life total,
            // rounded down."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heartless Hidetsugu");
            t.g.players[1].life = 15;
            act(&mut t, P0, s, "half", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.life(P0), 10);
            assert_eq!(t.life(P1), 8, "half of 15 rounded down is 7");
        }),
        ("Goblin Bangchuckers", || {
            // "{T}: Flip a coin. If you win the flip, ~ deals 2 damage to any target. If you
            // lose the flip, ~ deals 2 damage to itself."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Bangchuckers");
            t.g.dice.loaded_coins.extend([true]);
            hit(&mut t, s, "flip", Entity::Player(P1), &[]);
            assert_eq!(t.life(P1), 18, "won: 2 to the target");
            assert_eq!(marked(&t, s), 0);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Bangchuckers");
            t.g.dice.loaded_coins.extend([false]);
            hit(&mut t, s, "flip", Entity::Player(P1), &[]);
            assert_eq!(t.life(P1), 20);
            assert!(!t.on_battlefield(s), "lost: 2 to itself");
        }),
        ("Initiate of Blood // Goka the Unjust", || {
            // "{T}: ~ deals 1 damage to target creature that was dealt damage this turn.
            // When that creature dies this turn, flip ~."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Initiate of Blood");
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let src = t.battlefield(P1, "Grizzly Bears");
            t.g.deal_damage(src, o(g), 2, false);
            t.settle();
            hit(&mut t, s, "dealt damage this turn", o(g), &[o(w)]);
            assert!(!t.on_battlefield(g), "died");
            assert_eq!(t.obj_now(s).chars.name, "Goka the Unjust", "flipped");
        }),
        ("Audacious Reshapers", || {
            // "{T}, Sacrifice an artifact: Reveal cards from the top of your library until
            // you reveal an artifact card. Put that card onto the battlefield and the rest
            // on the bottom of your library in a random order. ~ deals damage to you equal
            // to the number of cards revealed this way."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Audacious Reshapers");
            let a = t.battlefield(P0, "Ornithopter");
            t.library_top(P0, "Mind Stone");
            t.library_top(P0, "Forest");
            t.library_top(P0, "Grizzly Bears");
            act(&mut t, P0, s, "reveal", &[]).unwrap();
            assert!(!t.on_battlefield(a));
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Mind Stone").len(), 1);
            assert_eq!(t.life(P0), 17, "three cards revealed");
            let lib = &t.g.player(P0).library;
            let bottom: Vec<_> = lib[..2]
                .iter()
                .map(|id| t.g.obj(*id).chars.name.to_string())
                .collect();
            assert!(
                bottom.contains(&"Forest".to_string())
                    && bottom.contains(&"Grizzly Bears".to_string())
            );
        }),
        ("Doom Cannon", || {
            // "As ~ enters, choose a creature type. / {3}, {T}, Sacrifice a creature of the
            // chosen type: ~ deals 3 damage to any target."
            let mut t = TestGame::new(2);
            let types = &mtg_engine::types::subtype_lists().creature;
            let goblin = types.iter().position(|x| x == "Goblin").unwrap();
            option(&mut t, P0, goblin);
            let s = t.enter(P0, "Doom Cannon");
            t.resolve_all();
            pay(&mut t, P0, "3");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "damage", &[Entity::Player(P1)]),
                "not a Goblin"
            );
            let g = t.battlefield(P0, "Goblin Hero");
            hit(&mut t, s, "damage", Entity::Player(P1), &[]);
            assert!(!t.on_battlefield(g));
            assert_eq!(t.life(P1), 17);
        }),
        ("Hagi Mob", || {
            // "Boast — {1}{R}: ~ deals 1 damage to any target. (Activate only if this
            // creature attacked this turn and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hagi Mob");
            pay(&mut t, P0, "1R1R");
            let w = t.battlefield(P1, "Craw Wurm");
            assert!(
                refused(&mut t, P0, s, "damage", &[o(w)]),
                "it hasn't attacked"
            );
            attacking(&mut t, &[s]);
            hit(&mut t, s, "damage", o(w), &[]);
            assert_eq!(marked(&t, w), 1);
            assert!(refused(&mut t, P0, s, "damage", &[o(w)]), "once each turn");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_damage_redirection_and_doubling() {
    cr!("602.2", "614.1a", "614.9", "609.7a", "120.3");
    let rows: &[Row] = &[
        ("Daughter of Autumn", || {
            // "{W}: The next 1 damage that would be dealt to target white creature this
            // turn is dealt to Daughter of Autumn instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Daughter of Autumn");
            pay(&mut t, P0, "W");
            let h = t.battlefield(P0, "Devoted Hero");
            let b = t.battlefield(P0, "Grizzly Bears");
            hit(&mut t, s, "white", o(h), &[o(b)]);
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(h).go();
            t.resolve_all();
            assert_eq!(marked(&t, h), 1);
            assert_eq!(marked(&t, s), 1, "the next 1 is dealt to the Daughter");
        }),
        ("Vassal's Duty", || {
            // "{1}: The next 1 damage that would be dealt to target legendary creature you
            // control this turn is dealt to you instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vassal's Duty");
            pay(&mut t, P0, "1");
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            let theirs = t.battlefield(P1, "Jerrard of the Closed Fist");
            let b = t.battlefield(P0, "Grizzly Bears");
            hit(&mut t, s, "legendary", o(j), &[o(theirs), o(b)]);
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(j).go();
            t.resolve_all();
            assert_eq!(marked(&t, j), 1);
            assert_eq!(t.life(P0), 19, "1 dealt to you instead");
        }),
        ("Zealous Inquisitor", || {
            // "{1}{W}: The next 1 damage that would be dealt to ~ this turn is dealt to
            // target creature instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zealous Inquisitor");
            pay(&mut t, P0, "1W");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            hit(&mut t, s, "instead", o(w), &[Entity::Player(P1), o(a)]);
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(s).go();
            t.resolve_all();
            assert_eq!(marked(&t, s), 1);
            assert_eq!(marked(&t, w), 1, "the next 1 is dealt to the Wurm");
        }),
        ("Zhalfirin Crusader", || {
            // "{1}{W}: The next 1 damage that would be dealt to ~ this turn is dealt to any
            // target instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zhalfirin Crusader");
            pay(&mut t, P0, "1W");
            hit(&mut t, s, "instead", Entity::Player(P1), &[]);
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(s).go();
            t.resolve_all();
            assert_eq!(marked(&t, s), 1);
            assert_eq!(t.life(P1), 19);
        }),
        ("Shaman en-Kor", || {
            // "{1}{W}: The next time a source of your choice would deal damage to target
            // creature this turn, that damage is dealt to ~ instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shaman en-Kor");
            pay(&mut t, P0, "1W");
            let w = t.battlefield(P0, "Craw Wurm");
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            let sp = t.cast(P1, shock).target(w).go();
            t.answer_choose(P0, &[o(sp)]);
            let a = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "source of your choice", &[o(w)]).unwrap();
            offers(&t, P0, &[w], &[a]);
            t.resolve_all();
            assert_eq!(marked(&t, w), 0, "redirected");
            assert!(!t.on_battlefield(s), "the 1/2 Shaman was dealt the 2");
        }),
        ("Opal-Eye, Konda's Yojimbo", || {
            // "{T}: The next time a source of your choice would deal damage this turn, that
            // damage is dealt to Opal-Eye instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Opal-Eye, Konda's Yojimbo");
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            let sp = t.cast(P1, shock).target(P0).go();
            t.answer_choose(P0, &[o(sp)]);
            act(&mut t, P0, s, "source of your choice", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "redirected");
            assert_eq!(marked(&t, s), 2);
        }),
        ("Aegis of Honor", || {
            // "{1}: The next time an instant or sorcery spell would deal damage to you this
            // turn, that spell deals that damage to its controller instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aegis of Honor");
            pay(&mut t, P0, "1");
            act(&mut t, P0, s, "instant or sorcery", &[]).unwrap();
            t.resolve_all();
            let g = t.battlefield(P1, "Grizzly Bears");
            t.g.deal_damage(g, Entity::Player(P0), 2, false);
            t.settle();
            assert_eq!(t.life(P0), 18, "a creature's damage isn't redirected");
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(P0).go();
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            assert_eq!(t.life(P1), 18, "dealt to its controller");
        }),
        ("Goblin Goliath", || {
            // "{3}{R}, {T}: If a source you control would deal damage to an opponent this
            // turn, it deals double that damage to that player instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Goliath");
            pay(&mut t, P0, "3R");
            act(&mut t, P0, s, "double", &[]).unwrap();
            t.resolve_all();
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.g.deal_damage(b, Entity::Player(P1), 2, false);
            t.g.deal_damage(theirs, Entity::Player(P0), 2, false);
            t.g.deal_damage(b, o(theirs), 1, false);
            t.settle();
            assert_eq!(t.life(P1), 16, "doubled");
            assert_eq!(t.life(P0), 18, "not to you");
            assert_eq!(marked(&t, theirs), 1, "not to creatures");
            next_turn(&mut t);
            t.g.deal_damage(b, Entity::Player(P1), 2, false);
            t.settle();
            assert_eq!(t.life(P1), 14, "this turn only");
        }),
        ("Paladin of Prahv", || {
            // "Forecast — {1}{W}, Reveal this card from your hand: Whenever target creature
            // deals damage this turn, you gain that much life."
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Paladin of Prahv");
            pay(&mut t, P0, "1W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            t.set_step(P0, Step::Upkeep);
            hit(&mut t, s, "forecast", o(b), &[o(a)]);
            t.attack(&[(b, Entity::Player(P1))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P1), 18);
            assert_eq!(t.life(P0), 22, "gained the 2 it dealt");
            t.g.deal_damage(w, Entity::Player(P1), 3, false);
            t.settle();
            t.resolve_all();
            assert_eq!(t.life(P0), 22, "only that creature");
        }),
    ];
    run_rows(rows);
}
