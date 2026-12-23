//! Structure-coverage tests (item `verified-gap-5`): static abilities that give a permanent
//! an ability that creates tokens — Auras on creatures and lands, Equipment, a station
//! symbol, a Background, "Planeswalkers you control have ..." — each alone keeping a
//! round-trip card from being verified. Each case checks who has the ability and the other
//! bonuses (and who doesn't), uses it, and shows it's gone once the source is.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_spell_tokens::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

use Color::{Blue, Green, White};
use KeywordKind as K;

/// Whether `id` has an activated ability whose text contains `text`.
fn has_act(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    t.g.recompute();
    t.obj_now(id).chars.abilities.iter().any(|a| {
        matches!(a.kind, AbilityKind::Activated(_)) && a.text.to_lowercase().contains(text)
    })
}

/// P1 attacks P0 with `attackers` on P1's next turn; combat runs to its end step.
fn p1_swings(t: &mut TestGame, attackers: &[ObjectId]) {
    t.advance_to(P1, Step::PrecombatMain);
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &a);
    t.advance_to(P1, Step::DeclareAttackers);
    assert_eq!(
        t.g.combat.as_ref().unwrap().attackers.len(),
        attackers.len()
    );
    t.resolve_all();
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
}

#[test]
fn an_aura_giving_a_creature_a_token_trigger() {
    cr!("303.4", "613.1f", "613.4c", "111.2", "510.2", "508.3a");
    cases(&[
        // "Enchanted creature gets +2/+2 and has first strike and 'Whenever this creature
        // deals combat damage to a player, create a 1/1 white Human Soldier creature
        // token.'"
        ("Commanding Presence", |t, n| {
            let soldier = || tok(&["Human", "Soldier"], (1, 1), &[White], &[]);
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let aura = on(t, n, b);
            assert_eq!((pt(t, b), pt(t, other)), ((4, 4), (2, 2)));
            works(t, b, &[K::FirstStrike]);
            assert!(!kw(t, other, K::FirstStrike));
            swing(t, &[(b, pl(P1)), (other, pl(P1))], &[]);
            assert_eq!(t.life(P1), 14);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 0), "enchanted creature");
            toks(t, P0, 1, soldier());
            // Damage to a blocker only.
            my_next_main(t);
            let w = t.battlefield(P1, "Wall of Ice");
            swing(t, &[(b, pl(P1))], &[(w, b)]);
            assert_eq!((damage(t, w), t.life(P1)), (4, 14));
            assert_eq!(ntok(t, P0), 1, "to a player");
            // The Aura gone.
            my_next_main(t);
            kill(t, aura);
            assert_eq!(pt(t, b), (2, 2));
            assert!(!kw(t, b, K::FirstStrike));
            swing(t, &[(b, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0)), (12, 1));
            // On an opponent's creature: its controller creates the token.
            let mut t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            on(&mut t, n, g);
            p1_swings(&mut t, &[g]);
            assert_eq!(t.life(P0), 15);
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
            toks(&mut t, P1, 1, soldier());
        }),
        // "Enchanted creature gets +0/+3 and has 'Whenever this creature attacks, create a
        // Food token.'"
        ("Creeping Crystal Coating", |t, n| {
            cr!("111.10b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let aura = on(t, n, b);
            assert_eq!((pt(t, b), pt(t, other)), ((2, 5), (2, 2)));
            declared(t, &[other]);
            assert_eq!(ntok(t, P0), 0, "enchanted creature");
            my_next_main(t);
            declared(t, &[b]);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 0), "as it attacks");
            let f = predefined(t, P0, 1, "Food")[0];
            eat(t, f);
            my_next_main(t);
            kill(t, aura);
            assert_eq!(pt(t, b), (2, 2));
            declared(t, &[b]);
            assert_eq!(ntok(t, P0), 0);
            // On an opponent's creature: its controller creates the token.
            let mut t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            on(&mut t, n, g);
            p1_swings(&mut t, &[g]);
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
            predefined(&t, P1, 1, "Food");
        }),
        // "Enchanted creature has menace and 'Whenever this creature deals combat damage to
        // a player, create a Treasure token.'"
        ("Sticky Fingers", |t, n| {
            cr!("111.10a", "702.111b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let aura = on(t, n, b);
            assert_eq!(pt(t, b), (2, 2));
            assert!(kw(t, b, K::Menace) && !kw(t, other, K::Menace));
            // One creature can't block it.
            let w = t.battlefield(P1, "Wall of Ice");
            swing(t, &[(b, pl(P1)), (other, pl(P1))], &[(w, b)]);
            assert_eq!((damage(t, w), t.life(P1)), (0, 15));
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 0), "enchanted creature");
            let tr = predefined(t, P0, 1, "Treasure")[0];
            spend_treasure(t, tr);
            // Two can: no damage to a player.
            my_next_main(t);
            let w2 = t.battlefield(P1, "Wall of Ice");
            swing(t, &[(b, pl(P1))], &[(w, b), (w2, b)]);
            assert_eq!((damage(t, w) + damage(t, w2), t.life(P1)), (2, 15));
            assert_eq!(ntok(t, P0), 0, "to a player");
            my_next_main(t);
            kill(t, aura);
            assert!(!kw(t, b, K::Menace));
            swing(t, &[(b, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0)), (13, 0));
            // On an opponent's creature: its controller creates the token.
            let mut t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            on(&mut t, n, g);
            p1_swings(&mut t, &[g]);
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
            predefined(&t, P1, 1, "Treasure");
        }),
    ]);
}

