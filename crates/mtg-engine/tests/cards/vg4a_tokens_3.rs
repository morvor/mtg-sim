//! Structure-coverage tests (item `verified-gap-4`): "When this permanent enters" abilities
//! that create tokens. Each case checks the tokens exactly (`vg4a_common::is_tok`), uses
//! their abilities, takes every mode and each side of every condition, and checks which
//! targets are offered.

use super::vg4a_common::*;
use mtg_engine::*;

#[test]
fn modal_enters_abilities_with_a_token_mode() {
    cr!("603.6a", "700.2b", "111.1", "115.1");
    cases(&[
        // "When Doctor Spectrum enters, choose one — • Create a 0/4 colorless Wall creature
        // token with defender. • Put a +1/+1 counter on each other Hero you control. •
        // Destroy target enchantment."
        ("Doctor Spectrum", |t, n| {
            modes(t, &[0]);
            let d = etb(t, P0, n);
            // No enchantment: the third mode has no target.
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            made1(t, P0, "0/4 Wall creature with defender");
            assert_eq!(t.counters(d, "+1/+1"), 0);
            let mut t = TestGame::new(2);
            let hero = t.battlefield(P0, "Falcon, Winged Wonder");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Falcon, Winged Wonder");
            modes(&mut t, &[1]);
            let d = etb(&mut t, P0, n);
            let counters = |x| t.counters(x, "+1/+1");
            assert_eq!(
                [hero, bears, theirs, d].map(counters),
                [1, 0, 0, 0],
                "each other Hero you control"
            );
            no_tokens(&t, "the second mode");
            let mut t = TestGame::new(2);
            let e = t.battlefield(P1, "Glorious Anthem");
            let mine = t.battlefield(P0, "Glorious Anthem");
            let ring = t.battlefield(P1, "Sol Ring");
            modes(&mut t, &[2]);
            t.answer_targets(P0, &[obj(e)]);
            let d = etb(&mut t, P0, n);
            assert_eq!(last_modes(&t).0, vec![0, 1, 2]);
            offered_targets(&t, &[obj(e), obj(mine)], &[obj(ring), obj(d)]);
            assert_eq!(left_to(&t, e), Some(Zone::Graveyard(P1)));
            no_tokens(&t, "the third mode");
        }),
        // "When this creature enters, choose one — • Discard a card, then draw a card. •
        // Create a Treasure token. • Create a Wicked Role token attached to target creature
        // you control."
        ("Charming Scoundrel", |t, n| {
            cr!("111.10q", "303.7a", "704.5z");
            let c = t.hand(P0, "Grizzly Bears");
            let c2 = t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            let l = (t.library_size(P0), t.library_size(P1));
            modes(t, &[0]);
            t.answer_choose(P0, &[obj(c)]);
            etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(t.zone(c2), Zone::Hand(P0), "one card");
            assert_eq!(t.hand_size(P0), 2, "then draw a card");
            assert_eq!(t.hand_size(P1), 1, "only you");
            assert_eq!((t.library_size(P0), t.library_size(P1)), (l.0 - 1, l.1));
            no_tokens(t, "the first mode");
            another_enters(t, "Grizzly Bears");
            modes(t, &[1]);
            etb(t, P0, n);
            let x = made1(t, P0, "Treasure artifact +1");
            assert_eq!(t.hand_size(P0), 2);
            treasure(t, x);
            ruling!(
                "Charming Scoundrel",
                "If a permanent has more than one Role attached to it controlled by the same player, each of those Roles except the one with the most recent timestamp is put into its owner's graveyard."
            );
            my_next_main(t);
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            modes(t, &[2]);
            t.answer_targets(P0, &[obj(b)]);
            let s = etb(t, P0, n);
            offered_targets(t, &[obj(b), obj(s)], &[obj(theirs), obj(ring)]);
            let r = made1(t, P0, "Aura Role enchantment with enchant +2 named Wicked");
            role_on(t, r, b);
            assert_eq!((t.pt(b), t.life(P1)), ((3, 3), 20));
            assert_eq!((t.pt(s), t.pt(theirs)), ((1, 1), (2, 2)));
            // A second Role puts the first into the graveyard: the opponent loses 1 life.
            modes(t, &[2]);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!t.on_battlefield(r) && ntok(t, P0) == 1);
            assert_eq!((t.pt(b), t.life(P1), t.life(P0)), ((3, 3), 19, 20));
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on this creature. •
        // Create a 1/1 green Saproling creature token."
        ("Saurian Symbiote", |t, n| {
            modes(t, &[0]);
            let c = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            assert_eq!(t.pt(c), (3, 4));
            no_tokens(t, "the first mode");
            modes(t, &[1]);
            let c = etb(t, P0, n);
            made1(t, P0, "1/1 green Saproling creature");
            assert_eq!(t.pt(c), (2, 3));
        }),
        // "When this creature enters, choose one — • Smash the Chest — Destroy target
        // artifact. • Pry It Open — Create a Treasure token."
        ("Plundering Barbarian", |t, n| {
            modes(t, &[1]);
            etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![1], 1, 1), "no artifact to target");
            let x = made1(t, P0, "Treasure artifact +1");
            treasure(t, x);
            let ring = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Sol Ring");
            let e = t.battlefield(P1, "Glorious Anthem");
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(ring)]);
            etb(t, P0, n);
            offered_targets(t, &[obj(ring), obj(mine)], &[obj(e)]);
            assert!(!t.on_battlefield(ring) && t.on_battlefield(mine));
            no_tokens(t, "the first mode");
        }),
        // "When this creature enters, choose one — • This creature deals 1 damage to any
        // target. • Put a +1/+1 counter on target creature. It gains trample and haste until
        // end of turn. • Create a tapped Powerstone token."
        ("Arbalest Engineers", |t, n| {
            cr!("115.4", "111.10h");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P1)]);
            let e = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            offered_targets(
                t,
                &[pl(P0), pl(P1), obj(mine), obj(theirs), obj(e)],
                &[obj(ring)],
            );
            assert_eq!(t.life(P1), 19);
            no_tokens(t, "the first mode");
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, n);
            offered_targets(t, &[obj(mine), obj(theirs)], &[obj(ring), pl(P1)]);
            assert_eq!(t.counters(theirs, "+1/+1"), 1);
            assert!(kw(t, theirs, K::Trample) && kw(t, theirs, K::Haste));
            next_turn(t);
            assert!(!kw(t, theirs, K::Trample) && !kw(t, theirs, K::Haste));
            assert_eq!(t.pt(theirs), (4, 4));
            t.advance_to(P0, Step::PrecombatMain);
            modes(t, &[2]);
            etb(t, P0, n);
            let p = made1(t, P0, "tapped Powerstone artifact +1");
            powerstone(t, p);
        }),
        // "When this creature enters, choose two — • This creature deals 4 damage to target
        // creature or planeswalker. • Create a 2/2 colorless Wizard Soldier creature token
        // named Cadet. • Draw a card."
        ("Craftwork Crusher", |t, n| {
            cr!("700.2d");
            let x = t.battlefield(P1, "Kraken Hatchling");
            let walker = t.battlefield(P1, "Jace Beleren");
            let ring = t.battlefield(P1, "Sol Ring");
            modes(t, &[0, 1]);
            t.answer_targets(P0, &[obj(x)]);
            let c = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 2, 2));
            offered_targets(
                t,
                &[obj(x), obj(walker), obj(c)],
                &[obj(ring), pl(P1), pl(P0)],
            );
            assert_eq!(left_to(t, x), Some(Zone::Graveyard(P1)), "4 damage");
            made1(t, P0, "2/2 Wizard Soldier creature named Cadet");
            assert_eq!(t.hand_size(P0), 0);
            modes(t, &[1, 2]);
            etb(t, P0, n);
            assert_eq!((ntok(t, P0), t.hand_size(P0)), (2, 1));
            assert_eq!(t.hand_size(P1), 0, "only you draw");
            let y = t.battlefield(P1, "Slinn Voda, the Rising Deep");
            modes(t, &[0, 2]);
            t.answer_targets(P0, &[obj(y)]);
            etb(t, P0, n);
            assert_eq!((ntok(t, P0), t.hand_size(P0), damage(t, y)), (2, 2, 4));
        }),
        // "When this creature enters, create a Food token or a Treasure token."
        ("Ant-Man's Army", |t, n| {
            cr!("608.2d", "111.10a", "111.10b");
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            etb(t, P0, n);
            let options = last_options(t);
            assert_eq!(options.len(), 2, "{options:?}");
            let f = made1(t, P0, "Food artifact +1");
            food(t, f);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            etb(t, P0, n);
            let x = made1(t, P0, "Treasure artifact +1");
            treasure(t, x);
            only_asked(t, P0);
        }),
    ]);
}

