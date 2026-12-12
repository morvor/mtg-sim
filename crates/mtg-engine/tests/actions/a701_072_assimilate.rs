//! CR 701.72: assimilate. (Borg Queen, Perfection Manifest is legal in no format yet, so it
//! stays unsupported in the card pool, docs/DEFERRED.md, but `TestGame` plays it.)

use mtg_engine::ability::*;
use mtg_engine::eval::Ctx;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const QUEEN: &str = "Borg Queen, Perfection Manifest";

fn assimilate(t: &mut TestGame, p: PlayerId, source: Option<ObjectId>, what: ObjectId) {
    let mut ctx = Ctx::new(source, p);
    ctx.targets = vec![vec![Entity::Object(what)]];
    t.g.exec(
        &Effect::KeywordAction {
            action: KeywordAction::Assimilate,
            who: PlayerRef::You,
            what: Sel::Target(0),
            n: Value::c(1),
        },
        &mut ctx,
    );
    t.g.recompute();
    t.g.flush_events();
}

#[test]
fn assimilating_a_card_in_a_graveyard() {
    cr!("701.72", "701.72b");
    // Borg Queen: "Artifact creatures you control get +2/+0. When Borg Queen enters,
    // assimilate target creature card from an opponent's graveyard. (Put it onto the
    // battlefield under your control with a +1/+1 counter. It's a Borg artifact creature
    // and loses all other creature types.)"
    let queen = mtg_engine::card::card(QUEEN);
    assert!(queen.is_fully_supported(), "{:?}", queen.unsupported_text());
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.enter(P0, QUEEN);
    t.resolve_all();
    let b = t.g.current(bears);
    assert_eq!(t.zone(b), Zone::Battlefield);
    let o = t.obj_now(b);
    assert_eq!(o.controller, P0);
    assert_eq!(o.owner, P1);
    assert_eq!(t.counters(b, counters::PLUS1), 1);
    assert!(o.chars.is(CardType::Artifact) && o.chars.is(CardType::Creature));
    assert_eq!(o.chars.subtypes.to_vec(), vec!["Borg"]);
    // 2/2, a +1/+1 counter, and +2/+0 from Borg Queen.
    assert_eq!(t.pt(b), (5, 3));
}

#[test]
fn assimilating_a_permanent() {
    cr!("701.72a");
    let mut t = TestGame::new(2);
    // Dryad Arbor: "Land Creature — Forest Dryad". It keeps its land type and its other
    // card types and becomes an artifact; Borg replaces its creature types (CR 205.1b).
    let arbor = t.battlefield(P1, "Dryad Arbor");
    assimilate(&mut t, P0, None, arbor);
    let o = t.obj_now(arbor);
    assert_eq!(o.controller, P0);
    assert_eq!(t.counters(arbor, counters::PLUS1), 1);
    assert!(o.chars.is(CardType::Land));
    assert!(o.chars.is(CardType::Artifact) && o.chars.is(CardType::Creature));
    assert!(o.chars.has_subtype("Forest") && o.chars.has_subtype("Borg"));
    assert!(!o.chars.has_subtype("Dryad"));
    assert_eq!(t.pt(arbor), (2, 2));
    // Both last indefinitely: past the cleanup step and into the next turn.
    t.set_step(P0, Step::End);
    t.advance_to(P1, Step::Upkeep);
    t.g.recompute();
    let o = t.obj_now(arbor);
    assert_eq!(o.controller, P0);
    assert!(o.chars.has_subtype("Borg") && o.chars.is(CardType::Artifact));
    // A changeling stops being every creature type: it's a Borg.
    let changeling = t.battlefield(P1, "Woodland Changeling");
    assimilate(&mut t, P0, None, changeling);
    let c = &t.obj_now(changeling).chars;
    assert!(c.has_subtype("Borg") && !c.has_subtype("Elf"));
}

#[test]
fn an_instant_card_isnt_assimilated() {
    // CR 701.72b assimilates a permanent card. Lightning Bolt isn't one: it stays in the
    // graveyard. (An instant couldn't enter the battlefield anyway, CR 304.4, so this
    // doesn't tell assimilate's own permanent-card check from that rule.)
    cr!("701.72b", "304.4");
    let mut t = TestGame::new(2);
    let bolt = t.graveyard(P1, "Lightning Bolt");
    assimilate(&mut t, P0, None, bolt);
    assert!(t.g.is_live(bolt));
    assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
    assert_eq!(t.counters(bolt, counters::PLUS1), 0);
}

#[test]
fn permanents_assimilated_with_an_object_are_linked_to_it() {
    cr!("701.72c");
    let mut t = TestGame::new(2);
    let queen = t.battlefield(P0, QUEEN);
    let bears = t.graveyard(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    assimilate(&mut t, P0, Some(queen), bears);
    assimilate(&mut t, P0, Some(queen), giant);
    let mut linked = t.g.eval_sel(&Sel::Linked, &Ctx::new(Some(queen), P0));
    linked.sort();
    let bears_now = t.g.current(bears);
    let mut want = vec![Entity::Object(bears_now), Entity::Object(giant)];
    want.sort();
    assert_eq!(linked, want);
    // One that leaves the battlefield is a new object, no longer linked (CR 400.7).
    t.g.destroy(bears_now, None);
    t.settle();
    let linked = t.g.eval_sel(&Sel::Linked, &Ctx::new(Some(queen), P0));
    assert_eq!(linked, vec![Entity::Object(giant)]);
}
