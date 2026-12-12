//! "Whenever a creature dealt damage by [this creature / equipped creature] this turn dies"
//! (Sengir Vampire, Scythe of the Wretched): the damaged object records which objects dealt
//! it damage this turn; CR 400.7 (a source that changed zones is a new object), 603.10a
//! (leaves-the-battlefield abilities look back in time), 700.4.
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn damaged_by(mut o: Object, sources: &[ObjId]) -> Object {
    o.damaged_by_this_turn = sources.to_vec();
    o
}

fn dealt_damage_by(by: DamagedBy) -> Filter {
    Filter {
        types: vec![CardType::Creature],
        dealt_damage_by: Some(by),
        ..Filter::default()
    }
}

/// Sengir Vampire — "Whenever a creature dealt damage by this creature this turn dies, put
/// a +1/+1 counter on this creature."
fn sengir(id: ObjId, c: PlayerId) -> Object {
    trigger(
        creature(id, "Sengir Vampire", c, 4, 4),
        "Sengir Vampire",
        TriggerEvent::Dies {
            filter: dealt_damage_by(DamagedBy::This),
        },
    )
}

#[test]
fn sengir_vampire_any_creature_it_damaged_this_turn_whatever_killed_it() {
    cr!("700.4", "704.5f", "704.5g");
    ruling!(
        "Sengir Vampire",
        "a different effect or damage source causes that creature to be put into a graveyard later in the turn"
    );
    ruling!(
        "Sengir Vampire",
        "It doesn't matter who controlled the creature or whose graveyard it was put into."
    );
    let mut s = game(2);
    s.objects.push(sengir(1, P1));
    // Nonlethal damage from Sengir earlier; now -1/-1 counters make its toughness 0.
    let mut a = damaged_by(creature(2, "Opponent's Bear", P2, 2, 2), &[1]);
    a.damage = 1;
    a.counters.insert("-1/-1".into(), 2);
    s.objects.push(a);
    // P1's own creature it damaged, dying of other damage.
    let mut b = damaged_by(creature(3, "Own Elf", P1, 1, 1), &[1, 7]);
    b.damage = 3;
    s.objects.push(b);
    // A creature dealt damage by something else only.
    let mut c = damaged_by(creature(4, "Other's victim", P2, 1, 1), &[7]);
    c.damage = 1;
    s.objects.push(c);
    let r = run(&mut s);
    assert_eq!(checks(&r)[0].len(), 3);
    assert_eq!(stack_labels(&s), vec!["Sengir Vampire", "Sengir Vampire"]);
}

#[test]
fn sengir_vampire_dying_at_the_same_time_and_dread_slaver_damaging_itself() {
    cr!("603.10a", "603.6c");
    ruling!(
        "Sengir Vampire",
        "If Sengir Vampire and a creature it dealt damage to are both put into a graveyard at the same time, Sengir Vampire's ability will trigger"
    );
    ruling!(
        "Dread Slaver",
        "Dread Slaver will return if it somehow dealt damage to itself and then dies."
    );
    let mut s = game(2);
    let mut v = sengir(1, P1);
    v.damage = 4;
    s.objects.push(v);
    let mut a = damaged_by(creature(2, "Bear", P2, 2, 2), &[1]);
    a.damage = 2;
    s.objects.push(a);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Sengir Vampire"]);
    // Dread Slaver — "Whenever a creature dealt damage by this creature this turn dies,
    // return it to the battlefield under your control."
    let mut s = game(2);
    let mut slaver = damaged_by(
        trigger(
            creature(1, "Dread Slaver", P1, 3, 5),
            "Dread Slaver",
            TriggerEvent::Dies {
                filter: dealt_damage_by(DamagedBy::This),
            },
        ),
        &[1],
    );
    slaver.damage = 5;
    s.objects.push(slaver);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Dread Slaver"]);
}

#[test]
fn a_source_that_changed_zones_is_a_new_object() {
    cr!("400.7");
    // The creature was dealt damage by Sengir Vampire 1, which has since left and returned
    // as object 5: the new Sengir didn't deal that damage.
    let mut s = game(2);
    s.objects.push(sengir(5, P1));
    let mut a = damaged_by(creature(2, "Bear", P2, 2, 2), &[1]);
    a.damage = 2;
    s.objects.push(a);
    run(&mut s);
    assert!(s.stack.is_empty());
    // Fresh ids stay above ids named in damage records (so a new object never takes the
    // identity of a source that has left the game).
    let mut s = game(2);
    let mut a = damaged_by(creature(2, "Bear", P2, 2, 2), &[40]);
    a.damage = 2;
    s.objects.push(a);
    run(&mut s);
    assert!(named(&s, "Bear").id > 40);
    assert!(
        named(&s, "Bear").damaged_by_this_turn.is_empty(),
        "a new object hasn't been dealt damage"
    );
}

#[test]
fn scythe_of_the_wretched_the_currently_equipped_creature() {
    cr!("603.10a", "301.5");
    ruling!(
        "Scythe of the Wretched",
        "it doesn't matter whether the Scythe equipped your creature when the damage was actually dealt"
    );
    ruling!(
        "Unscythe, Killer of Kings",
        "Only the currently equipped creature is checked"
    );
    // Scythe of the Wretched — "Whenever a creature dealt damage by equipped creature this
    // turn dies, return that card to the battlefield under your control."
    let scythe = |to: Option<Attachment>| {
        trigger(
            equipment(1, "Scythe of the Wretched", P1, to),
            "Scythe",
            TriggerEvent::Dies {
                filter: dealt_damage_by(DamagedBy::Attached),
            },
        )
    };
    let victim = || {
        let mut a = damaged_by(creature(3, "Victim", P2, 2, 2), &[2]);
        a.damage = 2;
        a
    };
    let mut s = game(2);
    s.objects.push(scythe(Some(Attachment::Object(2))));
    s.objects.push(creature(2, "Wielder", P1, 2, 2));
    s.objects.push(victim());
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Scythe"]);
    // Equipping another creature now: the one that dealt the damage isn't checked.
    let mut s = game(2);
    s.objects.push(scythe(Some(Attachment::Object(4))));
    s.objects.push(creature(2, "Earlier wielder", P1, 2, 2));
    s.objects.push(creature(4, "Current wielder", P1, 2, 2));
    s.objects.push(victim());
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn trophy_hunter_a_creature_with_flying_it_damaged() {
    cr!("603.10a", "700.4");
    ruling!(
        "Trophy Hunter",
        "It doesn't matter whether Trophy Hunter dealt the damage that caused the creature to be destroyed"
    );
    // Trophy Hunter — "Whenever a creature with flying dealt damage by this creature this
    // turn dies, put a +1/+1 counter on this creature."
    let mut s = game(2);
    s.objects.push(trigger(
        creature(1, "Trophy Hunter", P1, 2, 3),
        "Trophy Hunter",
        TriggerEvent::Dies {
            filter: Filter {
                keywords: vec!["flying".into()],
                ..dealt_damage_by(DamagedBy::This)
            },
        },
    ));
    let mut bird = damaged_by(creature(2, "Bird", P2, 1, 1), &[1, 9]);
    bird.keywords = vec!["flying".into()];
    bird.damage = 1;
    s.objects.push(bird);
    let mut bear = damaged_by(creature(3, "Bear", P2, 2, 2), &[1]);
    bear.damage = 2;
    s.objects.push(bear);
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Trophy Hunter"]);
    assert_eq!(triggered(&r)[0].about_object, Some(2));
}
