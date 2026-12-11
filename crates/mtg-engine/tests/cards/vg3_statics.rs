//! Structure-coverage tests (item `verified-gap-3`): static abilities — evasion and
//! blocking restrictions, keyword grants, power/toughness changes, type and color changes
//! and cost changes — each alone keeping a round-trip card from being verified. Each case
//! checks the affected objects and a decoy each filter must leave alone. Evasion is checked
//! with the engine's blocking rules during a real declare-attackers step.

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// P0 declares `attackers` attacking P1; stops in the declare attackers step.
fn p0_declared(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

/// P1 declares `attackers` attacking P0; stops in the declare attackers step.
fn p1_declared(t: &mut TestGame, attackers: &[ObjectId]) {
    t.set_step(P1, Step::PrecombatMain);
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &a);
    t.advance_to(P1, Step::DeclareAttackers);
    t.resolve_all();
}

/// Whether casting `name` from P0's hand with exactly the lands that pay its mana cost
/// plus `extra` Wastes succeeds.
fn castable(name: &str, setup: fn(&mut TestGame), extra: usize) -> bool {
    let mut t = TestGame::new(2);
    setup(&mut t);
    let c = pay(&mut t, P0, name);
    t.lands(P0, "Wastes", extra);
    t.cast(P0, c).try_go().is_ok()
}