#[test]
fn enters_and_creates_tokens_with_abilities() {
    cr!("603.6a", "111.1", "111.3", "111.4");
    cases(&[
        // "When Mabel enters, create Cragflame, a legendary colorless Equipment artifact token
        // with 'Equipped creature gets +1/+1 and has vigilance, trample, and haste' and equip
        // {2}."
        ("Mabel, Heir to Cragflame", |t, n| {
            etb(t, P0, n);
            let c = made1(
                t,
                P0,
                "legendary Equipment artifact with equip +1 named Cragflame",
            );
            assert_eq!((created(t), t.obj(c).attached_to), (1, None));
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            equip(t, c, 2, b);
            assert_eq!(t.pt(b), (3, 3));
            assert!(kw(t, b, K::Vigilance) && kw(t, b, K::Trample) && kw(t, b, K::Haste));
            attack_p1(t, &[b]);
            assert_eq!(t.life(P1), 17, "haste");
            assert!(!tapped(t, b), "vigilance");
        }),
        // "When Falcon enters, create Redwing, a legendary 1/1 blue Bird Scout creature token
        // with flying and 'Whenever Redwing attacks, surveil 1.'"
        ("Falcon, Winged Wonder", |t, n| {
            let f = etb(t, P0, n);
            let r = made1(
                t,
                P0,
                "legendary 1/1 blue Bird Scout creature with flying +1 named Redwing",
            );
            assert_eq!(created(t), 1);
            my_next_main(t);
            let c = t.library_top(P0, "Forest");
            t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![c]));
            attack_p1(t, &[r]);
            assert_eq!(surveils(t), vec![1]);
            only_asked(t, P0);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            my_next_main(t);
            attack_p1(t, &[f]);
            assert_eq!(surveils(t).len(), 1, "Falcon attacking");
        }),
        // "When this Class enters, create a 1/1 blue and red Otter creature token with
        // prowess." (Level 3: "Whenever you cast an instant or sorcery spell, create ...")
        ("Stormchaser's Talent", |t, n| {
            cr!("717.2a", "702.108a");
            cast_resolve(t, P0, n, &[]);
            let o = made1(t, P0, "1/1 blue and red Otter creature with prowess");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(o), (1, 1), "a creature spell");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(t.pt(o), (2, 2), "prowess");
            assert_eq!(ntok(t, P0), 1, "level 1");
        }),
        // "When this enchantment enters, create a 2/1 black Villain creature token with
        // menace. Whenever a Villain you control dies, this enchantment deals 1 damage to each
        // opponent and you gain 1 life."
        ("Criminal Enterprise", |t, n| {
            *t = TestGame::new(3);
            etb(t, P0, n);
            let v = made1(t, P0, "2/1 black Villain creature with menace");
            kill(t, v);
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [21, 19, 19]);
        }),
        // "When this enchantment enters, create a 2/2 green Bird creature token with 'Whenever
        // a land you control enters, this token gets +1/+0 until end of turn.'"
        ("Sidequest: Raise a Chocobo // Black Chocobo", |t, n| {
            etb(t, P0, n);
            let b = made1(t, P0, "2/2 green Bird creature +1");
            etb(t, P1, "Forest");
            etb(t, P0, "Sol Ring");
            assert_eq!(t.pt(b), (2, 2), "an opponent's land, a nonland");
            etb(t, P0, "Forest");
            etb(t, P0, "Forest");
            assert_eq!(t.pt(b), (4, 2));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "When this enchantment enters, create a 2/2 red Soldier creature token with
        // firebending 1. Whenever a creature you control attacking causes a triggered ability
        // of that creature to trigger, put a quest counter on this enchantment. ..."
        ("Firebender Ascension", |t, n| {
            cr!("702.189a");
            ruling!(
                "Firebender Ascension",
                "Mana from firebending abilities isn't lost until you leave combat and go to your second main phase."
            );
            let e = etb(t, P0, n);
            let s = made1(t, P0, "2/2 red Soldier creature with firebending");
            my_next_main(t);
            attack_p1(t, &[s]);
            assert_eq!(t.g.turn.step, Step::EndOfCombat);
            let red = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::R);
            assert_eq!(red(t), 1, "firebending 1");
            assert_eq!(t.counters(e, "quest"), 1);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(red(t), 0);
        }),
        // "When this creature enters, create a 1/1 blue Squid creature token with islandwalk."
        ("Coral Barrier", |t, n| {
            cr!("702.14c");
            etb(t, P0, n);
            let s = made1(t, P0, "1/1 blue Squid creature with landwalk");
            let b = t.battlefield(P1, "Kraken Hatchling");
            let i = t.battlefield(P1, "Island");
            t.battlefield(P1, "Forest");
            assert!(!attack_next_turn(t, s, b), "P1 controls an Island");
            exile_it(t, i);
            assert!(attack_next_turn(t, s, b), "only a Forest");
        }),
        // "When this creature enters, create a 1/1 blue Wizard creature token with '{1},
        // Sacrifice this token: Counter target noncreature spell unless its controller pays
        // {1}.'"
        ("Mage's Attendant", |_, n| {
            cr!("118.12a");
            for (pays, life) in [(true, 17), (false, 20)] {
                let mut t = TestGame::new(2);
                etb(&mut t, P0, n);
                let w = made1(&t, P0, "1/1 blue Wizard creature +1");
                t.set_step(P1, Step::PrecombatMain);
                let bears = pay(&mut t, P1, "Grizzly Bears");
                let creature = t.cast(P1, bears).go();
                let opt = pay(&mut t, P1, "Opt");
                let other = t.cast(P1, opt).go();
                let bolt = pay(&mut t, P1, "Lightning Bolt");
                let s = t.cast(P1, bolt).target(P0).go();
                let counter = "counter target noncreature spell";
                let targets = [obj(s)];
                assert!(act(&mut t, P0, w, counter, &targets).is_err(), "{{1}}");
                t.clear_answers();
                t.lands(P0, "Wastes", 1);
                act(&mut t, P0, w, counter, &targets).expect("the token's ability");
                offered_targets(&t, &[obj(s), obj(other)], &[obj(creature)]);
                assert!(!t.on_battlefield(w), "sacrificed");
                let l = t.battlefield(P1, "Wastes");
                t.answer_yes(P1, pays);
                t.resolve();
                assert_eq!([P0, P1].map(|p| yes_asked(&t, p)), [0, 1]);
                assert_eq!(tapped(&t, l), pays, "{{1}}");
                assert_eq!(t.stack_len(), if pays { 3 } else { 2 });
                t.resolve_all();
                assert_eq!(t.life(P0), life, "pays: {pays}");
            }
        }),
        // "When this creature enters, create a colorless Equipment artifact token named Axe
        // with 'Equipped creature gets +1/+0' and equip {2}."
        ("Iron Hills Blacksmith", |t, n| {
            etb(t, P0, n);
            let a = made1(t, P0, "Equipment artifact with equip +1 named Axe");
            assert_eq!(t.obj(a).attached_to, None);
            let b = t.battlefield(P0, "Grizzly Bears");
            equip(t, a, 2, b);
            assert_eq!(t.pt(b), (3, 2));
        }),
        // "When U.S.Agent enters, create a colorless Equipment artifact token named Sturdy
        // Shield with 'Equipped creature gets +1/+2' and equip {2}. Attach it to U.S.Agent."
        ("U.S.Agent, John Walker", |t, n| {
            cr!("701.3a", "608.2c");
            let u = etb(t, P0, n);
            let s = made1(
                t,
                P0,
                "Equipment artifact with equip +1 named Sturdy Shield",
            );
            assert_eq!(t.obj(s).attached_to, Some(obj(u)));
            assert_eq!(t.pt(u), (4, 4));
            let b = t.battlefield(P0, "Grizzly Bears");
            equip(t, s, 2, b);
            assert_eq!((t.pt(b), t.pt(u)), ((3, 4), (3, 2)));
            // It's gone as the ability resolves: the token stays unattached.
            let mut t = TestGame::new(2);
            let u = t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            kill(&mut t, u);
            let s = made1(
                &t,
                P0,
                "Equipment artifact with equip +1 named Sturdy Shield",
            );
            assert_eq!(t.obj(s).attached_to, None);
        }),
        // "When this Class enters, create a colorless Equipment artifact token named Sword
        // with 'Equipped creature gets +1/+1' and equip {2}."
        ("Blacksmith's Talent", |t, n| {
            cr!("717.2a");
            cast_resolve(t, P0, n, &[]);
            let s = made1(t, P0, "Equipment artifact with equip +1 named Sword");
            let b = t.battlefield(P0, "Grizzly Bears");
            equip(t, s, 2, b);
            assert_eq!(t.pt(b), (3, 3));
            assert!(!kw(t, b, K::DoubleStrike), "level 1");
        }),
        // "When this Aura enters, tap enchanted creature and you create a 1/1 blue Fish
        // creature token with 'This token can't be blocked.' Enchanted creature doesn't untap
        // during its controller's untap step."
        ("Sleep with the Fishes", |t, n| {
            cr!("509.1b", "608.3b");
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(tapped(t, g) && !tapped(t, b));
            assert_eq!(ntok(t, P1), 0, "you create it");
            let f = made1(t, P0, "1/1 blue Fish creature +1");
            assert!(!attack_next_turn(t, f, b), "it can't be blocked");
            assert!(tapped(t, g), "it didn't untap");
            let c = t.battlefield(P0, "Grizzly Bears");
            assert!(attack_next_turn(t, c, b), "only the token is unblockable");
            ruling!(
                "Sleep with the Fishes",
                "Notably, this means that its controller will not create a Fish token."
            );
            let mut t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            cast_losing_target(&mut t, n, g);
            no_tokens(&t, "it didn't enter");
        }),
    ]);
}

