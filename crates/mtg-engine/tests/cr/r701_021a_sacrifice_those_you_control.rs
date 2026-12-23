//! CR 701.21a: a player can't sacrifice a permanent they don't control. "Sacrifice those
//! tokens at the beginning of the next end step" sacrifices the ones its controller controls
//! then: one that another player controls stays, and doesn't keep the others (CR 609.3: an
//! effect does as much as possible).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Casts `name` from P0's hand with enough lands of each type, and resolves the stack.
fn cast(t: &mut TestGame, name: &str, x: i64, targets: &[ObjectId]) {
    for l in ["Swamp", "Mountain"] {
        t.lands(P0, l, 7);
    }
    let c = t.hand(P0, name);
    let ts: Vec<Entity> = targets.iter().map(|o| Entity::Object(*o)).collect();
    t.cast(P0, c).x(x).targets(&ts).go();
    t.resolve_all();
}

/// The tokens on the battlefield that `p` controls.
fn tokens(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    (t.g.battlefield.iter().copied())
        .filter(|id| t.obj_now(*id).is_token() && t.obj_now(*id).controller == p)
        .collect()
}

/// P1 gains control of `id` with Mind Control. Returns the Aura.
fn mind_control(t: &mut TestGame, id: ObjectId) -> ObjectId {
    let a = t.battlefield(P1, "Mind Control");
    assert!(t.g.attach(a, Entity::Object(id)));
    t.settle();
    assert_eq!(t.obj_now(id).controller, P1);
    a
}

#[test]
fn a_token_another_player_controls_stays_and_the_others_are_sacrificed() {
    // Thatcher Revolt: "Create three 1/1 red Human creature tokens with haste. Sacrifice those
    // tokens at the beginning of the next end step."
    cr!("701.21a", "609.3", "603.7c");
    let mut t = TestGame::new(2);
    cast(&mut t, "Thatcher Revolt", 0, &[]);
    let [a, b, c] = tokens(&t, P0)[..] else {
        panic!("three tokens")
    };
    let aura = mind_control(&mut t, a);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(a), "P1 controls it");
    assert!(!t.on_battlefield(b) && !t.on_battlefield(c));
    // P0 regains control of it, too late.
    t.g.move_object(aura, Zone::Graveyard(P1), events::MoveCause::Destroy, None);
    t.settle();
    assert_eq!(t.obj_now(a).controller, P0);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(a));

    // One that died while P1 controlled it doesn't keep the others either.
    let mut t = TestGame::new(2);
    cast(&mut t, "Thatcher Revolt", 0, &[]);
    let ts = tokens(&t, P0);
    mind_control(&mut t, ts[0]);
    t.g.destroy(ts[0], None);
    t.settle();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty() && tokens(&t, P1).is_empty());
}

#[test]
fn a_returned_creature_another_player_controls_stays_and_the_others_are_sacrificed() {
    cr!("701.21a", "609.3", "603.7c");
    // "Return X target creature cards from your graveyard to the battlefield. Sacrifice those
    // creatures at the beginning of the next end step."
    ruling!(
        "Wake the Dead",
        "If you don’t sacrifice one or more of those creatures at that time (perhaps because another player gained control of them), the ability won’t try to make you sacrifice them on future turns."
    );
    let mut t = TestGame::new(2);
    let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|m| t.graveyard(P0, m));
    t.set_step(P1, Step::BeginningOfCombat);
    cast(&mut t, "Wake the Dead", 2, &[a, b]);
    let [a, b] = [a, b].map(|id| t.g.current(id));
    assert!(t.on_battlefield(a) && t.on_battlefield(b));
    mind_control(&mut t, a);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(a) && !t.on_battlefield(b));

    // "Return all Mount and Vehicle cards from your graveyard to the battlefield. Sacrifice
    // them at the beginning of the next end step. Vehicles you control become artifact
    // creatures until end of turn."
    let mut t = TestGame::new(2);
    let [a, b] = ["Smuggler's Copter", "Aradara Express"].map(|m| t.graveyard(P0, m));
    cast(&mut t, "Push the Limit", 0, &[]);
    let [a, b] = [a, b].map(|id| t.g.current(id));
    mind_control(&mut t, b);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(a) && t.on_battlefield(b));
}

#[test]
fn sacrifice_it_is_about_each_of_the_tokens_created() {
    cr!("701.21a", "609.3", "614.1a");
    // "{T}: Create a token that's a copy of target nonlegendary creature you control, except
    // it has haste. Sacrifice it at the beginning of the next end step."
    ruling!(
        "Kiki-Jiki, Mirror Breaker",
        "If Kiki-Jiki's ability creates multiple tokens due to a replacement effect (such as the one Doubling Season creates), you'll sacrifice each of them."
    );
    ruling!(
        "Anointed Procession",
        "If the effect creating the tokens instructs you to do something with those tokens at a later time, like exiling them at the end of combat, you’ll do that for all the tokens."
    );
    for stolen in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Doubling Season");
        let kiki = t.battlefield(P0, "Kiki-Jiki, Mirror Breaker");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.activate(P0, kiki, 0, &[Entity::Object(bears)])
            .expect("{T}");
        t.resolve_all();
        let [a, b] = tokens(&t, P0)[..] else {
            panic!("two tokens")
        };
        if stolen {
            mind_control(&mut t, a);
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!((t.on_battlefield(a), t.on_battlefield(b)), (stolen, false));
        assert!(t.on_battlefield(bears));

        // "At the beginning of combat on your turn, ... create an X/1 red Phyrexian Horror
        // creature token with trample and haste ... Sacrifice that token at the beginning of
        // the next end step."
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Anointed Procession");
        t.battlefield(P0, "Urabrask's Forge");
        t.set_step(P0, Step::PrecombatMain);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
        let [a, b] = tokens(&t, P0)[..] else {
            panic!("two tokens")
        };
        if stolen {
            mind_control(&mut t, b);
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!((t.on_battlefield(a), t.on_battlefield(b)), (false, stolen));
    }
}

#[test]
fn if_you_do_depends_on_the_delayed_sacrifice() {
    // Spinal Embrace: "Untap target creature you don't control and gain control of it. It gains
    // haste until end of turn. At the beginning of the next end step, sacrifice it. If you do,
    // you gain life equal to its toughness."
    cr!("701.21a", "603.7c", "608.2h");
    for back in [false, true] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.lands(P0, "Island", 7);
        t.set_step(P0, Step::BeginningOfCombat);
        cast(&mut t, "Spinal Embrace", 0, &[wurm]);
        assert_eq!(t.obj_now(wurm).controller, P0);
        if back {
            mind_control(&mut t, wurm);
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.on_battlefield(wurm), back);
        assert_eq!(t.life(P0), if back { 20 } else { 24 });
    }
}