#[test]
fn statics_blocking_restrictions_and_evasion() {
    cr!("509.1b", "604.2", "702.14c");
    cases(&[
        // "Beasts can't block."
        ("Frenetic Raptor", |t, n| {
            t.battlefield(P0, n);
            let beast = t.battlefield(P1, "Leopard-Spotted Jiao");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert!(!t.g.can_block_at_all(beast));
            assert!(t.g.can_block_at_all(b));
        }),
        // "This creature can't block Humans."
        ("Hunted Ghoul", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.battlefield(P1, "Elite Vanguard");
            let b = t.battlefield(P1, "Grizzly Bears");
            p1_declared(t, &[h, b]);
            assert!(!t.g.can_block(c, h));
            assert!(t.g.can_block(c, b));
        }),
        // "Black creatures can't block."
        ("Razorjaw Oni", |t, n| {
            t.battlefield(P0, n);
            let k = t.battlefield(P1, "Dross Crocodile");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert!(!t.g.can_block_at_all(k));
            assert!(t.g.can_block_at_all(b));
        }),
        // "This creature can't be blocked by tokens."
        ("Duskwatch Hunter", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P1, "Attended Knight");
            let tok = all_tokens(t, P1)[0];
            let k = t.named_on_battlefield("Attended Knight")[0];
            let other = t.battlefield(P0, "Grizzly Bears");
            p0_declared(t, &[c, other]);
            assert!(!t.g.can_block(tok, c));
            assert!(t.g.can_block(k, c));
            assert!(t.g.can_block(tok, other));
        }),
        // "This creature can't block black creatures."
        ("Gibbering Hyenas", |t, n| {
            let c = t.battlefield(P0, n);
            let k = t.battlefield(P1, "Dross Crocodile");
            let b = t.battlefield(P1, "Grizzly Bears");
            p1_declared(t, &[k, b]);
            assert!(!t.g.can_block(c, k));
            assert!(t.g.can_block(c, b));
        }),
        // "All creatures have forestwalk."
        ("Lumbering Satyr", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Island");
            p0_declared(t, &[a]);
            assert!(t.g.can_block(blocker, a), "no Forest");
            t.battlefield(P1, "Forest");
            assert!(!t.g.can_block(blocker, a), "forestwalk");
            assert!(kw(t, blocker, KeywordKind::Landwalk), "all creatures");
        }),
        // "White creatures have plainswalk."
        ("Aysen Highway", |t, n| {
            t.battlefield(P0, n);
            let w = t.battlefield(P0, "Savannah Lions");
            let g = t.battlefield(P0, "Grizzly Bears");
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Forest");
            p0_declared(t, &[w, g]);
            assert!(t.g.can_block(blocker, w), "no Plains");
            t.battlefield(P1, "Plains");
            assert!(!t.g.can_block(blocker, w));
            assert!(t.g.can_block(blocker, g), "not white");
        }),
        // "Green creatures have forestwalk."
        ("Hidden Path", |t, n| {
            t.battlefield(P0, n);
            let g = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Raging Goblin");
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Mountain");
            p0_declared(t, &[g, r]);
            assert!(t.g.can_block(blocker, g), "no Forest");
            t.battlefield(P1, "Forest");
            assert!(!t.g.can_block(blocker, g));
            assert!(t.g.can_block(blocker, r), "not green");
        }),
        // "Enchanted creature has islandwalk."
        ("Fishliver Oil", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Forest");
            p0_declared(t, &[a, o]);
            assert!(t.g.can_block(blocker, a), "no Island");
            t.battlefield(P1, "Island");
            assert!(!t.g.can_block(blocker, a));
            assert!(t.g.can_block(blocker, o));
        }),
        // "Enchanted creature has mountainwalk."
        ("Burrowing", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Island");
            p0_declared(t, &[a]);
            assert!(t.g.can_block(blocker, a), "no Mountain");
            t.battlefield(P1, "Mountain");
            assert!(!t.g.can_block(blocker, a));
        }),
        // "This creature can't block artifact creatures."
        ("Hinterland Drake", |t, n| {
            let c = t.battlefield(P0, n);
            let s = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P1, "Grizzly Bears");
            p1_declared(t, &[s, b]);
            assert!(!t.g.can_block(c, s));
            assert!(t.g.can_block(c, b));
        }),
        // "Creatures you control have skulk."
        ("Behind the Scenes", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let big = t.battlefield(P1, "Hill Giant");
            let small = t.battlefield(P1, "Grizzly Bears");
            assert!(!kw(t, big, KeywordKind::Skulk));
            p0_declared(t, &[a]);
            assert!(!t.g.can_block(big, a), "greater power");
            assert!(t.g.can_block(small, a));
        }),
        // "Creatures without flying have reach."
        ("Chaosphere", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let d = t.battlefield(P1, "Wind Drake");
            assert!(kw(t, b, KeywordKind::Reach));
            assert!(!kw(t, d, KeywordKind::Reach));
        }),
        // "Black creatures can't attack or block."
        ("Light of Day", |t, n| {
            t.battlefield(P0, n);
            let k = t.battlefield(P1, "Dross Crocodile");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Dross Crocodile");
            let g = t.battlefield(P0, "Grizzly Bears");
            assert!(!t.g.can_block_at_all(k));
            assert!(!t.g.can_attack(mine));
            assert!(t.g.can_block_at_all(b));
            assert!(t.g.can_attack(g), "not black");
        }),
        // "This creature can't be blocked by creature tokens."
        ("Rubblebelt Runner", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P1, "Attended Knight");
            let tok = all_tokens(t, P1)[0];
            let k = t.named_on_battlefield("Attended Knight")[0];
            p0_declared(t, &[c]);
            assert!(!t.g.can_block(tok, c));
            assert!(t.g.can_block(k, c));
        }),
        // "Enchanted creature has shadow."
        ("Temporal Isolation", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            let blocker = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, a, KeywordKind::Shadow));
            p0_declared(t, &[a]);
            assert!(!t.g.can_block(blocker, a));
        }),
        // "Enchanted creature has fear."
        ("Fear", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            let blocker = t.battlefield(P1, "Grizzly Bears");
            let black = t.battlefield(P1, "Dross Crocodile");
            p0_declared(t, &[a, o]);
            assert!(!t.g.can_block(blocker, a));
            assert!(t.g.can_block(black, a));
            assert!(t.g.can_block(blocker, o));
        }),
        // "Creatures you control have fear."
        ("Intimidation", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, a, KeywordKind::Fear));
            assert!(!kw(t, theirs, KeywordKind::Fear));
        }),
        // "All Sliver creatures have shadow."
        ("Shadow Sliver", |t, n| {
            t.battlefield(P0, n);
            let s = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, s, KeywordKind::Shadow));
            assert!(!kw(t, b, KeywordKind::Shadow));
        }),
        // "All Sliver creatures have menace."
        ("Two-Headed Sliver", |t, n| {
            t.battlefield(P0, n);
            let s = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, s, KeywordKind::Menace));
            assert!(!kw(t, b, KeywordKind::Menace));
        }),
    ]);
}