#[test]
fn enters_and_creates_x_tokens() {
    cr!("603.6a", "111.1", "107.3m");
    cases(&[
        // "When this enchantment enters, create X 1/1 colorless Hero creature tokens."
        ("Champions from Beyond", |t, n| {
            cast_x(t, n, 3);
            made(t, P0, 3, "1/1 Hero creature");
            another_enters(t, "Glorious Anthem");
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 3, "not cast: X is 0");
        }),
        // "When this enchantment enters, create X 1/1 colorless Shapeshifter creature tokens
        // with changeling. Creature tokens you control have '{T}: Add one mana of any color.'"
        ("Springleaf Parade", |t, n| {
            cr!("702.73a");
            cast_x(t, n, 3);
            let ts = made(t, P0, 3, "1/1 Shapeshifter creature with changeling +1");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.recompute();
            let elf = |x: &ObjectId| t.obj_now(*x).chars.has_subtype("Elf");
            assert!(ts.iter().all(elf) && !elf(&b), "changeling");
            another_enters(t, "Glorious Anthem");
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 3, "not cast: X is 0");
            my_next_main(t);
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            act(t, P0, ts[0], "add one mana", &[]).expect("a creature token's ability");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
        }),
        // "When this creature enters, create X 1/1 red Elemental creature tokens with 'Whenever
        // this token becomes tapped, it deals 1 damage to target player.'"
        ("Wildfire Awakener", |t, n| {
            cast_x(t, n, 2);
            let ts = made(t, P0, 2, "1/1 red Elemental creature +1");
            let c = t.named_on_battlefield(n)[0];
            another_enters(t, "Grizzly Bears");
            t.g.tap(c);
            t.settle();
            assert_eq!(t.stack_len(), 0, "another creature becomes tapped");
            t.answer_targets(P0, &[pl(P1)]);
            t.g.tap(ts[0]);
            t.resolve_all();
            offered_targets(t, &[pl(P0), pl(P1)], &[obj(c), obj(ts[1])]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 2, "not cast: X is 0");
        }),
        // "When this enchantment enters, create X 1/1 white Vampire creature tokens with
        // lifelink. At the beginning of your upkeep, if your devotion to white and black is
        // seven or greater, create a 4/3 white and black Vampire Demon creature token with
        // flying."
        ("March of the Canonized", |t, n| {
            cr!("700.5", "603.4");
            cast_x(t, n, 2);
            let ts = made(t, P0, 2, "1/1 white Vampire creature with lifelink");
            another_enters(t, "Glorious Anthem");
            // {W}{W} here, {B}{B} on the Knight, {W} on the Lions and U.S.Agent's {W/B}.
            ruling!(
                "March of the Canonized",
                "a hybrid symbol that is both of those colors is counted just once."
            );
            t.battlefield(P0, "Black Knight");
            t.battlefield(P0, "Savannah Lions");
            t.battlefield(P0, "U.S.Agent, John Walker");
            next_turn(t);
            quiet_at(t, P0, Step::Upkeep, "devotion 6");
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[ts[0]]);
            assert_eq!((t.life(P0), t.life(P1)), (21, 19), "lifelink");
            let lions = t.battlefield(P0, "Savannah Lions");
            my_next_main(t);
            assert_eq!(ntok(t, P0), 3, "devotion 7");
            let d = tokens(t, P0, "Demon")[0];
            is_tok(
                t,
                P0,
                d,
                "4/3 white and black Vampire Demon creature with flying",
            );
            ruling!("March of the Canonized", "As the triggered ability tries to resolve, if your devotion to white and black is no longer at least seven, the ability won't do anything.");
            next_turn(t);
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(t.stack_len(), 1, "triggered");
            exile_it(t, lions);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 3, "devotion 6 on resolution");
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 3, "not cast: X is 0");
        }),
        // "When Mutagen Man enters, create X Mutagen tokens. Activated abilities of artifact
        // tokens you control cost {1} less to activate."
        ("Mutagen Man, Living Ooze", |t, n| {
            cr!("111.10v", "602.5d");
            ruling!(
                "Mutagen Man, Living Ooze",
                "Mutagen Man's second ability can cause the mana component of the cost to activate an ability of an artifact token to be {0}."
            );
            cast_x(t, n, 2);
            let ts = made_unused(t, P0, 2, "Mutagen artifact +1");
            another_enters(t, "Grizzly Bears");
            // Without Mutagen Man, the token's ability costs {1}.
            let mut f = fork(t);
            let man = f.named_on_battlefield(n)[0];
            exile_it(&mut f, man);
            f.g.recompute();
            use_predefined(&f, ts[0]);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let counter = "put a +1/+1 counter";
            act(t, P0, ts[0], counter, &[obj(theirs)]).expect("for {0}");
            t.resolve_all();
            assert_eq!(t.counters(theirs, "+1/+1"), 1, "any creature");
            assert!(!t.on_battlefield(ts[0]), "sacrificed");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                act(t, P0, ts[1], counter, &[obj(theirs)]).is_err(),
                "only as a sorcery"
            );
            etb(t, P1, n);
            assert_eq!(ntok(t, P1), 0, "not cast: X is 0");
        }),
        // "Multikicker {G}. When this creature enters, create a 2/2 green Wolf creature token
        // for each time it was kicked."
        ("Wolfbriar Elemental", |t, n| {
            cr!("702.33c");
            ruling!(
                "Wolfbriar Elemental",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            etb(t, P0, n);
            no_tokens(t, "not cast");
            let c = pay(t, P0, n);
            t.lands(P0, "Forest", 3);
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(3));
            t.cast(P0, c).go();
            t.resolve_all();
            made(t, P0, 3, "2/2 green Wolf creature");
            t.clear_answers();
            let c = pay(t, P0, n);
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(0));
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(ntok(t, P0), 3, "not kicked");
        }),
    ]);
}