#[test]
fn an_aura_giving_a_land_a_token_ability() {
    cr!("303.4", "602.2", "613.1f", "111.2");
    cases(&[
        // "Enchanted land has '{G}{U}, {T}: Create a 2/2 green and blue Drake creature token
        // with flying.'"
        ("Leafdrake Roost", |t, n| {
            let l = t.battlefield(P0, "Island");
            let other = t.battlefield(P0, "Swamp");
            let aura = on(t, n, l);
            assert!(has_act(t, l, "create") && !has_act(t, other, "create"));
            // {G} and {T}: the Island can't pay {U} for itself.
            mana(t, P0, "G");
            assert!(act(t, P0, l, "create", &[]).is_err(), "{{G}}{{U}}");
            assert!(!tapped(t, l));
            mana(t, P0, "U");
            act(t, P0, l, "create", &[]).expect("the granted ability");
            assert!(tapped(t, l));
            assert_eq!(untapped_lands(t, P0), 1, "only the Swamp is left");
            assert_eq!(ntok(t, P0), 0, "it uses the stack");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1);
            toks(
                t,
                P0,
                1,
                tok(&["Drake"], (2, 2), &[Blue, Green], &[K::Flying]),
            );
            kill(t, aura);
            assert!(!has_act(t, l, "create") && t.on_battlefield(l));
        }),
        // "Enchanted land has '{T}: Create a 5/5 green Beast creature token with trample.'"
        ("Spawning Grounds", |t, n| {
            let l = t.battlefield(P0, "Island");
            let other = t.battlefield(P0, "Forest");
            let aura = on(t, n, l);
            assert!(has_act(t, l, "create") && !has_act(t, other, "create"));
            act(t, P0, l, "create", &[]).expect("the granted ability");
            assert!(tapped(t, l) && !tapped(t, other), "{{T}}");
            assert!(act(t, P0, l, "create", &[]).is_err(), "already tapped");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1);
            toks(t, P0, 1, tok(&["Beast"], (5, 5), &[Green], &[K::Trample]));
            kill(t, aura);
            assert!(!has_act(t, l, "create") && t.on_battlefield(l));
        }),
        // "Enchanted land has '{T}: Create a 1/1 green Squirrel creature token.'"
        ("Squirrel Nest", |t, n| {
            let squirrel = || tok(&["Squirrel"], (1, 1), &[Green], &[]);
            let l = t.battlefield(P0, "Island");
            let other = t.battlefield(P0, "Forest");
            let aura = on(t, n, l);
            assert!(has_act(t, l, "create") && !has_act(t, other, "create"));
            act(t, P0, l, "create", &[]).expect("the granted ability");
            assert!(tapped(t, l) && !tapped(t, other), "{{T}}");
            assert!(act(t, P0, l, "create", &[]).is_err(), "already tapped");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1);
            toks(t, P0, 1, squirrel());
            kill(t, aura);
            assert!(!has_act(t, l, "create") && t.on_battlefield(l));
            // On an opponent's land: only its controller can activate it, for themselves.
            let mut t = TestGame::new(2);
            let l = t.battlefield(P1, "Island");
            on(&mut t, n, l);
            assert!(act(&mut t, P0, l, "create", &[]).is_err());
            act(&mut t, P1, l, "create", &[]).expect("its controller");
            t.resolve_all();
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
            toks(&mut t, P1, 1, squirrel());
        }),
    ]);
}