#[test]
fn statics_keyword_grants() {
    cr!("604.2", "613.1f", "611.3a");
    cases(&[
        // "All artifacts have shroud."
        ("Hanna's Custody", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P0, "Sol Ring");
            let c = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, a, KeywordKind::Shroud) && kw(t, b, KeywordKind::Shroud));
            assert!(!kw(t, c, KeywordKind::Shroud));
        }),
        // "Auras you control have exalted."
        ("Rashel, Fist of Torm", |t, n| {
            t.battlefield(P0, n);
            let victim = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, "Pacifism", &[obj(victim)]);
            let aura = t.named_on_battlefield("Pacifism")[0];
            assert!(kw(t, aura, KeywordKind::Exalted));
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Pacifism");
            assert!(t.g.attach(theirs, obj(mine)));
            t.g.recompute();
            assert!(!kw(t, theirs, KeywordKind::Exalted), "an opponent's Aura");
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            assert_eq!(t.life(P1), 17, "exalted: +1/+1");
        }),
        // "All Sliver creatures have reach."
        ("Spinneret Sliver", |t, n| {
            t.battlefield(P0, n);
            let s = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, s, KeywordKind::Reach));
            assert!(!kw(t, b, KeywordKind::Reach));
        }),
        // "Creatures you control have reach."
        ("Assemble the Entmoot", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, b, KeywordKind::Reach));
            assert!(!kw(t, theirs, KeywordKind::Reach));
        }),
        // "Enchanted creature has vigilance."
        ("Vigilance", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            attack_p1(t, &[b, o]);
            assert!(!tapped(t, b), "vigilance");
            assert!(tapped(t, o));
        }),
        // "Vehicles you control have flying."
        ("Aeronaut Admiral", |t, n| {
            t.battlefield(P0, n);
            let v = t.battlefield(P0, "Renegade Freighter");
            let theirs = t.battlefield(P1, "Renegade Freighter");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, v, KeywordKind::Flying));
            assert!(!kw(t, theirs, KeywordKind::Flying));
            assert!(!kw(t, b, KeywordKind::Flying));
        }),
        // "Creatures you control have myriad."
        ("Legion Loyalty", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, b, KeywordKind::Myriad));
            assert!(!kw(t, theirs, KeywordKind::Myriad));
        }),
        // "All Sliver creatures have provoke."
        ("Hunter Sliver", |t, n| {
            t.battlefield(P0, n);
            let s = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, s, KeywordKind::Provoke));
            assert!(!kw(t, b, KeywordKind::Provoke));
        }),
        // "Other Dogs you control have unleash."
        ("Tesak, Judith's Hellhound", |t, n| {
            let c = t.battlefield(P0, n);
            let d = t.battlefield(P0, "Thraben Purebloods");
            let theirs = t.battlefield(P1, "Thraben Purebloods");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, d, KeywordKind::Unleash));
            assert!(!kw(t, theirs, KeywordKind::Unleash));
            assert!(!kw(t, b, KeywordKind::Unleash));
            assert!(kw(t, c, KeywordKind::Unleash), "its own printed unleash");
        }),
        // "Other Spiders you control have riot."
        ("Spider-Punk", |t, n| {
            t.battlefield(P0, n);
            let s = t.battlefield(P0, "Giant Spider");
            let theirs = t.battlefield(P1, "Giant Spider");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, s, KeywordKind::Riot));
            assert!(!kw(t, theirs, KeywordKind::Riot));
            assert!(!kw(t, b, KeywordKind::Riot));
        }),
        // "Other Faeries you control have shroud."
        ("Scion of Oona", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Pestermite");
            let theirs = t.battlefield(P1, "Pestermite");
            assert!(kw(t, f, KeywordKind::Shroud));
            assert!(!kw(t, theirs, KeywordKind::Shroud));
            assert!(!kw(t, c, KeywordKind::Shroud), "other");
            assert_eq!(t.pt(f), (3, 2), "its other static");
        }),
        // "This creature has defender as long as it's a Wall."
        ("Mistform Wall", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(kw(t, c, KeywordKind::Defender));
            assert!(!t.g.can_attack(c));
            // Made an Elf (its own ability), it isn't a Wall: no defender.
            t.lands(P0, "Island", 1);
            let elf = types::subtype_lists()
                .creature
                .iter()
                .position(|s| s == "Elf")
                .unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(elf));
            t.activate(P0, c, 0, &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(c).chars.has_subtype("Elf"));
            assert!(!kw(t, c, KeywordKind::Defender), "not a Wall");
            assert!(t.g.can_attack(c));
        }),
        // "Zombie tokens you control have flying."
        ("Eternal Skylord", |t, n| {
            etb(t, P0, n);
            let army = all_tokens(t, P0)[0];
            assert!(t.obj_now(army).chars.has_subtype("Zombie"));
            assert!(kw(t, army, KeywordKind::Flying));
            let z = t.battlefield(P0, "Warpath Ghoul");
            assert!(!kw(t, z, KeywordKind::Flying), "not a token");
            ruling!(
                "Eternal Skylord",
                "These affect any token that happens to be a Zombie"
            );
            dies(t, "Hobbling Zombie");
            let other: Vec<_> = tokens(t, P0, "Zombie")
                .into_iter()
                .filter(|z| *z != army)
                .collect();
            assert_eq!(other.len(), 1);
            assert!(
                kw(t, other[0], KeywordKind::Flying),
                "a Zombie token, not an Army"
            );
            let h = t.battlefield(P1, "Hobbling Zombie");
            kill(t, h);
            let theirs = tokens(t, P1, "Zombie");
            assert_eq!(theirs.len(), 1);
            assert!(!kw(t, theirs[0], KeywordKind::Flying), "an opponent's");
        }),
    ]);
}