#[test]
fn enters_and_creates_tokens_equal_to_a_number() {
    cr!("603.6a", "111.1", "608.2h");
    cases(&[
        // "When this creature enters, create a 2/2 green Bear creature token for each nontoken
        // creature put into your graveyard from the battlefield this turn."
        ("Caller of the Claw", |t, n| {
            cr!("608.2i", "400.3");
            let old = t.battlefield(P0, "Grizzly Bears");
            kill(t, old);
            my_next_main(t);
            let mine = t.battlefield(P0, "Hill Giant");
            let mine2 = t.battlefield(P0, "Memnite");
            // Yours, controlled by the opponent: your graveyard. Theirs, controlled by you:
            // their graveyard.
            let lost = t.battlefield(P0, "Air Elemental");
            let stolen = t.battlefield(P1, "Air Elemental");
            for (p, x) in [(P1, lost), (P0, stolen)] {
                let m = t.battlefield(p, "Control Magic");
                assert!(t.g.attach(m, obj(x)));
            }
            t.g.recompute();
            assert_eq!(t.obj_now(lost).controller, P1);
            assert_eq!(t.obj_now(stolen).controller, P0);
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            for x in all_tokens(t, P0) {
                kill(t, x);
            }
            for x in [mine, mine2, lost, stolen, theirs, ring] {
                kill(t, x);
            }
            let c = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, c, None);
            etb(t, P0, n);
            made(t, P0, 3, "2/2 green Bear creature");
        }),
        // "When this creature enters, create a number of 1/1 black Harpy creature tokens with
        // flying equal to your devotion to black."
        ("Abhorrent Overlord", |_, n| {
            cr!("700.5");
            ruling!(
                "Abhorrent Overlord",
                "Hybrid mana symbols, monocolored hybrid mana symbols, and Phyrexian mana symbols do count toward your devotion to their color(s)."
            );
            ruling!(
                "Abhorrent Overlord",
                "The permanent with that ability will be counted if it's still on the battlefield at that time."
            );
            for (dies, k) in [(false, 8), (true, 6)] {
                let mut t = TestGame::new(2);
                // {1}{B}{B}, {B/R}{B/R}, {1}{B/P} and {2/W}{2/U}{2/B}{2/R}{2/G}; {1}{W}{W};
                // an opponent's {B}{B}.
                t.battlefield(P0, "Hypnotic Specter");
                t.battlefield(P0, "Rakdos Guildmage");
                t.battlefield(P0, "Vault Skirge");
                t.battlefield(P0, "Reaper King");
                t.battlefield(P0, "Glorious Anthem");
                t.battlefield(P1, "Black Knight");
                let o = t.enter(P0, n);
                t.settle();
                assert_eq!(t.stack_len(), 1);
                if dies {
                    kill(&mut t, o);
                }
                t.resolve_all();
                made(&t, P0, k, "2/2 black Harpy creature with flying");
            }
        }),
        // "When this creature enters, create a number of 1/1 white Rabbit creature tokens
        // equal to the number of other creatures you control named Hare Apparent."
        ("Hare Apparent", |t, n| {
            t.battlefield(P1, n);
            t.battlefield(P0, "Grizzly Bears");
            etb(t, P0, n);
            no_tokens(t, "no other Hare Apparent of yours");
            t.battlefield(P0, n);
            // Another one that isn't a creature.
            let h = t.battlefield(P0, n);
            let stars = t.battlefield(P1, "One with the Stars");
            assert!(t.g.attach(stars, obj(h)));
            t.g.recompute();
            assert!(!t.obj_now(h).chars.is_creature());
            etb(t, P0, n);
            made(t, P0, 2, "1/1 white Rabbit creature");
        }),
        // "When this creature enters, create a tapped Powerstone token for each other creature
        // you control."
        ("Great Desert Prospector", |t, n| {
            cr!("111.10h");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Rod of Ruin");
            t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            let ps = made(t, P0, 2, "tapped Powerstone artifact +1");
            powerstone(t, ps[0]);
            let mut t = TestGame::new(2);
            etb(&mut t, P0, n);
            no_tokens(&t, "no other creature");
        }),
        // "When this creature enters, each opponent sacrifices a creature of their choice.
        // Create a Food token for each creature sacrificed this way."
        ("Voracious Fell Beast", |t, n| {
            cr!("701.21a", "608.2c");
            *t = TestGame::new(5);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P2, "Darksteel Myr");
            let d = t.battlefield(PlayerId(4), "Memnite");
            let rings = [P1, P3].map(|p| t.battlefield(p, "Sol Ring"));
            t.answer_choose(P1, &[obj(b)]);
            let v = etb(t, P0, n);
            assert!(!t.on_battlefield(b) && t.on_battlefield(a), "their choice");
            assert!(!t.on_battlefield(c), "sacrificed, not destroyed");
            assert!(!t.on_battlefield(d));
            assert!(rings.iter().all(|r| t.on_battlefield(*r)), "a creature");
            assert!(t.on_battlefield(mine) && t.on_battlefield(v));
            let f = made(t, P0, 3, "Food artifact +1");
            food(t, f[0]);
        }),
        // "When this creature enters, create a 0/0 green and blue Fractal creature token. Put
        // a +1/+1 counter on each Fractal you control."
        ("Biomathematician", |t, n| {
            cr!("608.2c", "704.3");
            etb(t, P1, n);
            let theirs = made1(t, P1, "1/1 green and blue Fractal creature");
            assert_eq!(created(t), 1);
            let b = etb(t, P0, n);
            let a = made_by(t, P0, 1, "1/1 green and blue Fractal creature")[0];
            assert_eq!((created(t), t.counters(b, "+1/+1")), (2, 0), "a Fractal");
            etb(t, P0, n);
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 2);
            is_tok(t, P0, ts[0], "2/2 green and blue Fractal creature");
            is_tok(t, P0, ts[1], "1/1 green and blue Fractal creature");
            assert_eq!((ts[0], t.counters(a, "+1/+1")), (a, 2));
            assert_eq!(t.counters(theirs, "+1/+1"), 1, "Fractals you control");
        }),
        // "When this Vehicle enters, create a 0/0 blue Alien creature token. Put a +1/+1
        // counter on it."
        ("Recon Craft Theta", |t, n| {
            cr!("608.2c", "704.3");
            let v = etb(t, P0, n);
            let a = made1(t, P0, "1/1 blue Alien creature");
            assert_eq!((t.counters(a, "+1/+1"), t.counters(v, "+1/+1")), (1, 0));
        }),
    ]);
}