#[test]
fn equipment_giving_a_token_trigger() {
    cr!("301.5", "613.1f", "613.4c", "508.3a", "120.3");
    cases(&[
        // "Equipped creature gets +1/+1 and has trample and 'Whenever this creature deals
        // combat damage to a player or planeswalker, create that many Treasure tokens.'"
        ("The Reaver Cleaver", |t, n| {
            cr!("111.10a", "702.19b");
            let g = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, g);
            assert_eq!((pt(t, g), pt(t, other)), ((4, 4), (2, 2)));
            assert!(kw(t, g, K::Trample) && !kw(t, other, K::Trample));
            swing(t, &[(g, pl(P1)), (other, pl(P1))], &[]);
            assert_eq!(t.life(P1), 14);
            assert_eq!(ntok(t, P1), 0);
            assert_eq!(ntok(t, P0), 4, "only the Giant's damage");
            let tr = predefined(t, P0, 4, "Treasure")[0];
            spend_treasure(t, tr);
            // Blocked by a 1/1: three tramples over.
            my_next_main(t);
            let m = t.battlefield(P1, "Memnite");
            swing(t, &[(g, pl(P1))], &[(m, g)]);
            assert!(!t.on_battlefield(m));
            assert_eq!((t.life(P1), ntok(t, P0)), (11, 6), "damage to the player");
            // A planeswalker.
            my_next_main(t);
            let jace = t.battlefield(P1, "Jace Beleren");
            t.g.add_counters(obj(jace), "loyalty", 4, None);
            swing(t, &[(g, obj(jace))], &[]);
            assert_eq!((t.counters(jace, "loyalty"), t.life(P1)), (3, 11));
            assert_eq!(ntok(t, P0), 10);
            // Without the Equipment.
            my_next_main(t);
            kill(t, e);
            assert_eq!(pt(t, g), (3, 3));
            assert!(!kw(t, g, K::Trample));
            swing(t, &[(g, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0)), (8, 10));
        }),
        // "Equipped creature gets +1/+1 and has 'Whenever this creature attacks, create a
        // Treasure token.'"
        ("Diamond Pick-Axe", |t, n| {
            cr!("111.10a");
            let g = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, g);
            assert_eq!((pt(t, g), pt(t, other)), ((4, 4), (2, 2)));
            declared(t, &[other]);
            assert_eq!(ntok(t, P0), 0, "equipped creature");
            my_next_main(t);
            declared(t, &[g, other]);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 0), "as it attacks");
            let tr = predefined(t, P0, 1, "Treasure")[0];
            spend_treasure(t, tr);
            // Indestructible: it leaves by being exiled.
            my_next_main(t);
            kill(t, e);
            assert!(t.on_battlefield(e));
            t.g.move_object(
                e,
                mtg_engine::object::Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            assert_eq!(pt(t, g), (3, 3));
            declared(t, &[g]);
            assert_eq!(ntok(t, P0), 0);
        }),
        // "Equipped creature gets +1/+0 and has 'Whenever this creature deals combat damage,
        // create a Blood token.'"
        ("Ceremonial Knife", |t, n| {
            cr!("111.10g");
            let s = t.battlefield(P0, "Prodigal Sorcerer");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, s);
            assert_eq!((pt(t, s), pt(t, other)), ((2, 1), (2, 2)));
            // Noncombat damage.
            t.activate(P0, s, 0, &[pl(P1)]).unwrap();
            t.resolve_all();
            assert_eq!((t.life(P1), ntok(t, P0)), (19, 0), "combat damage");
            // Combat damage to a player.
            my_next_main(t);
            swing(t, &[(s, pl(P1)), (other, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0), ntok(t, P1)), (15, 1, 0));
            // Combat damage to a creature.
            my_next_main(t);
            let w = t.battlefield(P1, "Kami of Old Stone");
            t.g.add_counters(obj(s), "+1/+1", 1, None);
            swing(t, &[(s, pl(P1))], &[(w, s)]);
            assert_eq!((damage(t, w), t.life(P1)), (3, 15));
            let bs = predefined(t, P0, 2, "Blood");
            assert_eq!(ntok(t, P0), 2);
            // "{1}, {T}, Discard a card, Sacrifice this token: Draw a card."
            t.g.players[0].mana_pool.empty();
            let h = t.hand(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(h)]);
            for l in mana(t, P0, "1") {
                t.g.tap(l);
                assert!(t.activate(P0, bs[0], 0, &[]).is_err(), "it costs {{1}}");
                t.g.untap(l);
            }
            let k = t.hand_size(P0);
            t.activate(P0, bs[0], 0, &[]).expect("the Blood's ability");
            assert!(!t.on_battlefield(bs[0]) && t.in_graveyard(P0, "Hill Giant"));
            assert_eq!(t.hand_size(P0), k - 1);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), k);
            // Without the Equipment.
            my_next_main(t);
            kill(t, e);
            assert_eq!(pt(t, s), (2, 2), "1/1 with a counter");
            swing(t, &[(s, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0)), (13, 1));
        }),
    ]);
}

