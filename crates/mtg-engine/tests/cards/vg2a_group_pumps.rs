//! verified-gap-2 (chunk A): activated abilities that pump or grant keywords to a group
//! of creatures ("creatures you control", "other creatures you control", "Goblin
//! creatures", "all Zombies", "attacking creatures", "each blocked creature", "legendary
//! creatures you control", "snow creatures you control", "creature tokens you control",
//! "creatures with shadow ... and creatures without shadow ...") or to the enchanted
//! creature. Each row has creatures in and out of the group (another player's, another
//! type, the source itself for "other") and checks each gets exactly its share, with the
//! cost, the activation restriction and the end of the effect (CR 611.2c: the group is
//! fixed when the effect begins; 514.2).

use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2a_creatures_you_control() {
    cr!("602.2", "611.2a", "611.2c", "514.2", "109.5", "118.3", "702.16a");
    let rows: &[Row] = &[
        ("Castle Embereth", || {
            // "{1}{R}{R}, {T}: Creatures you control get +1/+0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Castle Embereth");
            pay(&mut t, P0, "1RR");
            let b = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Savannah Lions");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+0",
                &[],
                &[],
                &[(b, (1, 0)), (l, (1, 0))],
                &[o],
            );
        }),
        ("Maw of the Obzedat", || {
            // "Sacrifice a creature: Creatures you control get +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Maw of the Obzedat");
            let b = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Savannah Lions");
            let o = t.battlefield(P1, "Hill Giant");
            let a = t.battlefield(P0, "Mind Stone");
            t.answer_choose(P0, &[Entity::Object(l)]);
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(b, (1, 1)), (s, (1, 1))],
                &[o],
            );
            assert!(!t.on_battlefield(l), "sacrificed");
            // A creature of yours (the Maw too), not an artifact or the opponent's.
            chose_among(&t, l, &[b, s], &[a, o]);
        }),
        ("Mardu Ascendancy", || {
            // "Sacrifice ~: Creatures you control get +0/+3 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mardu Ascendancy");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(&mut t, P0, s, "+0/+3", &[], &[], &[(b, (0, 3))], &[o]);
            assert!(t.in_graveyard(P0, "Mardu Ascendancy"));
        }),
        ("Assault Formation", || {
            // "{2}{G}: Creatures you control get +0/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Assault Formation");
            pay(&mut t, P0, "2G");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(&mut t, P0, s, "+0/+1", &[], &[], &[(b, (0, 1))], &[o]);
        }),
        ("Oakhame Ranger // Bring Back", || {
            // "{T}: Creatures you control get +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oakhame Ranger");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(b, (1, 1)), (s, (1, 1))],
                &[o],
            );
            assert!(t.obj_now(s).tapped);
        }),
        ("Encampment Keeper", || {
            // "{7}{W}, {T}, Sacrifice ~: Creatures you control get +2/+2 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Encampment Keeper");
            pay(&mut t, P0, "7W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(&mut t, P0, s, "+2/+2", &[], &[], &[(b, (2, 2))], &[o]);
            assert!(t.in_graveyard(P0, "Encampment Keeper"));
        }),
        ("Esquire of the King", || {
            // "{4}{W}, {T}: Creatures you control get +1/+1 until end of turn. This ability
            // costs {2} less to activate if you control a legendary creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Esquire of the King");
            pay(&mut t, P0, "2W");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Jerrard of the Closed Fist");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[]),
                "the opponent's legend"
            );
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(b, (1, 1)), (j, (1, 1))],
                &[o],
            );
        }),
        ("Raff, Weatherlight Stalwart", || {
            // "{3}{W}{W}: Creatures you control get +1/+1 and gain vigilance until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Raff, Weatherlight Stalwart");
            pay(&mut t, P0, "3WW");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "vigilance",
                &[],
                &[K::Vigilance],
                &[(b, (1, 1)), (s, (1, 1))],
                &[o],
            );
        }),
        ("Steadfast Unicorn", || {
            // "{3}{W}: Creatures you control get +1/+1 and gain vigilance until end of
            // turn. Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steadfast Unicorn");
            pay(&mut t, P0, "3W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "vigilance", &[]), "your turn");
            t.set_step(P0, Step::BeginningOfCombat);
            group_effect(
                &mut t,
                P0,
                s,
                "vigilance",
                &[],
                &[K::Vigilance],
                &[(b, (1, 1))],
                &[o],
            );
        }),
        ("Swarm Guildmage", || {
            // "{4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Swarm Guildmage");
            pay(&mut t, P0, "4B");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "menace",
                &[],
                &[K::Menace],
                &[(b, (1, 0)), (s, (1, 0))],
                &[o],
            );
        }),
        ("Myrkul's Invoker", || {
            // "Psychic Blades — {8}: Creatures you control get +2/+0 and gain menace until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myrkul's Invoker");
            pay(&mut t, P0, "8");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "menace",
                &[],
                &[K::Menace],
                &[(b, (2, 0))],
                &[o],
            );
        }),
        ("Cavalier of Flame", || {
            // "{1}{R}: Creatures you control get +1/+0 and gain haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cavalier of Flame");
            pay(&mut t, P0, "1R");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "haste",
                &[],
                &[K::Haste],
                &[(b, (1, 0)), (s, (1, 0))],
                &[o],
            );
        }),
        ("Hakoda, Selfless Commander", || {
            // "Sacrifice Hakoda: Creatures you control get +0/+5 and gain indestructible
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hakoda, Selfless Commander");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "+0/+5",
                &[],
                &[K::Indestructible],
                &[(b, (0, 5))],
                &[o],
            );
            assert!(t.in_graveyard(P0, "Hakoda, Selfless Commander"));
        }),
        ("Spectacular Spider-Man", || {
            // "{1}, Sacrifice ~: Creatures you control gain hexproof and indestructible
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spectacular Spider-Man");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "indestructible",
                &[],
                &[K::Hexproof, K::Indestructible],
                &[(b, (0, 0))],
                &[o],
            );
        }),
        ("Stormcaller's Boon", || {
            // "Sacrifice ~: Creatures you control gain flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stormcaller's Boon");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "flying",
                &[],
                &[K::Flying],
                &[(b, (0, 0))],
                &[o],
            );
            assert!(t.in_graveyard(P0, "Stormcaller's Boon"));
        }),
        ("Skyshaper", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skyshaper");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "flying",
                &[],
                &[K::Flying],
                &[(b, (0, 0))],
                &[o],
            );
        }),
        ("Frostwind Invoker", || {
            // "{8}: Creatures you control gain flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Frostwind Invoker");
            pay(&mut t, P0, "8");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "flying", &[]).unwrap();
            t.resolve_all();
            // The set of creatures is fixed as the effect begins (CR 611.2c).
            ruling!(
                "Frostwind Invoker",
                "Only creatures you control as the activated ability resolves are affected."
            );
            let later = t.battlefield(P0, "Savannah Lions");
            assert!(t.obj_now(b).has_keyword(K::Flying));
            assert!(!t.obj_now(later).has_keyword(K::Flying), "came later");
            assert!(!t.obj_now(o).has_keyword(K::Flying));
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Flying));
        }),
        ("Bitter Reunion", || {
            // "{1}, Sacrifice ~: Creatures you control gain haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bitter Reunion");
            pay(&mut t, P0, "1");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "haste",
                &[],
                &[K::Haste],
                &[(b, (0, 0))],
                &[o],
            );
        }),
        ("Crashing Drawbridge", || {
            // "{T}: Creatures you control gain haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crashing Drawbridge");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "haste",
                &[],
                &[K::Haste],
                &[(b, (0, 0))],
                &[o],
            );
            assert!(t.obj_now(s).tapped);
        }),
        ("Thorin, Company's Leader", || {
            // "{10}: Creatures you control gain double strike until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thorin, Company's Leader");
            pay(&mut t, P0, "10");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "double strike",
                &[],
                &[K::DoubleStrike],
                &[(b, (0, 0)), (s, (0, 0))],
                &[o],
            );
        }),
        ("Boromir, Warden of the Tower", || {
            // "Sacrifice Boromir: Creatures you control gain indestructible until end of
            // turn. The Ring tempts you."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Boromir, Warden of the Tower");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.answer_choose(P0, &[Entity::Object(b)]);
            act(&mut t, P0, s, "indestructible", &[]).unwrap();
            assert!(!t.on_battlefield(s));
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Indestructible));
            assert!(!t.obj_now(o).has_keyword(K::Indestructible));
            assert_eq!(t.g.player(P0).ring_level, 1, "the Ring tempted you");
            assert_eq!(t.g.player(P0).ring_bearer, Some(b));
        }),
        ("Kickoff Celebrations", || {
            // "Max speed — Sacrifice ~: Creatures and Vehicles you control gain haste until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kickoff Celebrations");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let v = t.battlefield_sick(P0, "Honeymoon Hearse");
            let o = t.battlefield(P1, "Hill Giant");
            t.g.players[0].speed = Some(3);
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "haste"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            act(&mut t, P0, s, "haste", &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Haste));
            assert!(t.obj_now(v).has_keyword(K::Haste), "the Vehicle too");
            assert!(!t.obj_now(o).has_keyword(K::Haste));
        }),
        ("Glory", || {
            // "{2}{W}: Choose a color. Creatures you control gain protection from the
            // chosen color until end of turn. Activate only if this card is in your
            // graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glory");
            pay(&mut t, P0, "2W");
            assert!(
                refused(&mut t, P0, s, "protection", &[]),
                "on the battlefield"
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Glory");
            pay(&mut t, P0, "2W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Grizzly Bears");
            color(&mut t, P0, ManaType::R);
            act(&mut t, P0, s, "protection", &[]).unwrap();
            t.resolve_all();
            protection(&mut t, b, &["Hill Giant"], &["Walking Corpse"]);
            assert!(!t.obj_now(o).has_keyword(K::Protection));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_other_creatures_and_types() {
    cr!("602.2", "611.2a", "611.2c", "514.2", "205.3m", "109.5", "602.5d");
    let rows: &[Row] = &[
        ("War Screecher", || {
            // "{5}{W}, {T}: Other creatures you control get +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "War Screecher");
            pay(&mut t, P0, "5W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            t.resolve_all();
            // The set is fixed as the effect begins (CR 611.2c): a creature that comes
            // later doesn't get +1/+1.
            let later = t.battlefield(P0, "Savannah Lions");
            assert_eq!((t.pt(b), t.pt(s), t.pt(o)), ((3, 3), (1, 3), (3, 3)));
            assert_eq!(t.pt(later), (2, 1), "came later");
            next_turn(&mut t);
            assert_eq!(t.pt(b), (2, 2));
        }),
        ("Junkyard Genius", || {
            // "{1}{B}{R}, Sacrifice another creature or artifact: Until end of turn, other
            // creatures you control get +1/+0 and gain menace and haste."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Junkyard Genius");
            pay(&mut t, P0, "1BR");
            t.battlefield(P0, "Bitter Reunion");
            t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "menace", &[]),
                "another creature or artifact of yours: an enchantment won't do"
            );
            let a = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.answer_choose(P0, &[Entity::Object(a)]);
            group_effect(
                &mut t,
                P0,
                s,
                "menace",
                &[],
                &[K::Menace, K::Haste],
                &[(b, (1, 0))],
                &[s, o],
            );
            assert!(!t.on_battlefield(a));
        }),
        ("Agatha of the Vile Cauldron", || {
            // "{4}{R}{G}: Other creatures you control get +1/+1 and gain trample and haste
            // until end of turn." (Agatha's own static makes it cost {X} less, X = her
            // power, 1)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Agatha of the Vile Cauldron");
            let l = pay(&mut t, P0, "3RG");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            group_effect(
                &mut t,
                P0,
                s,
                "trample",
                &[],
                &[K::Trample, K::Haste],
                &[(b, (1, 1))],
                &[s, o],
            );
            assert!(all_tapped(&t, &l));
        }),
        ("Pippin, Warden of Isengard", || {
            // "{T}, Sacrifice four Foods: Other creatures you control get +3/+3 and gain
            // haste until end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pippin, Warden of Isengard");
            let f: Vec<_> = (0..3)
                .map(|_| t.battlefield(P0, "Nutrient Block"))
                .collect();
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            assert!(refused(&mut t, P0, s, "+3/+3", &[]), "three Foods");
            let f4 = t.battlefield(P0, "Nutrient Block");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(refused(&mut t, P0, s, "+3/+3", &[]), "sorcery");
            t.set_step(P0, Step::PrecombatMain);
            group_effect(
                &mut t,
                P0,
                s,
                "+3/+3",
                &[],
                &[K::Haste],
                &[(b, (3, 3))],
                &[s, o],
            );
            assert!(f.iter().chain([&f4]).all(|x| !t.on_battlefield(*x)));
        }),
        ("Faerie Noble", || {
            // "{T}: Other Faerie creatures you control get +1/+0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Faerie Noble");
            let f = t.battlefield(P0, "Maraleaf Pixie");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Maraleaf Pixie");
            group_effect(&mut t, P0, s, "+1/+0", &[], &[], &[(f, (1, 0))], &[s, b, o]);
        }),
        ("Orc General", || {
            // "{T}, Sacrifice another Orc or Goblin: Other Orc creatures get +1/+1 until
            // end of turn." (anyone's Orcs)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orc General");
            let theirs = t.battlefield(P1, "Unyielding Krumar");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Goblin Hero");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[]),
                "no other Orc or Goblin of yours (the General is an Orc itself)"
            );
            let g = t.battlefield(P0, "Goblin Hero");
            let orc = t.battlefield(P0, "Unyielding Krumar");
            t.answer_choose(P0, &[Entity::Object(g)]);
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(orc, (1, 1)), (theirs, (1, 1))],
                &[s, b],
            );
            assert!(!t.on_battlefield(g), "sacrificed the Goblin");
        }),
        ("Goblin Lookout", || {
            // "{T}, Sacrifice a Goblin: Goblin creatures get +2/+0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Lookout");
            let g = t.battlefield(P0, "Goblin Hero");
            let g2 = t.battlefield(P0, "Goblin Cavaliers");
            let theirs = t.battlefield(P1, "Goblin Hero");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(g)]);
            group_effect(
                &mut t,
                P0,
                s,
                "+2/+0",
                &[],
                &[],
                &[(g2, (2, 0)), (theirs, (2, 0)), (s, (2, 0))],
                &[b],
            );
            assert!(!t.on_battlefield(g));
            // Your Goblins (the Lookout too), not the Bears or the opponent's Goblin.
            chose_among(&t, g, &[g2, s], &[b, theirs]);
        }),
        ("Goblin Soothsayer", || {
            // "{R}, {T}, Sacrifice a Goblin: Red creatures get +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Soothsayer");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P0, "Goblin Hero");
            let giant = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(g)]);
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(giant, (1, 1)), (s, (1, 1))],
                &[b],
            );
            assert!(!t.on_battlefield(g));
            // A Goblin (the Soothsayer too), not the Bears or the red Giant.
            chose_among(&t, g, &[s], &[b, giant]);
        }),
        ("Nemata, Grove Guardian", || {
            // "Sacrifice a Saproling: Saproling creatures get +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nemata, Grove Guardian");
            let theirs = t.battlefield(P1, "Shroofus Sproutsire");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[]),
                "no Saproling of yours"
            );
            let sap = token(&mut t, P0, "Shroofus Sproutsire");
            let sap2 = t.battlefield(P0, "Shroofus Sproutsire");
            t.answer_choose(P0, &[Entity::Object(sap)]);
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(sap2, (1, 1)), (theirs, (1, 1))],
                &[s, b],
            );
            assert!(!t.on_battlefield(sap));
        }),
        ("Lord of the Accursed", || {
            // "{1}{B}, {T}: All Zombies gain menace until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lord of the Accursed");
            pay(&mut t, P0, "1B");
            let z = t.battlefield(P0, "Walking Corpse");
            let theirs = t.battlefield(P1, "Walking Corpse");
            let b = t.battlefield(P0, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "menace",
                &[],
                &[K::Menace],
                &[(z, (0, 0)), (theirs, (0, 0)), (s, (0, 0))],
                &[b],
            );
        }),
        ("Sethron, Hurloon General", || {
            // "{2}{B/R}: Minotaurs you control get +1/+0 and gain menace and haste until end
            // of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sethron, Hurloon General");
            pay(&mut t, P0, "2B");
            let m = t.battlefield(P0, "Hurloon Minotaur");
            let theirs = t.battlefield(P1, "Hurloon Minotaur");
            let b = t.battlefield(P0, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "menace",
                &[],
                &[K::Menace, K::Haste],
                &[(m, (1, 0)), (s, (1, 0))],
                &[theirs, b],
            );
        }),
        ("Drey Keeper", || {
            // "{3}{B}: Squirrels you control get +1/+0 and gain menace until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drey Keeper");
            pay(&mut t, P0, "3B");
            let q = t.battlefield(P0, "Krosan Beast");
            let theirs = t.battlefield(P1, "Krosan Beast");
            let b = t.battlefield(P0, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "menace",
                &[],
                &[K::Menace],
                &[(q, (1, 0))],
                &[s, theirs, b],
            );
        }),
        ("Diamond Faerie", || {
            // "{1}{S}: Snow creatures you control get +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Diamond Faerie");
            t.lands(P0, "Wastes", 2);
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[]),
                "{{S}}: no snow source"
            );
            let snow = t.battlefield(P0, "Snow-Covered Forest");
            let y = t.battlefield(P0, "Ohran Yeti");
            let theirs = t.battlefield(P1, "Ohran Yeti");
            let b = t.battlefield(P0, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[],
                &[],
                &[(y, (1, 1)), (s, (1, 1))],
                &[theirs, b],
            );
            assert!(t.obj_now(snow).tapped, "{{S}}");
        }),
        ("Hajar, Loyal Bodyguard", || {
            // "Sacrifice Hajar: Legendary creatures you control get +1/+0 and gain
            // indestructible until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hajar, Loyal Bodyguard");
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            let theirs = t.battlefield(P1, "Jerrard of the Closed Fist");
            let b = t.battlefield(P0, "Grizzly Bears");
            group_effect(
                &mut t,
                P0,
                s,
                "indestructible",
                &[],
                &[K::Indestructible],
                &[(j, (1, 0))],
                &[theirs, b],
            );
        }),
        ("Iizuka the Ruthless", || {
            // "{2}{R}, Sacrifice a Samurai: Samurai creatures you control gain double
            // strike until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Iizuka the Ruthless");
            pay(&mut t, P0, "2R");
            let sam = t.battlefield(P0, "Numai Outcast");
            let sam2 = t.battlefield(P0, "Nezumi Ronin");
            let theirs = t.battlefield(P1, "Nezumi Ronin");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(sam)]);
            group_effect(
                &mut t,
                P0,
                s,
                "double strike",
                &[],
                &[K::DoubleStrike],
                &[(sam2, (0, 0)), (s, (0, 0))],
                &[theirs, b],
            );
            assert!(!t.on_battlefield(sam));
            // Your Samurai (Iizuka too), not the Bears or the opponent's Samurai.
            chose_among(&t, sam, &[sam2, s], &[b, theirs]);
        }),
        ("Akim, the Soaring Wind", || {
            // "{3}{U}{R}{W}: Creature tokens you control gain double strike until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Akim, the Soaring Wind");
            pay(&mut t, P0, "3URW");
            let tok = token(&mut t, P0, "Grizzly Bears");
            let theirs = token(&mut t, P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.resolve_all();
            group_effect(
                &mut t,
                P0,
                s,
                "double strike",
                &[],
                &[K::DoubleStrike],
                &[(tok, (0, 0))],
                &[s, theirs, b],
            );
        }),
        ("The Howling Commandos", || {
            // "{5}: Creatures you control get +1/+1 until end of turn. Soldiers you control
            // gain vigilance until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Howling Commandos");
            pay(&mut t, P0, "5");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Devoted Hero");
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.pt(s), t.pt(b), t.pt(o)), ((4, 2), (3, 3), (1, 2)));
            assert!(t.obj_now(s).has_keyword(K::Vigilance), "a Soldier");
            assert!(!t.obj_now(b).has_keyword(K::Vigilance), "not a Soldier");
            assert!(!t.obj_now(o).has_keyword(K::Vigilance), "not yours");
            next_turn(&mut t);
            assert_eq!(t.pt(b), (2, 2));
            assert!(!t.obj_now(s).has_keyword(K::Vigilance));
        }),
        ("Stronghold Overseer", || {
            // "{B}{B}: Creatures with shadow get +1/+0 until end of turn and creatures
            // without shadow get -1/-0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stronghold Overseer");
            pay(&mut t, P0, "BB");
            let sh = t.battlefield(P1, "Dauthi Slayer");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "shadow", &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.pt(s), t.pt(sh)), ((6, 5), (3, 2)), "with shadow: +1/+0");
            assert_eq!((t.pt(b), t.pt(o)), ((1, 2), (2, 3)), "without: -1/-0");
            next_turn(&mut t);
            assert_eq!((t.pt(sh), t.pt(b)), ((2, 2), (2, 2)));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_combat_groups() {
    cr!("602.2", "611.2a", "611.2c", "514.2", "508.1", "509.1h", "702.142a");
    let rows: &[Row] = &[
        ("Akki Coalflinger", || {
            // "{R}, {T}: Attacking creatures gain first strike until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Akki Coalflinger");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            let o = t.battlefield(P1, "Hill Giant");
            attacking(&mut t, &[b]);
            act(&mut t, P0, s, "first strike", &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::FirstStrike));
            assert!(has_none(&t, idle, &[K::FirstStrike]) && has_none(&t, o, &[K::FirstStrike]));
            // The set is fixed as the effect begins (CR 611.2c): after combat the Bears
            // aren't attacking any more but keep first strike until end of turn.
            t.advance_to(P0, Step::PostcombatMain);
            assert!(!t.g.is_attacking(b));
            assert!(t.obj_now(b).has_keyword(K::FirstStrike), "still");
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::FirstStrike));
        }),
        ("Rabble-Rouser", || {
            // "{R}, {T}: Attacking creatures get +X/+0 until end of turn, where X is ~'s
            // power."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rabble-Rouser");
            add_counters(&mut t, s, "+1/+1", 1);
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            attacking(&mut t, &[b]);
            group_effect(&mut t, P0, s, "+x/+0", &[], &[], &[(b, (2, 0))], &[idle, s]);
        }),
        ("Jazal Goldmane", || {
            // "{3}{W}{W}: Attacking creatures you control get +X/+X until end of turn,
            // where X is the number of attacking creatures."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jazal Goldmane");
            pay(&mut t, P0, "3WW");
            let b = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Savannah Lions");
            let idle = t.battlefield(P0, "Hill Giant");
            attacking(&mut t, &[b, l]);
            group_effect(
                &mut t,
                P0,
                s,
                "+x/+x",
                &[],
                &[],
                &[(b, (2, 2)), (l, (2, 2))],
                &[idle, s],
            );
        }),
        ("Suki, Kyoshi Captain", || {
            // "{3}{W}: Attacking Warriors you control gain double strike until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Suki, Kyoshi Captain");
            pay(&mut t, P0, "3W");
            let w = t.battlefield(P0, "Dromoka Warrior");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Onakke Ogre");
            attacking(&mut t, &[w, b]);
            group_effect(
                &mut t,
                P0,
                s,
                "double strike",
                &[],
                &[K::DoubleStrike],
                &[(w, (0, 0))],
                &[b, idle, s],
            );
        }),
        ("Tattermunge Witch", || {
            // "{R}{G}: Each blocked creature gets +1/+0 and gains trample until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tattermunge Witch");
            pay(&mut t, P0, "RG");
            let b = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Savannah Lions");
            let o = t.battlefield(P1, "Craw Wurm");
            blocked(&mut t, &[b, l], &[(o, b)]);
            group_effect(
                &mut t,
                P0,
                s,
                "trample",
                &[],
                &[K::Trample],
                &[(b, (1, 0))],
                &[l, o, s],
            );
        }),
        ("Battershield Warrior", || {
            // "Boast — {1}{W}: Creatures you control get +1/+1 until end of turn. (Activate
            // only if this creature attacked this turn and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Battershield Warrior");
            pay(&mut t, P0, "1W1W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            assert!(refused(&mut t, P0, s, "+1/+1", &[]), "it hasn't attacked");
            attacking(&mut t, &[s]);
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.pt(s), t.pt(b), t.pt(o)), ((3, 3), (3, 3), (3, 3)));
            assert!(refused(&mut t, P0, s, "+1/+1", &[]), "once each turn");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_enchanted_creature_and_crowns() {
    cr!("602.2", "611.2a", "514.2", "303.4", "702.16a");
    let rows: &[Row] = &[
        ("Armor of Faith", || {
            // "Enchanted creature gets +1/+1. / {W}: Enchanted creature gets +0/+1 until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Armor of Faith");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, b);
            pay(&mut t, P0, "W");
            group_effect(&mut t, P0, s, "+0/+1", &[], &[], &[(b, (0, 1))], &[o]);
            assert_eq!(t.pt(b), (3, 3), "its static bonus stays");
        }),
        ("Holy Armor", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Holy Armor");
            let o = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, o);
            pay(&mut t, P0, "WW");
            group_effect(&mut t, P0, s, "+0/+1", &[], &[], &[(o, (0, 1))], &[b]);
        }),
        ("Flowstone Blade", || {
            // "{R}: Enchanted creature gets +1/-1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flowstone Blade");
            let b = t.battlefield(P0, "Hill Giant");
            let o = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, b);
            pay(&mut t, P0, "R");
            group_effect(&mut t, P0, s, "+1/-1", &[], &[], &[(b, (1, -1))], &[o]);
        }),
        ("Keldon Mantle", || {
            // "{G}: Enchanted creature gains trample until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Keldon Mantle");
            let b = t.battlefield(P0, "Hill Giant");
            let o = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, b);
            pay(&mut t, P0, "G");
            group_effect(
                &mut t,
                P0,
                s,
                "trample",
                &[],
                &[K::Trample],
                &[(b, (0, 0))],
                &[o],
            );
        }),
        ("Crown of Suspicion", || {
            // "Enchanted creature gets +2/-1. / Sacrifice this Aura: Enchanted creature and
            // other creatures that share a creature type with it get +2/-1 until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crown of Suspicion");
            let host = t.battlefield(P1, "Craw Wurm");
            attach(&mut t, s, host);
            let wurm = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(host), (8, 3));
            act(&mut t, P0, s, "+2/-1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(
                t.pt(host),
                (8, 3),
                "the Aura's bonus is gone, the effect's applies"
            );
            assert_eq!(t.pt(wurm), (8, 3), "shares a creature type");
            assert_eq!(t.pt(b), (2, 2), "doesn't");
        }),
        ("Crown of Ascension", || {
            // "Sacrifice this Aura: Enchanted creature and other creatures that share a
            // creature type with it gain flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crown of Ascension");
            let host = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, host);
            let other = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            act(&mut t, P0, s, "flying", &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(host).has_keyword(K::Flying));
            assert!(t.obj_now(other).has_keyword(K::Flying));
            assert!(!t.obj_now(g).has_keyword(K::Flying));
        }),
        ("Crown of Fury", || {
            // "Sacrifice this Aura: Enchanted creature and other creatures that share a
            // creature type with it get +1/+0 and gain first strike until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crown of Fury");
            let host = t.battlefield(P0, "Dromoka Warrior");
            attach(&mut t, s, host);
            let human = t.battlefield(P1, "Warship Scout");
            let g = t.battlefield(P0, "Hill Giant");
            act(&mut t, P0, s, "first strike", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(host), (4, 1));
            assert_eq!(t.pt(human), (3, 1), "a Human too");
            assert!(t.obj_now(human).has_keyword(K::FirstStrike));
            assert_eq!(t.pt(g), (3, 3));
            assert!(!t.obj_now(g).has_keyword(K::FirstStrike));
        }),
        ("Crown of Awe", || {
            // "Sacrifice this Aura: Enchanted creature and other creatures that share a
            // creature type with it gain protection from black and from red until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crown of Awe");
            let host = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, host);
            let other = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            act(&mut t, P0, s, "protection", &[]).unwrap();
            t.resolve_all();
            protection(
                &mut t,
                host,
                &["Walking Corpse", "Goblin Hero"],
                &["Savannah Lions"],
            );
            protection(
                &mut t,
                other,
                &["Walking Corpse", "Goblin Hero"],
                &["Wind Drake"],
            );
            assert!(!t.obj_now(g).has_keyword(K::Protection));
        }),
    ];
    run_rows(rows);
}