#[test]
fn enters_and_creates_tokens_if() {
    cr!("603.6a", "111.1", "603.4");
    cases(&[
        // "When this creature enters, create a tapped 2/1 black Villain creature token with
        // menace if there are two or more creature cards in your graveyard. Otherwise, mill
        // two cards."
        ("HYDRA Troopers", |t, n| {
            cr!("701.17a", "608.2c");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Sol Ring");
            t.battlefield(P0, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.graveyard(P1, "Grizzly Bears");
            t.graveyard(P1, "Grizzly Bears");
            let l = t.library_size(P0);
            let l1 = t.library_size(P1);
            etb(t, P0, n);
            no_tokens(t, "one creature card in your graveyard");
            assert_eq!((t.library_size(P0), gy(t, P0).len()), (l - 2, 5));
            assert_eq!(t.library_size(P1), l1, "only you mill");
            t.graveyard(P0, "Memnite");
            etb(t, P0, n);
            made1(t, P0, "tapped 2/1 black Villain creature with menace");
            t.graveyard(P0, "Memnite");
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 2, "three creature cards");
            assert_eq!(t.library_size(P0), l - 2, "otherwise");
        }),
        // "Morbid — When this creature enters, if a creature died this turn, create a 2/2
        // black Zombie creature token."
        ("Wakedancer", |t, n| {
            morbid(t, n, "2/2 black Zombie creature");
        }),
        // "When this creature enters, if a creature died this turn, create a 2/2 blue and
        // black Zombie Rogue creature token."
        ("Rictus Robber", |t, n| {
            morbid(t, n, "2/2 blue and black Zombie Rogue creature");
        }),
        // "When this creature enters, if an opponent controls more lands than you, create a
        // Lander token."
        ("Sunstar Expansionist", |t, n| {
            cr!("111.10u");
            *t = TestGame::new(3);
            t.lands(P0, "Plains", 3);
            t.lands(P1, "Plains", 3);
            t.lands(P2, "Sol Ring", 4);
            t.battlefield(P2, "Plains");
            doesnt_trigger(t, n, "as many lands");
            let l = t.battlefield(P1, "Plains");
            t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            exile_it(t, l);
            t.resolve_all();
            no_tokens(t, "as many lands as it resolves");
            t.battlefield(P1, "Plains");
            etb(t, P0, n);
            made1(t, P0, "Lander artifact +1");
            // Both opponents.
            t.lands(P2, "Plains", 4);
            etb(t, P0, n);
            let x = made(t, P0, 2, "Lander artifact +1")[0];
            lander(t, x);
        }),
        // "Bargain. When this creature enters, if it was bargained, create a Cursed Role token
        // attached to target creature an opponent controls."
        ("Diminisher Witch", |t, n| {
            cr!("702.166a", "702.166b", "111.10j", "303.7a");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs2 = t.battlefield(P1, "Grizzly Bears");
            let their_ring = t.battlefield(P1, "Sol Ring");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
            t.answer_yes(P0, false);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve();
            t.settle();
            assert!(t.on_battlefield(c));
            assert_eq!(t.stack_len(), 0, "not bargained");
            t.clear_answers();
            assert!(t.on_battlefield(ring));
            assert!(target_choices(t, P0).is_empty());
            no_tokens(t, "not bargained");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            t.answer_choose(P0, &[obj(ring)]);
            t.answer_targets(P0, &[obj(theirs)]);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            assert!(!t.on_battlefield(ring), "sacrificed");
            another_enters(t, "Grizzly Bears");
            let yes = [obj(theirs), obj(theirs2)];
            offered_targets(t, &yes, &[obj(mine), obj(c), obj(their_ring)]);
            let r = made1(t, P0, "Aura Role enchantment with enchant +1 named Cursed");
            role_on(t, r, theirs);
            assert_eq!((t.pt(theirs), t.pt(mine)), ((1, 1), (3, 3)));
        }),
        // "Delirium — When Ishkanah enters, if there are four or more card types among cards in
        // your graveyard, create three 1/2 green Spider creature tokens with reach."
        ("Ishkanah, Grafwidow", |t, n| {
            // Artifact, creature and land; an opponent's instant.
            t.graveyard(P0, "Memnite");
            t.graveyard(P0, "Forest");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P1, "Lightning Bolt");
            let i = doesnt_trigger(t, n, "three card types");
            exile_it(t, i);
            t.graveyard(P0, "Lightning Bolt");
            let i = etb(t, P0, n);
            made(t, P0, 3, "1/2 green Spider creature with reach");
            exile_it(t, i);
            t.graveyard(P0, "Lava Axe");
            etb(t, P0, n);
            made(t, P0, 6, "1/2 green Spider creature with reach");
            let mut t = TestGame::new(2);
            t.graveyard(P0, "Memnite");
            t.graveyard(P0, "Forest");
            let b = t.graveyard(P0, "Lightning Bolt");
            t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            exile_it(&mut t, b);
            t.resolve_all();
            no_tokens(&t, "three card types as it resolves");
        }),
        // "Raid — When this creature enters, if you attacked this turn, create a 1/1 white
        // Warrior creature token."
        ("Mardu Hordechief", |t, n| {
            ruling!(
                "Mardu Hordechief",
                "That creature doesn't have to still be on the battlefield."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            doesnt_trigger(t, n, "you haven't attacked");
            attack_p1(t, &[b]);
            kill(t, b);
            etb(t, P0, n);
            made1(t, P0, "1/1 white Warrior creature");
            t.advance_to(P1, Step::PrecombatMain);
            t.attack(&[(x, pl(P0))], &[]);
            assert_eq!(t.life(P0), 18);
            doesnt_trigger(t, n, "an opponent attacked; you did last turn");
            my_next_main(t);
            doesnt_trigger(t, n, "you attacked in an earlier turn");
        }),
        // "When this creature enters, if you cast it from your hand, create a 1/1 white Bird
        // creature token with flying, then populate."
        ("Scion of Vitu-Ghazi", |t, n| {
            cr!("701.36a");
            ruling!(
                "Scion of Vitu-Ghazi",
                "you may choose to copy the token you just created, or you may choose to copy another creature token you control."
            );
            doesnt_trigger(t, n, "not cast");
            // Cast from the library (Garruk's Horde).
            t.battlefield(P0, "Garruk's Horde");
            let c = t.library_top(P0, n);
            for l in lands_for(n) {
                t.battlefield(P0, l);
            }
            t.cast(P0, c).go();
            t.resolve();
            t.settle();
            assert!(t.on_battlefield(c));
            assert_eq!(t.stack_len(), 0, "cast from the library");
            cast_resolve(t, P0, n, &[]);
            made(t, P0, 2, "1/1 white Bird creature with flying");
            // Another creature token is copied.
            let mut t = TestGame::new(2);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            etb(&mut t, P0, "Saurian Symbiote");
            let s = made1(&t, P0, "1/1 green Saproling creature");
            t.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
            let theirs = all_tokens(&t, P1)[0];
            t.answer_choose(P0, &[obj(s)]);
            cast_resolve(&mut t, P0, n, &[]);
            offered_choice(&t, &[obj(s)], &[obj(theirs)]);
            assert_eq!(tokens(&t, P0, "Saproling").len(), 2);
            assert_eq!((tokens(&t, P0, "Bird").len(), ntok(&t, P0)), (1, 3));
        }),
    ]);
}

