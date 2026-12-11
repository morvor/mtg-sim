//! verified-gap-2 (chunk D): activated abilities that exile target permanents (or the
//! permanent itself, the enchanted creature, all of a kind), and flicker abilities that
//! exile a permanent and return it (at once or at the beginning of the next end step).
//! Each row checks the object is in exile (a new object, CR 400.7), the decoys of each
//! target restriction, each cost and restriction, and for a return: the new object on the
//! battlefield under the controller the text names, its counters, and tokens ceasing to
//! exist.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2d_exile_target() {
    cr!("602.2", "406.2", "115.1c");
    let rows: &[Row] = &[
        ("Lawbringer", || {
            // "{T}, Sacrifice this creature: Exile target red creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lawbringer");
            let giant = t.battlefield(P1, "Hill Giant");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let harvest = t.battlefield(P1, "Shivan Harvest");
            exiles(&mut t, P0, s, "red creature", giant, &[], &[bear, harvest]);
            in_yard(&t, s, P0);
        }),
        ("Lieutenant Kirtar", || {
            // "{1}{W}, Sacrifice Lieutenant Kirtar: Exile target attacking creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lieutenant Kirtar");
            pay(&mut t, P0, "1W");
            let a = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            declare(&mut t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            exiles(&mut t, P0, s, "attacking creature", a, &[], &[home]);
            in_yard(&t, s, P0);
        }),
        ("Avenger en-Dal", || {
            // "{2}{W}, {T}, Discard a card: Exile target attacking creature. Its
            // controller gains life equal to its toughness."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Avenger en-Dal");
            pay(&mut t, P0, "2W");
            let a = owned_by(&mut t, P0, P1, "Siege Mastodon");
            let home = t.battlefield(P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            declare(&mut t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert!(
                refused(&mut t, P0, s, "attacking creature", &[ob(a)]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            exiles(&mut t, P0, s, "attacking creature", a, &[], &[home]);
            in_yard(&t, c, P0);
            lives(&t, &[20, 25]);
        }),
        ("Brittle Effigy", || {
            // "{4}, {T}, Exile this artifact: Exile target creature."
            ruling!(
                "Brittle Effigy",
                "Brittle Effigy is exiled as a cost to activate its ability"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brittle Effigy");
            pay(&mut t, P0, "4");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            exiles(&mut t, P0, s, "exile target creature", bear, &[], &[stone]);
            exiled(&t, s);
            // The target gone before it resolves: the Effigy stays exiled anyway.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brittle Effigy");
            pay(&mut t, P0, "4");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let pinger = t.battlefield(P1, "Prodigal Sorcerer");
            act(&mut t, P0, s, "exile target creature", &[ob(bear)]).expect("activating");
            exiled(&t, s);
            hit(&mut t, pinger, ob(bear), 2);
            t.resolve_all();
            in_yard(&t, bear, P1);
            exiled(&t, s);
        }),
        ("Kaya, Bane of the Dead", || {
            // "−3: Exile target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kaya, Bane of the Dead");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            exiles(&mut t, P0, s, "exile target creature", bear, &[], &[stone]);
            assert_eq!(t.counters(s, "loyalty"), 4, "7 - 3");
        }),
        ("Amulet of Unmaking", || {
            // "{5}, {T}, Exile this artifact: Exile target artifact, creature, or land.
            // Activate only as a sorcery." Each, in its own game.
            for i in 0..3 {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Amulet of Unmaking");
                pay(&mut t, P0, "5");
                let ts = [
                    t.battlefield(P1, "Mind Stone"),
                    t.battlefield(P1, "Grizzly Bears"),
                    t.battlefield(P1, "Forest"),
                ];
                let anthem = t.battlefield(P1, "Glorious Anthem");
                if i == 0 {
                    p1_turn(&mut t);
                    assert!(
                        refused(&mut t, P0, s, "artifact, creature, or land", &[ob(ts[0])]),
                        "only as a sorcery"
                    );
                    p0_main(&mut t);
                }
                let also: Vec<ObjectId> = (0..3).filter(|j| *j != i).map(|j| ts[j]).collect();
                exiles(
                    &mut t,
                    P0,
                    s,
                    "artifact, creature, or land",
                    ts[i],
                    &also,
                    &[anthem],
                );
                exiled(&t, s);
            }
        }),
        ("Hanged Executioner", || {
            // "{3}{W}, Exile this creature: Exile target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hanged Executioner");
            pay(&mut t, P0, "3W");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            exiles(&mut t, P0, s, "exile target creature", bear, &[], &[stone]);
            exiled(&t, s);
        }),
        ("Haywire Mite", || {
            // "{G}, Sacrifice this creature: Exile target noncreature artifact or
            // noncreature enchantment."
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Haywire Mite");
                pay(&mut t, P0, "G");
                let stone = t.battlefield(P1, "Mind Stone");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let memnite = t.battlefield(P1, "Memnite");
                let satyr = t.battlefield(P1, "Boon Satyr");
                let (target, also) = if ench {
                    (anthem, stone)
                } else {
                    (stone, anthem)
                };
                exiles(
                    &mut t,
                    P0,
                    s,
                    "noncreature artifact",
                    target,
                    &[also],
                    &[memnite, satyr],
                );
                in_yard(&t, s, P0);
                lives(&t, &[22, 20]);
            }
        }),
        ("Catapult Master", || {
            // "Tap five untapped Soldiers you control: Exile target creature." It can tap
            // itself and summoning-sick Soldiers.
            ruling!(
                "Catapult Master",
                "(including this creature) to pay the cost of the ability"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Catapult Master");
            let mut soldiers = vec![s];
            for _ in 0..3 {
                soldiers.push(t.battlefield(P0, "Squire"));
            }
            let tapped = t.battlefield(P0, "Squire");
            tap1(&mut t, tapped);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Squire");
            let target = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "exile target creature", &[ob(target)]),
                "four untapped Soldiers"
            );
            soldiers.push(t.battlefield_sick(P0, "Squire"));
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &soldiers);
            exiles(
                &mut t,
                P0,
                s,
                "exile target creature",
                target,
                &[],
                &[stone],
            );
            chose_among(&t, s, &soldiers, &[tapped, bear, theirs]);
            assert!(all_tapped(&t, &soldiers));
            assert!(!is_tapped(&t, bear) && !is_tapped(&t, theirs));
        }),
        ("Karlov of the Ghost Council", || {
            // "{W}{B}, Remove six +1/+1 counters from Karlov: Exile target creature."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Karlov of the Ghost Council", "+1/+1", 5);
            pay(&mut t, P0, "WB");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            // Another creature of P0's with six: not "from Karlov".
            let other = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 6);
            assert!(
                refused(&mut t, P0, s, "exile target creature", &[ob(bear)]),
                "five counters on Karlov"
            );
            add_counters(&mut t, s, "+1/+1", 2);
            exiles(
                &mut t,
                P0,
                s,
                "exile target creature",
                bear,
                &[s, other],
                &[stone],
            );
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, other, &[("+1/+1", 6)]);
        }),
        ("Triad of Fates", || {
            // "{B}, {T}: Exile target creature that has a fate counter on it. Its
            // controller draws two cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Triad of Fates");
            pay(&mut t, P0, "B");
            let fated = owned_by(&mut t, P0, P1, "Grizzly Bears");
            add_counters(&mut t, fated, "fate", 1);
            let other = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            let stone = with_counters(&mut t, P1, "Mind Stone", "fate", 1);
            exiles(
                &mut t,
                P0,
                s,
                "draws two cards",
                fated,
                &[],
                &[other, stone],
            );
            hands(&t, &[0, 2]);
        }),
        ("Undead Slayer", || {
            // "{W}, {T}: Exile target Skeleton, Vampire, or Zombie." Each, in its own game.
            for want in ["Drudge Skeletons", "Sengir Vampire", "Walking Corpse"] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Undead Slayer");
                pay(&mut t, P0, "W");
                let target = t.battlefield(P1, want);
                let decoy = t.battlefield(P1, "Dauthi Slayer");
                exiles(
                    &mut t,
                    P0,
                    s,
                    "skeleton, vampire, or zombie",
                    target,
                    &[],
                    &[decoy],
                );
            }
        }),
        ("Silverchase Fox", || {
            // "{1}{W}, Sacrifice this creature: Exile target enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silverchase Fox");
            pay(&mut t, P0, "1W");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            exiles(&mut t, P0, s, "target enchantment", anthem, &[], &[stone]);
            in_yard(&t, s, P0);
        }),
        ("The Wanderer", || {
            // "−2: Exile target creature with power 4 or greater."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Wanderer");
            let angel = t.battlefield(P1, "Serra Angel");
            let giant = t.battlefield(P1, "Hill Giant");
            // An uncrewed Vehicle (printed 4/3) isn't a creature: no power (CR 208.3).
            let freighter = t.battlefield(P1, "Renegade Freighter");
            exiles(
                &mut t,
                P0,
                s,
                "power 4 or greater",
                angel,
                &[],
                &[giant, freighter],
            );
            assert_eq!(t.counters(s, "loyalty"), 3, "5 - 2");
        }),
        ("Legacy Weapon", || {
            // "{W}{U}{B}{R}{G}: Exile target permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Legacy Weapon");
            pay(&mut t, P0, "WUBRG");
            let land = t.battlefield(P1, "Strip Mine");
            let bear = t.battlefield(P1, "Grizzly Bears");
            exiles(
                &mut t,
                P0,
                s,
                "exile target permanent",
                land,
                &[bear, s],
                &[],
            );
        }),
        ("Ivory Gargoyle", || {
            // "{4}{W}: Exile this creature." Exiled, it doesn't die: its "when this
            // creature dies" ability doesn't bring it back.
            ruling!(
                "Ivory Gargoyle",
                "The second ability can be activated only if Ivory Gargoyle is on the battlefield."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ivory Gargoyle");
            let in_gy = t.graveyard(P0, "Ivory Gargoyle");
            pay(&mut t, P0, "4W");
            assert!(
                refused(&mut t, P0, in_gy, "exile ~", &[]),
                "in the graveyard"
            );
            run(&mut t, P0, s, "exile ~", &[]);
            exiled(&t, s);
            to_end_step(&mut t);
            exiled(&t, s);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_exile_enchanted_and_groups() {
    cr!("602.2", "406.2");
    let rows: &[Row] = &[
        ("Choking Restraints", || {
            // "{3}{W}{W}, Sacrifice this Aura: Exile enchanted creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Choking Restraints");
            pay(&mut t, P0, "3WW");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, bear);
            let other = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "exile enchanted", &[]);
            exiled(&t, bear);
            in_yard(&t, s, P0);
            kept(&t, &[other]);
        }),
        ("Candletrap", || {
            // "Coven — {2}{W}, Sacrifice this Aura: Exile enchanted creature. Activate
            // only if you control three or more creatures with different powers."
            ruling!(
                "Candletrap",
                "A 1/1 creature, a 2/1 creature, and another 2/1 creature aren't three creatures with different powers"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Candletrap");
            pay(&mut t, P0, "2W");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, bear);
            t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P0, "Savannah Lions");
            t.battlefield(P0, "Savannah Lions");
            t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "exile enchanted", &[]),
                "powers 1, 2, 2 (P1's 3 doesn't count)"
            );
            t.battlefield(P0, "Hill Giant");
            run(&mut t, P0, s, "exile enchanted", &[]);
            exiled(&t, bear);
            in_yard(&t, s, P0);
        }),
        ("Spiral into Solitude", || {
            // "{1}{W}, Blight 1, Sacrifice this Aura: Exile enchanted creature." (Blight 1:
            // put a -1/-1 counter on a creature you control.)
            ruling!(
                "Spiral into Solitude",
                "If you can't place -1/-1 counters on any creatures you control"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spiral into Solitude");
            pay(&mut t, P0, "1W");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, bear);
            assert!(
                refused(&mut t, P0, s, "exile enchanted", &[]),
                "no creature of P0's to blight"
            );
            let mine = t.battlefield(P0, "Hill Giant");
            choose(&mut t, P0, &[mine]);
            run(&mut t, P0, s, "exile enchanted", &[]);
            exiled(&t, bear);
            in_yard(&t, s, P0);
            has_counters(&t, mine, &[("-1/-1", 1)]);
        }),
        ("Perilous Vault", || {
            // "{5}, {T}, Exile this artifact: Exile all nonland permanents."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Perilous Vault");
            pay(&mut t, P0, "5");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            let tok = predef(&mut t, P1, "Treasure");
            let land = t.battlefield(P1, "Forest");
            run(&mut t, P0, s, "all nonland", &[]);
            for id in [s, mine, anthem, stone] {
                exiled(&t, id);
            }
            token_gone(&t, tok);
            kept(&t, &[land]);
        }),
        ("Major Teroh", || {
            // "{3}{W}{W}, Sacrifice Major Teroh: Exile all black creatures."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Major Teroh");
            pay(&mut t, P0, "3WW");
            let mine = t.battlefield(P0, "Walking Corpse");
            let theirs = t.battlefield(P1, "Sengir Vampire");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let crypt = t.battlefield(P1, "Gate to Phyrexia");
            run(&mut t, P0, s, "all black creatures", &[]);
            exiled(&t, mine);
            exiled(&t, theirs);
            in_yard(&t, s, P0);
            kept(&t, &[bear, crypt]);
        }),
        ("City of Shadows", || {
            // "{T}, Exile a creature you control: Put a storage counter on this land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "City of Shadows");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "storage counter", &[]),
                "no creature"
            );
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "storage counter", &[]);
            chose_among(&t, bear, &[bear], &[stone, theirs]);
            exiled(&t, bear);
            has_counters(&t, s, &[("storage", 1)]);
            assert!(is_tapped(&t, s));
        }),
        ("Dark Maze", || {
            // "{0}: This creature can attack this turn as though it didn't have defender.
            // Exile it at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dark Maze");
            let other = t.battlefield(P0, "Dark Maze");
            run(&mut t, P0, s, "as though it didn't have defender", &[]);
            declare(&mut t, &[(s, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert!(t.g.is_attacking(s), "it may attack");
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            kept(&t, &[s]);
            to_end_step(&mut t);
            exiled(&t, s);
            kept(&t, &[other]);
            // Without the ability, defender stops it.
            let mut t = TestGame::new(2);
            let other = t.battlefield(P0, "Dark Maze");
            declare(&mut t, &[(other, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert!(!t.g.is_attacking(other), "defender");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_exile_and_return() {
    cr!("602.2", "400.7", "603.7a", "110.2", "704.5m");
    let rows: &[Row] = &[
        ("Lilysplash Mentor", || {
            // "{1}{G}{U}: Exile another target creature you control, then return it to the
            // battlefield under its owner's control with a +1/+1 counter on it. Activate
            // only as a sorcery." P1's creature returns to P1; its Aura goes to the
            // graveyard; a token doesn't come back.
            ruling!(
                "Lilysplash Mentor",
                "If a token is exiled this way, it will cease to exist and won't return to the battlefield."
            );
            ruling!(
                "Lilysplash Mentor",
                "Auras attached to the exiled permanent will be put into their owners' graveyards"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lilysplash Mentor");
            pay(&mut t, P0, "1GU1GU");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let aura = t.battlefield(P0, "Rancor");
            attach(&mut t, aura, bear);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let tok = token(&mut t, P0, "Hill Giant");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "exile another target", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "exile another target", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, tok], &[s, theirs, stone]);
            t.resolve_all();
            assert!(t.on_battlefield(bear), "returned");
            assert_eq!(t.obj_now(bear).controller, P1, "under its owner's control");
            has_counters(&t, bear, &[("+1/+1", 1)]);
            assert!(!t.on_battlefield(aura), "Rancor fell off");
            run(&mut t, P0, s, "exile another target", &[ob(tok)]);
            token_gone(&t, tok);
        }),
        ("Nephalia Smuggler", || {
            // "{3}{U}, {T}: Exile another target creature you control, then return that
            // card to the battlefield under your control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nephalia Smuggler");
            pay(&mut t, P0, "3U");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "exile another target", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[s, theirs, stone]);
            let old_id = t.g.current(bear);
            t.resolve_all();
            assert!(t.on_battlefield(bear));
            assert_ne!(t.g.current(bear), old_id, "a new object");
            assert_eq!(t.obj_now(bear).controller, P0, "under P0's control");
            assert_eq!(t.obj_now(bear).owner, P1);
        }),
        ("Mistmeadow Witch", || {
            // "{2}{W}{U}: Exile target creature. Return that card to the battlefield under
            // its owner's control at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mistmeadow Witch");
            pay(&mut t, P0, "2WU");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            exiles(&mut t, P0, s, "exile target creature", bear, &[], &[stone]);
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            exiled(&t, bear);
            to_end_step(&mut t);
            assert!(t.on_battlefield(bear));
            assert_eq!(t.obj_now(bear).controller, P1, "its owner's control");
        }),
        ("Elrond, Moon-Reader", || {
            // "{5}{U}{U}: Exile up to two other target nonland permanents you control.
            // Return those cards to the battlefield under their owner's control at the
            // beginning of the next end step."
            ruling!(
                "Elrond, Moon-Reader",
                "If a token is exiled this way, it will cease to exist and will not return to the battlefield."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elrond, Moon-Reader");
            pay(&mut t, P0, "5UU");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let tok = predef(&mut t, P0, "Treasure");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mind Stone");
            t.answer_targets(P0, &[ob(bear), ob(tok)]);
            act(&mut t, P0, s, "up to two other", &[]).expect("activating");
            offers(&t, P0, &[bear, tok], &[s, land, theirs]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            exiled(&t, bear);
            token_gone(&t, tok);
            to_end_step(&mut t);
            assert!(t.on_battlefield(bear));
            assert_eq!(t.obj_now(bear).controller, P1);
            assert!(toks(&t, P0).is_empty(), "the Treasure doesn't come back");
        }),
        ("Gilraen, Dúnedain Protector", || {
            // "{2}, {T}: Exile another target creature you control. You may return that
            // card to the battlefield under its owner's control. If you don't, at the
            // beginning of the next end step, return that card to the battlefield under
            // its owner's control with a vigilance counter and a lifelink counter on it."
            for now in [true, false] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Gilraen, Dúnedain Protector");
                pay(&mut t, P0, "2");
                let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                let stone = t.battlefield(P0, "Mind Stone");
                t.answer_yes(P0, now);
                act(&mut t, P0, s, "exile another target", &[ob(bear)]).expect("activating");
                offers(&t, P0, &[bear], &[s, theirs, stone]);
                t.resolve_all();
                if now {
                    assert!(t.on_battlefield(bear), "returned at once");
                    assert_eq!(t.obj_now(bear).controller, P1);
                    has_counters(&t, bear, &[]);
                } else {
                    exiled(&t, bear);
                    t.advance_to(P0, Step::PostcombatMain);
                    t.resolve_all();
                    exiled(&t, bear);
                    to_end_step(&mut t);
                    assert!(t.on_battlefield(bear));
                    assert_eq!(t.obj_now(bear).controller, P1);
                    has_counters(&t, bear, &[("lifelink", 1), ("vigilance", 1)]);
                    assert!(has_all(&t, bear, &[K::Vigilance, K::Lifelink]));
                }
            }
        }),
        ("Identity Echo", || {
            // "{3}{R}: Exile target creature or planeswalker you control. Reveal cards from
            // the top of your library until you reveal a creature or planeswalker card. Put
            // that card onto the battlefield and the rest on the bottom of your library in
            // a random order. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Identity Echo");
            pay(&mut t, P0, "3R3R");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let walker = t.battlefield(P0, "Vraska the Unseen");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Forest", "Lightning Bolt", "Hill Giant"]);
            p1_turn(&mut t);
            assert!(
                refused(
                    &mut t,
                    P0,
                    s,
                    "creature or planeswalker you control",
                    &[ob(bear)]
                ),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(
                &mut t,
                P0,
                s,
                "creature or planeswalker you control",
                &[ob(bear)],
            )
            .expect("activating");
            offers(&t, P0, &[bear, walker], &[stone, theirs]);
            t.resolve_all();
            exiled(&t, bear);
            assert!(
                t.on_battlefield(top[2]),
                "Hill Giant put onto the battlefield"
            );
            assert_eq!(t.obj_now(top[2]).controller, P0);
            assert!(revealed(&t, "Lightning Bolt"));
            let bottom = bottom_n(&t, P0, 2);
            assert!(bottom.contains(&t.g.current(top[0])) && bottom.contains(&t.g.current(top[1])));
            assert!(!order_asked(&t, P0), "random order");
            // A planeswalker card stops the reveal too.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Identity Echo");
            pay(&mut t, P0, "3R");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Forest", "Vraska the Unseen", "Hill Giant"]);
            run(
                &mut t,
                P0,
                s,
                "creature or planeswalker you control",
                &[ob(bear)],
            );
            exiled(&t, bear);
            assert!(t.on_battlefield(top[1]), "Vraska put onto the battlefield");
            assert_eq!(t.zone(top[2]), Zone::Library(P0));
            assert_eq!(bottom_n(&t, P0, 1), vec![t.g.current(top[0])]);
        }),
    ];
    run_rows(rows);
}
