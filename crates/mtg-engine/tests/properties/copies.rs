//! A copy has the original's copiable values (CR 707.2–707.4, 707.8–707.10): see
//! `mtg_engine::properties::copies`.

use mtg_engine::properties::copies::*;

#[test]
fn copies_of_a_sample_of_cards_have_their_copiable_values() {
    let t1 = std::time::Instant::now();
    let cards = match std::env::var("MTG_COPY_CARD") {
        Ok(name) => supported(&[name]),
        Err(_) => sample(0, 20),
    };
    eprintln!("{} cards compiled in {:?}", cards.len(), t1.elapsed());
    let (copies, mismatches, skipped) = check_cards(&cards);
    eprintln!(
        "{} cards, {copies} copies, {:?} not made in {:?}",
        cards.len(),
        skipped,
        t1.elapsed()
    );
    for m in &mismatches {
        eprintln!("{m}");
    }
    assert!(mismatches.is_empty(), "{} mismatches", mismatches.len());
}

#[test]
fn a_copy_plays_out_as_the_original_on_a_sample_of_cards() {
    let t1 = std::time::Instant::now();
    let cards = match std::env::var("MTG_COPY_CARD") {
        Ok(name) => supported(&[name]),
        Err(_) => sample(7, 300),
    };
    let (checked, steps, bad) = check_dynamic_cards(&cards);
    eprintln!(
        "{checked} of {} cards checked, {steps} steps compared in {:?}",
        cards.len(),
        t1.elapsed()
    );
    for b in &bad {
        eprintln!("{b}");
    }
    assert!(bad.is_empty(), "{} differences", bad.len());
}

/// Property 11: a copy of an ability or of an instant or sorcery spell, resolved in the
/// original's place, does what the original does.
#[test]
fn copies_of_abilities_and_spells_do_what_the_originals_do_on_a_sample_of_cards() {
    use mtg_engine::*;
    cr!("707.10", "707.10b");
    let t1 = std::time::Instant::now();
    let cards = match std::env::var("MTG_COPY_CARD") {
        Ok(name) => supported(&[name]),
        Err(_) => sample(3, 200),
    };
    let c = mtg_engine::properties::copies_resolved::check_cards(&cards);
    eprintln!(
        "{} cards, {} abilities and {} spells compared, {} left out in {:?}",
        cards.len(),
        c.abilities,
        c.spells,
        c.exempt,
        t1.elapsed()
    );
    for d in &c.differences {
        eprintln!("{d}");
    }
    assert!(
        c.differences.is_empty(),
        "{} differences",
        c.differences.len()
    );
    assert!(std::env::var("MTG_COPY_CARD").is_ok() || (c.abilities > 50 && c.spells > 20));
}