#[test]
fn a_station_symbol_with_a_token_ability() {
    cr!("722.2a", "702.184a", "602.2", "611.2c", "514.2");
    cases(&[
        // "12+ | {1}{R}, {T}, Sacrifice a land: Create a 2/2 colorless Robot artifact
        // creature token, then creatures you control get +1/+0 and gain haste until end of
        // turn."
        ("Kavaron, Memorial World", |t, n| {
            let k = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Mox Ruby");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            t.g.tap(ring);
            t.g.add_counters(obj(k), "charge", 11, None);
            assert!(!has_act(t, k, "robot"), "11 charge counters");
            let m = t.battlefield(P0, "Memnite");
            t.answer_choose(P0, &[obj(m)]);
            act(t, P0, k, "station", &[]).expect("station");
            t.resolve_all();
            assert_eq!(t.counters(k, "charge"), 12);
            assert!(has_act(t, k, "robot"), "12 charge counters");
            let ls = mana(t, P0, "1R");
            let spare = t.battlefield(P0, "Forest");
            t.g.tap(spare);
            t.g.tap(ls[0]);
            assert!(act(t, P0, k, "robot", &[]).is_err(), "it costs {{1}}{{R}}");
            t.g.untap(ls[0]);
            t.clear_answers();
            t.answer_choose(P0, &[obj(spare)]);
            act(t, P0, k, "robot", &[]).expect("the ability");
            let o = last_offered(t);
            assert!(o.contains(&obj(spare)) && o.contains(&obj(ls[1])));
            assert!(!o.contains(&obj(b)) && !o.contains(&obj(ring)), "a land");
            assert!(!t.on_battlefield(spare) && tapped(t, k));
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1);
            let r = toks(
                t,
                P0,
                1,
                tok(&["Robot"], (3, 2), &[], &[K::Haste]).artifact(),
            )[0];
            assert_eq!((pt(t, b), pt(t, theirs)), ((3, 2), (2, 2)));
            assert!(kw(t, b, K::Haste) && !kw(t, theirs, K::Haste));
            assert!(!kw(t, ring, K::Haste), "not a creature");
            crewed_later(t, copter);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert!(pt(t, late) == (2, 2) && !kw(t, late, K::Haste));
            swing(t, &[(r, pl(P1))], &[]);
            assert_eq!(t.life(P1), 17, "haste");
            after_turn(t);
            assert_eq!((pt(t, r), pt(t, b)), ((2, 2), (2, 2)));
            assert!(!kw(t, r, K::Haste) && !kw(t, b, K::Haste));
            // Fewer than 12 again: the ability is gone.
            t.g.remove_counters(obj(k), "charge", 1);
            assert!(!has_act(t, k, "robot"));
        }),
    ]);
}