#[test]
fn statics_pt_types_colors_and_costs() {
    cr!("604.2", "613.4c", "601.2f");
    cases(&[
        // "White creatures get -1/-1."
        ("Dread of Night", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P1, "Serra Angel");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(a), (3, 3));
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "All Slivers are colorless."
        ("Ghostflame Sliver", |t, n| {
            let c = t.battlefield(P0, n);
            let s = t.battlefield(P1, "Muscle Sliver");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert!(t.obj_now(s).chars.colors.is_colorless());
            assert!(t.obj_now(c).chars.colors.is_colorless());
            assert!(!t.obj_now(b).chars.colors.is_colorless());
        }),
        // "Enchanted creature gets -1/+1."
        ("Defensive Stance", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let o = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (1, 3));
            assert_eq!(t.pt(o), (2, 2));
        }),
        // "During your turn, this creature gets +2/+2."
        ("Wildwood Geist", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(t.pt(c), (5, 5));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.pt(c), (3, 3));
        }),
        // "Creatures with flying get +1/+1."
        ("Serra Aviary", |t, n| {
            t.battlefield(P0, n);
            let d = t.battlefield(P1, "Wind Drake");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(d), (3, 3));
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "Creatures you control get +1/-1."
        ("Flowstone Surge", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(b), (3, 1));
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "Enchanted creature gets +3/+3 and has trample. It's a Demon Spirit."
        ("Oni Possession", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let o = t.obj_now(b);
            assert!(o.chars.has_subtype("Demon") && o.chars.has_subtype("Spirit"));
            assert!(
                !o.chars.has_subtype("Bear"),
                "instead of its other creature types"
            );
            assert_eq!(t.pt(b), (5, 5));
            assert!(kw(t, b, KeywordKind::Trample));
        }),
        // "Sorcery spells cost {3} more to cast."
        ("Squeeze", |_, _| {
            let with = |t: &mut TestGame| {
                t.battlefield(P1, "Squeeze");
            };
            assert!(!castable("Divination", with, 2), "{{3}} more");
            assert!(castable("Divination", with, 3));
            assert!(castable("Opt", with, 0), "an instant");
        }),
        // "Creature spells cost {2} more to cast."
        ("Feroz's Ban", |_, _| {
            let with = |t: &mut TestGame| {
                t.battlefield(P1, "Feroz's Ban");
            };
            assert!(!castable("Grizzly Bears", with, 1));
            assert!(castable("Grizzly Bears", with, 2));
            assert!(castable("Sol Ring", with, 0), "not a creature spell");
        }),
        // "Non-Phyrexian creatures enter tapped."
        ("Phyrexian Censor", |t, n| {
            t.battlefield(P0, n);
            let b = etb(t, P1, "Grizzly Bears");
            let v = etb(t, P1, "Flameborn Viron");
            let r = etb(t, P1, "Sol Ring");
            assert!(tapped(t, b));
            assert!(!tapped(t, v) && !tapped(t, r));
        }),
    ]);
}