/// "When this creature enters, if a creature died this turn, create [spec]."
fn morbid(t: &mut TestGame, n: &str, spec: &str) {
    cr!("700.4");
    let old = t.battlefield(P1, "Grizzly Bears");
    kill(t, old);
    my_next_main(t);
    let ring = t.battlefield(P0, "Sol Ring");
    kill(t, ring);
    let x = t.battlefield(P0, "Grizzly Bears");
    exile_it(t, x);
    doesnt_trigger(
        t,
        n,
        "an artifact died, a creature was exiled, one died last turn",
    );
    // Any creature: an opponent's token.
    cast_resolve(t, P1, "Raise the Alarm", &[]);
    kill(t, all_tokens(t, P1)[0]);
    etb(t, P0, n);
    made_by(t, P0, 1, spec);
    assert_eq!(ntok(t, P1), 1);
}

#[test]
fn enters_and_exiles_rolls_or_pays_for_tokens() {
    cr!("603.6a", "111.1");
    cases(&[
        // "When this creature enters, create two 2/2 black Zombie creature tokens with decayed.
        // When you do, exile up to two target cards from graveyards."
        ("Diregraf Horde", |t, n| {
            cr!("603.12", "702.147a");
            ruling!(
                "Diregraf Horde",
                "Decayed represents a static ability and a triggered ability."
            );
            let a = t.graveyard(P0, "Forest");
            let b = t.graveyard(P1, "Grizzly Bears");
            let c = t.graveyard(P1, "Lightning Bolt");
            let perm = t.battlefield(P1, "Grizzly Bears");
            t.enter(P0, n);
            t.settle();
            assert!(target_choices(t, P0).is_empty(), "no target yet");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.resolve_all();
            offered_up_to(t, (0, 2), &[obj(a), obj(b), obj(c)], &[obj(perm)]);
            assert_eq!([a, b].map(|x| t.zone(x)), [Zone::Exile; 2]);
            assert!(!t.obj_now(a).face_down && !t.obj_now(b).face_down);
            assert_eq!(t.zone(c), Zone::Graveyard(P1));
            let z = made(t, P0, 2, "2/2 black Zombie creature with decayed");
            assert!(!t.g.can_block_at_all(z[0]));
            my_next_main(t);
            attack_p1(t, &[z[0]]);
            assert_eq!(t.life(P1), 18);
            assert!(!t.on_battlefield(z[0]) && t.on_battlefield(z[1]));
            t.answer_targets(P0, &[]);
            etb(t, P0, n);
            assert_eq!(t.zone(c), Zone::Graveyard(P1), "up to two: none");
            assert_eq!(ntok(t, P0), 3);
        }),
        // "When this creature enters, exile each opponent's graveyard. Create a Lander token."
        ("Dauntless Scrapbot", |t, n| {
            cr!("111.10u");
            *t = TestGame::new(3);
            let cs = [P0, P1, P1, P2].map(|p| t.graveyard(p, "Lightning Bolt"));
            etb(t, P0, n);
            assert_eq!(t.zone(cs[0]), Zone::Graveyard(P0), "your graveyard stays");
            assert!(cs[1..].iter().all(|c| t.zone(*c) == Zone::Exile));
            assert!(cs[1..].iter().all(|c| !t.obj_now(*c).face_down));
            let x = made1(t, P0, "Lander artifact +1");
            lander(t, x);
        }),
        // "When this enchantment enters, exile target creature an opponent controls until this
        // enchantment leaves the battlefield. Create a Food token."
        ("Food Coma", |t, n| {
            cr!("610.3", "608.2b", "111.10b");
            let g = t.battlefield(P1, "Hill Giant");
            let g2 = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(g)]);
            let e = etb(t, P0, n);
            offered_targets(t, &[obj(g), obj(g2)], &[obj(mine), obj(ring)]);
            assert_eq!(t.zone(g), Zone::Exile);
            another_enters(t, "Glorious Anthem");
            let f = made1(t, P0, "Food artifact +1");
            food(t, f);
            assert_eq!(t.zone(g), Zone::Exile);
            bounce(t, e);
            assert!(t.on_battlefield(g), "until it leaves");
            assert_eq!(t.obj_now(g).controller, P1);
            let g = t.g.current(g);
            ruling!(
                "Food Coma",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't create any Food tokens."
            );
            t.answer_targets(P0, &[obj(g)]);
            t.enter(P0, n);
            t.settle();
            bounce(t, g);
            no_tokens(t, "the target is gone");
        }),
        // "When this creature enters, exile up to one target non-Salamander creature. That
        // creature's controller creates a 4/3 blue Salamander Warrior creature token."
        ("Amphin Mutineer", |t, n| {
            cr!("608.2b", "608.2h");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let sal = t.battlefield(P1, "Amphin Pathmage");
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[]);
            let m = etb(t, P0, n);
            let no = [sal, m, ring].map(obj);
            offered_up_to(t, (0, 1), &[obj(theirs), obj(mine)], &no);
            no_tokens(t, "no target chosen");
            another_enters(t, "Grizzly Bears");
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, n);
            assert_eq!(t.zone(theirs), Zone::Exile);
            assert!(!t.obj_now(theirs).face_down);
            made1(t, P1, "4/3 blue Salamander Warrior creature");
            assert_eq!(ntok(t, P0), 0);
            ruling!(
                "Amphin Mutineer",
                "the ability doesn't resolve. No player creates a Salamander Warrior token."
            );
            t.answer_targets(P0, &[obj(mine)]);
            t.enter(P0, n);
            t.settle();
            bounce(t, mine);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (0, 1), "the target is gone");
        }),
        // "When this creature enters, you may exile target creature card from a graveyard. If
        // you do, create a 2/2 black Zombie creature token."
        ("Boneclad Necromancer", |t, n| {
            cr!("603.5", "608.2c");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P1, "Grizzly Bears");
            let l = t.graveyard(P1, "Lightning Bolt");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            etb(t, P0, n);
            offered_targets(t, &[obj(a), obj(b)], &[obj(l)]);
            assert_eq!(yes_asked(t, P0), 1);
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            no_tokens(t, "declined");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert_eq!(t.zone(b), Zone::Exile);
            assert!(!t.obj_now(b).face_down);
            made1(t, P0, "2/2 black Zombie creature");
        }),
        // "When this creature enters, you may pay {1}. When you do, create a token that's a
        // copy of target token you control not named Dutiful Replicator."
        ("Dutiful Replicator", |t, n| {
            cr!("603.12", "707.2", "118.12");
            cast_resolve(t, P0, "Strike It Rich", &[]);
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            let tr = made_by(t, P0, 1, "Treasure artifact +1")[0];
            let theirs = all_tokens(t, P1)[0];
            t.lands(P1, "Wastes", 3);
            // A token named Dutiful Replicator.
            let r = t.battlefield(P0, n);
            t.answer_targets(P0, &[obj(r)]);
            cast_resolve(t, P0, "Cackling Counterpart", &[obj(r)]);
            t.clear_answers();
            let rt = t
                .named_on_battlefield(n)
                .into_iter()
                .find(|x| t.obj_now(*x).is_token())
                .unwrap();
            t.resolve_all();
            cast_resolve(t, P0, "Strike It Rich", &[]);
            let tr2 = tokens(t, P0, "Treasure")[1];
            assert_eq!(ntok(t, P0), 3);
            let l = t.battlefield(P0, "Wastes");
            another_enters(t, "Grizzly Bears");
            let asked = target_choices(t, P0).len();
            t.answer_yes(P0, false);
            etb(t, P0, n);
            assert_eq!(target_choices(t, P0).len(), asked, "no reflexive trigger");
            assert!(!tapped(t, l));
            assert_eq!(ntok(t, P0), 3, "declined");
            t.clear_answers();
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(tr)]);
            etb(t, P0, n);
            let no = [rt, r, theirs, l].map(obj);
            offered_targets(t, &[obj(tr), obj(tr2)], &no);
            assert!(tapped(t, l), "paid {{1}}");
            only_asked(t, P0);
            let ts = tokens(t, P0, "Treasure");
            assert_eq!((ts.len(), ntok(t, P0), ntok(t, P1)), (3, 4, 2));
            is_tok(t, P0, ts[2], "Treasure artifact +1");
            treasure(t, ts[2]);
        }),
        // "When this creature enters, you may return another permanent you control to its
        // owner's hand. If you do, create a 1/1 colorless Phyrexian Mite artifact creature
        // token with toxic 1 and 'This token can't block.'"
        ("Indoctrination Attendant", |t, n| {
            cr!("603.5", "702.164c");
            let ring = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.answer_yes(P0, false);
            t.answer_choose(P0, &[]);
            etb(t, P0, n);
            t.clear_answers();
            assert_eq!(yes_asked(t, P0), 1);
            assert!(t.on_battlefield(ring) && t.on_battlefield(bears));
            no_tokens(t, "declined");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(ring)]);
            let c = etb(t, P0, n);
            offered_choice(t, &[obj(ring), obj(bears)], &[obj(c), obj(theirs)]);
            assert_eq!(t.zone(ring), Zone::Hand(P0));
            assert!(t.on_battlefield(bears), "one permanent");
            let m = made1(t, P0, "1/1 Phyrexian Mite artifact creature with toxic +1");
            assert!(!t.g.can_block_at_all(m), "it can't block");
            assert!(t.g.can_block_at_all(bears), "only the token can't");
            ruling!(
                "Indoctrination Attendant",
                "Toxic doesn't change the amount of combat damage a creature deals."
            );
            my_next_main(t);
            attack_p1(t, &[m]);
            assert_eq!((t.life(P1), t.g.player(P1).counter("poison")), (19, 1));
        }),
        // "When this Equipment enters, roll a d20. 1—9 | Create a 1/1 red Goblin creature
        // token. 10—20 | Create a 1/1 red Goblin creature token, then attach this Equipment to
        // it."
        ("Goblin Morningstar", |t, n| {
            cr!("706.2", "706.3a", "701.3a");
            assert_eq!(ntok(t, P0), 0);
            for roll in [1, 9, 10, 20] {
                let mut t = TestGame::new(2);
                t.g.dice.loaded.push_back(roll);
                let m = etb(&mut t, P0, n);
                let rolls: Vec<_> =
                    t.g.turn_events
                        .iter()
                        .filter_map(|e| match e {
                            Event::DieRolled { player, sides, .. } => Some((*player, *sides)),
                            _ => None,
                        })
                        .collect();
                assert_eq!(rolls, vec![(P0, 20)], "you roll a d20");
                if roll < 10 {
                    made1(&t, P0, "1/1 red Goblin creature");
                    assert_eq!(t.obj(m).attached_to, None, "a {roll}");
                } else {
                    let g = made1(&t, P0, "2/1 red Goblin creature with trample");
                    assert_eq!(t.obj(m).attached_to, Some(obj(g)), "a {roll}");
                }
            }
        }),
        // "When Sarkhan enters, you may behold a Dragon. If you do, create a Treasure token.
        // Whenever a Dragon you control enters, ..."
        ("Sarkhan, Dragon Ascendant", |t, n| {
            cr!("701.4a", "603.5");
            t.battlefield(P1, "Shivan Dragon");
            t.hand(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            let s = etb(t, P0, n);
            t.clear_answers();
            no_tokens(t, "an opponent's Dragon, no Dragon card in hand");
            exile_it(t, s);
            let d = t.battlefield(P0, "Shivan Dragon");
            t.answer_yes(P0, false);
            let s = etb(t, P0, n);
            t.clear_answers();
            no_tokens(t, "declined");
            exile_it(t, s);
            t.answer_yes(P0, true);
            let s = etb(t, P0, n);
            t.clear_answers();
            let x = made1(t, P0, "Treasure artifact +1");
            only_asked(t, P0);
            assert!(t.on_battlefield(d), "it's only chosen");
            treasure(t, x);
            exile_it(t, s);
            exile_it(t, d);
            let c = t.hand(P0, "Shivan Dragon");
            let c2 = t.hand(P0, "Shivan Dragon");
            let bears = t.hand(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(c)]);
            etb(t, P0, n);
            made1(t, P0, "Treasure artifact +1");
            offered_choice(t, &[obj(c), obj(c2)], &[obj(bears)]);
            assert_eq!(t.zone(c), Zone::Hand(P0));
            let revealed = |x: ObjectId| {
                let is = |e: &Event| matches!(e, Event::Custom { name, obj, .. } if name == "revealed" && *obj == Some(x));
                t.g.turn_events.iter().any(is)
            };
            assert_eq!([c, c2].map(revealed), [true, false], "revealed from hand");
        }),
    ]);
}