#[test]
fn a_background_giving_commander_creatures_a_token_trigger() {
    cr!("903.3", "603.2c", "613.1f", "510.2", "111.2");
    cases(&[
        // "Commander creatures you own have 'Whenever one or more nontoken creatures you
        // control deal combat damage to a player, you create a 1/1 blue Faerie Dragon
        // creature token with flying.'"
        ("Feywild Visitor", |t, n| {
            let dragon = || tok(&["Faerie", "Dragon"], (1, 1), &[Blue], &[K::Flying]);
            fn commander(t: &mut TestGame, id: ObjectId) {
                t.g.objects[id.0 as usize].is_commander = true;
                t.g.dirty = true;
            }
            let v = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let their = t.battlefield(P1, "Isamaru, Hound of Konda");
            commander(t, their);
            // The Background is a commander too, but no creature.
            ruling!(
                "Feywild Visitor",
                "If a card refers to a commander creature you own, a Background won't usually be counted or included for that effect."
            );
            commander(t, v);
            // No commander creature of yours: nothing (and P1's isn't yours).
            swing(t, &[(a, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0), ntok(t, P1)), (18, 0, 0));
            p1_swings(t, &[their]);
            assert_eq!((t.life(P0), ntok(t, P0), ntok(t, P1)), (18, 0, 0));
            t.advance_to(P0, Step::PrecombatMain);
            let c = t.battlefield(P0, "Yargle, Glutton of Urborg");
            commander(t, c);
            // One or more: one trigger; the commander itself needn't attack.
            swing(t, &[(a, pl(P1)), (b, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0), ntok(t, P1)), (13, 1, 0));
            let d = toks(t, P0, 1, dragon())[0];
            // A token alone; and a nontoken creature that's blocked.
            my_next_main(t);
            let w = t.battlefield(P1, "Kami of Old Stone");
            swing(t, &[(d, pl(P1)), (a, pl(P1))], &[(w, a)]);
            assert_eq!((t.life(P1), damage(t, w)), (12, 2));
            assert_eq!(ntok(t, P0), 1, "nontoken creatures, to a player");
            // Two commander creatures: each has the ability.
            ruling!(
                "Feywild Visitor",
                "you own more than one commander creature, each of them will have that ability"
            );
            my_next_main(t);
            let c2 = t.battlefield(P0, "Isamaru, Hound of Konda");
            commander(t, c2);
            swing(t, &[(a, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0)), (10, 3));
            toks(t, P0, 3, dragon());
            // Without the Background.
            my_next_main(t);
            kill(t, v);
            swing(t, &[(a, pl(P1))], &[]);
            assert_eq!((t.life(P1), ntok(t, P0)), (8, 3));
            // A commander creature you own that P1 controls has it too: P1's creatures count
            // and P1 creates the token.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            let c = t.battlefield(P0, "Yargle, Glutton of Urborg");
            commander(&mut t, c);
            t.g.objects[c.0 as usize].controller = P1;
            t.g.objects[c.0 as usize].base_controller = P1;
            let g = t.battlefield(P1, "Hill Giant");
            p1_swings(&mut t, &[g]);
            assert_eq!(t.life(P0), 17);
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
            toks(&mut t, P1, 1, dragon());
            // Two players dealt combat damage at once: it triggers for each (CR 603.2c).
            let mut t = TestGame::new(3);
            t.battlefield(P0, n);
            let c = t.battlefield(P0, "Yargle, Glutton of Urborg");
            commander(&mut t, c);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            swing(&mut t, &[(a, pl(P1)), (b, pl(P2))], &[]);
            assert_eq!((t.life(P1), t.life(P2)), (18, 17));
            toks(&mut t, P0, 2, dragon());
        }),
    ]);
}