#[test]
fn enters_and_attaches_a_role_or_targets_a_player() {
    cr!("603.6a", "111.1", "115.1");
    cases(&[
        // "When this creature enters, create a Cursed Role token attached to target creature
        // you control."
        ("Spiteful Hexmage", |t, n| {
            cr!("111.10j", "303.7a", "704.5z");
            ruling!(
                "Spiteful Hexmage",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Role token won't be created."
            );
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(g)]);
            let h = etb(t, P0, n);
            offered_targets(t, &[obj(g), obj(h)], &[obj(theirs), obj(ring)]);
            let r = made1(t, P0, "Aura Role enchantment with enchant +1 named Cursed");
            role_on(t, r, g);
            assert_eq!((t.pt(g), t.pt(h)), ((1, 1), (3, 2)));
            another_enters(t, "Grizzly Bears");
            // Another Role on it: the older one is put into the graveyard.
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, n);
            let r2 = made1(t, P0, "Aura Role enchantment with enchant +1 named Cursed");
            assert!(r2 != r && !t.on_battlefield(r));
            t.answer_targets(P0, &[obj(g)]);
            t.enter(P0, n);
            t.settle();
            bounce(t, g);
            no_tokens(t, "the target is gone");
        }),
        // "When Syr Armont enters, create a Monster Role token attached to another target
        // creature you control. Enchanted creatures you control get +1/+1."
        ("Syr Armont, the Redeemer", |t, n| {
            cr!("111.10k", "303.7a", "704.5z");
            ruling!(
                "Syr Armont, the Redeemer",
                "A permanent can have multiple Roles attached to it if each one is controlled by a different player."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let b2 = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, "Spiteful Hexmage");
            assert_eq!(t.pt(b), (1, 1));
            my_next_main(t);
            t.answer_targets(P0, &[obj(b)]);
            let a = etb(t, P0, n);
            another_enters(t, "Grizzly Bears");
            let no = [a, theirs, ring].map(obj);
            offered_targets(t, &[obj(b), obj(b2)], &no);
            // The Monster Role replaces the Cursed one.
            let r = made1(t, P0, "Aura Role enchantment with enchant +1 named Monster");
            role_on(t, r, b);
            assert_eq!(t.pt(b), (4, 4), "the Role's +1/+1 and Syr Armont's");
            assert!(kw(t, b, K::Trample));
            // An opponent's Role stays on it as well.
            let m = t.battlefield(P1, "Control Magic");
            assert!(t.g.attach(m, obj(b)));
            t.g.recompute();
            t.answer_targets(P1, &[obj(b)]);
            etb(t, P1, "Spiteful Hexmage");
            assert!(t.on_battlefield(r), "each controlled by a different player");
            assert_eq!(t.named_on_battlefield("Cursed").len(), 1);
        }),
        // "When The Sentry enters, target opponent creates The Void, a legendary 5/5 black
        // Horror Villain creature token with flying, indestructible, and 'The Void attacks each
        // combat if able.'"
        ("The Sentry, Golden Guardian", |t, n| {
            cr!("508.1d");
            *t = TestGame::new(3);
            t.answer_targets(P0, &[pl(P2)]);
            etb(t, P0, n);
            offered_targets(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            assert_eq!((ntok(t, P0), ntok(t, P1), created(t)), (0, 0, 1));
            let other = t.battlefield(P2, "Hill Giant");
            let v = made1(
                t,
                P2,
                "legendary 5/5 black Horror Villain creature with flying, indestructible +1 named The Void",
            );
            kill(t, v);
            assert!(t.on_battlefield(v), "indestructible");
            t.advance_to(P2, Step::PrecombatMain);
            t.advance_to(P2, Step::EndOfCombat);
            assert!(tapped(t, v), "it attacks if able");
            assert!(!tapped(t, other), "only The Void has to");
            assert_eq!(t.life(P0) + t.life(P1), 35);
        }),
        // "When this creature enters, target opponent creates four 1/1 blue Faerie creature
        // tokens with flying."
        ("Hunted Troll", |t, n| {
            *t = TestGame::new(3);
            t.answer_targets(P0, &[pl(P2)]);
            etb(t, P0, n);
            offered_targets(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            made(t, P2, 4, "1/1 blue Faerie creature with flying");
            assert_eq!((ntok(t, P0), ntok(t, P1)), (0, 0));
        }),
        // "When this Equipment enters, target opponent creates two 0/2 green Plant creature
        // tokens with defender."
        ("Dowsing Dagger // Lost Vale", |t, n| {
            cr!("702.3b");
            *t = TestGame::new(3);
            t.answer_targets(P0, &[pl(P2)]);
            etb(t, P0, n);
            offered_targets(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            made(t, P2, 2, "0/2 green Plant creature with defender");
            assert_eq!((ntok(t, P0), ntok(t, P1)), (0, 0));
        }),
        // "When this creature enters, target opponent may have you create two Lander tokens. If
        // they don't, put two +1/+1 counters on this creature."
        ("Terrapact Intimidator", |_, n| {
            cr!("608.2d", "111.10u");
            for yes in [true, false] {
                let mut t = TestGame::new(3);
                t.answer_targets(P0, &[pl(P2)]);
                t.answer_yes(P2, yes);
                let c = etb(&mut t, P0, n);
                offered_targets(&t, &[pl(P1), pl(P2)], &[pl(P0)]);
                assert_eq!([P0, P1, P2].map(|p| yes_asked(&t, p)), [0, 0, 1]);
                assert_eq!((ntok(&t, P1), ntok(&t, P2)), (0, 0));
                if yes {
                    let ts = made(&t, P0, 2, "Lander artifact +1");
                    assert_eq!(t.pt(c), (2, 1));
                    lander(&mut t, ts[0]);
                } else {
                    no_tokens(&t, "they don't");
                    assert_eq!(t.counters(c, "+1/+1"), 2);
                }
            }
        }),
        // "When this creature enters, target player creates a 1/1 white and black Inkling
        // creature token with flying. Then if an opponent controls more creatures than you,
        // this creature becomes prepared."
        ("Emeritus of Truce // Swords to Plowshares", |t, n| {
            cr!("608.2c");
            const INKLING: &str = "1/1 white and black Inkling creature with flying";
            // P1 controls one creature and gets another: more than P0's one (and two
            // artifacts). P2 has more as well.
            *t = TestGame::new(3);
            t.battlefield(P1, "Grizzly Bears");
            t.lands(P2, "Grizzly Bears", 3);
            t.lands(P0, "Sol Ring", 2);
            for p2 in [true, false] {
                let mut t = fork(t);
                if !p2 {
                    for c in t.named_on_battlefield("Grizzly Bears") {
                        if t.obj_now(c).controller == P2 {
                            exile_it(&mut t, c);
                        }
                    }
                }
                t.answer_targets(P0, &[pl(P1)]);
                let e = etb(&mut t, P0, n);
                offered_targets(&t, &[pl(P0), pl(P1), pl(P2)], &[obj(e)]);
                made1(&t, P1, INKLING);
                assert!(
                    t.obj_now(e).prepared.is_some(),
                    "2 to 1, counting the token"
                );
            }
            // P0 gets the token: two creatures each.
            let mut t = TestGame::new(2);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[pl(P0)]);
            let e = etb(&mut t, P0, n);
            made1(&t, P0, INKLING);
            assert!(t.obj_now(e).prepared.is_none(), "2 to 2");
        }),
    ]);
}