#[test]
fn planeswalkers_you_control_have_a_token_ability() {
    cr!("606.3", "606.4", "606.6", "613.1f", "111.3");
    cases(&[
        // "Planeswalkers you control have '[−2]: Create a 2/2 colorless Wizard Soldier
        // creature token named Cadet. Surveil 1.'"
        ("Way of the Healer", |t, n| {
            cr!("701.25a", "701.71a");
            let cadet = || tok(&["Wizard", "Soldier"], (2, 2), &[], &[]).named("Cadet");
            // Entering, it makes a Jace token: a planeswalker you control.
            let w = t.enter(P0, n);
            t.resolve_all();
            let j = tokens(t, P0, "Jace")[0];
            assert_eq!(t.counters(j, "loyalty"), 5);
            let jace = t.battlefield(P0, "Jace Beleren");
            let theirs = t.battlefield(P1, "Jace Beleren");
            let bears = t.battlefield(P0, "Grizzly Bears");
            assert!(has_act(t, j, "cadet") && has_act(t, jace, "cadet"));
            assert!(!has_act(t, theirs, "cadet") && !has_act(t, bears, "cadet"));
            act(t, P0, jace, "cadet", &[]).expect("the granted ability");
            assert_eq!(t.counters(jace, "loyalty"), 1, "[−2]");
            assert_eq!(surveils(t).len(), 0);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2);
            toks(t, P0, 1, cadet());
            assert_eq!(surveils(t), vec![1]);
            act(t, P0, j, "cadet", &[]).expect("the token's");
            t.resolve_all();
            assert_eq!(t.counters(j, "loyalty"), 3);
            toks(t, P0, 2, cadet());
            assert!(act(t, P0, j, "cadet", &[]).is_err(), "once each turn");
            my_next_main(t);
            assert!(act(t, P0, jace, "cadet", &[]).is_err(), "one loyalty");
            kill(t, w);
            assert!(!has_act(t, j, "cadet") && !has_act(t, jace, "cadet"));
        }),
        // "Planeswalkers you control have '[−4]: Create a 4/4 green Beast creature token with
        // trample.'"
        ("Way of the Wildspeaker", |t, n| {
            let beast = || tok(&["Beast"], (4, 4), &[Green], &[K::Trample]);
            let w = t.battlefield(P0, n);
            let jace = t.battlefield(P0, "Jace Beleren");
            let theirs = t.battlefield(P1, "Jace Beleren");
            t.g.add_counters(obj(theirs), "loyalty", 4, None);
            assert!(has_act(t, jace, "beast") && !has_act(t, theirs, "beast"));
            assert!(act(t, P0, jace, "beast", &[]).is_err(), "three loyalty");
            t.g.add_counters(obj(jace), "loyalty", 2, None);
            act(t, P0, jace, "beast", &[]).expect("five loyalty");
            assert_eq!(t.counters(jace, "loyalty"), 1, "[−4]");
            t.resolve_all();
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 0));
            toks(t, P0, 1, beast());
            t.g.add_counters(obj(jace), "loyalty", 4, None);
            assert!(act(t, P0, jace, "beast", &[]).is_err(), "once each turn");
            kill(t, w);
            assert!(!has_act(t, jace, "beast"));
        }),
        // "Planeswalkers you control have '[−2]: You may sacrifice a creature. If you do,
        // create a 4/4 green Beast creature token with trample.'"
        ("Way of the Deathbringer", |t, n| {
            cr!("118.12", "701.21a");
            let beast = || tok(&["Beast"], (4, 4), &[Green], &[K::Trample]);
            let w = t.battlefield(P0, n);
            let jace = t.battlefield(P0, "Jace Beleren");
            t.g.add_counters(obj(jace), "loyalty", 4, None);
            let theirs = t.battlefield(P1, "Jace Beleren");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Memnite");
            let ring = t.battlefield(P0, "Sol Ring");
            let foe = t.battlefield(P1, "Grizzly Bears");
            assert!(has_act(t, jace, "beast") && !has_act(t, theirs, "beast"));
            // Declined.
            t.answer_yes(P0, false);
            act(t, P0, jace, "beast", &[]).expect("the granted ability");
            assert_eq!(t.counters(jace, "loyalty"), 5, "[−2]");
            t.resolve_all();
            let asked = |t: &TestGame| {
                t.asked()
                    .iter()
                    .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
                    .count()
            };
            assert_eq!(asked(t), 1, "you may");
            assert!(t.on_battlefield(a) && t.on_battlefield(b));
            assert_eq!(ntok(t, P0), 0, "if you do");
            // Accepted.
            my_next_main(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(b)]);
            act(t, P0, jace, "beast", &[]).unwrap();
            assert!(t.on_battlefield(b), "sacrificed as it resolves");
            t.resolve_all();
            let o = last_offered(t);
            assert!(o.contains(&obj(a)) && o.contains(&obj(b)));
            assert!(!o.contains(&obj(ring)) && !o.contains(&obj(foe)));
            assert!(was_sacrificed(t, P0, b) && t.on_battlefield(a));
            assert_eq!((ntok(t, P0), t.counters(jace, "loyalty")), (1, 3));
            let d = toks(t, P0, 1, beast())[0];
            // No creature to sacrifice.
            my_next_main(t);
            t.g.move_object(
                d,
                mtg_engine::object::Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            kill(t, a);
            t.answer_yes(P0, true);
            act(t, P0, jace, "beast", &[]).unwrap();
            t.resolve_all();
            assert_eq!((ntok(t, P0), t.counters(jace, "loyalty")), (0, 1));
            t.clear_answers();
            kill(t, w);
            assert!(!has_act(t, jace, "beast"));
        }),
    ]);
}
