//! Library manipulation: scry (CR 701.22), surveil (701.25), searching (701.23),
//! looking at the top N cards, and revealing until.

use crate::ability::*;
use crate::decision::{Answer, Chance, Decision};
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::types::*;

/// Top `n` cards of a library, top first.
pub fn top_cards(g: &Game, p: PlayerId, n: u32) -> Vec<ObjectId> {
    g.player(p)
        .library
        .iter()
        .rev()
        .take(n as usize)
        .copied()
        .collect()
}

/// Puts the cards named in [`crate::game::GameConfig::top_of_library`] on top of each
/// player's library (top first), after the starting shuffle. A name not found in the
/// library is looked for among the player's face-down cards in the command zone — their
/// supplementary decks (planar, scheme and Attraction decks, CR 901.4, 904.4, 718.2),
/// which run in command-zone order — and that card is put on top of its deck.
pub fn stack_starting_libraries(g: &mut Game) {
    for (i, names) in g.config.top_of_library.clone().iter().enumerate() {
        let p = PlayerId(i as u8);
        if i >= g.players.len() {
            break;
        }
        let named = |g: &Game, c: ObjectId, name: &str| {
            g.obj(c)
                .card
                .as_ref()
                .is_some_and(|d| d.name.eq_ignore_ascii_case(name))
        };
        let mut chosen: Vec<ObjectId> = Vec::new();
        let mut supplementary: Vec<ObjectId> = Vec::new();
        for name in names {
            let found = g
                .player(p)
                .library
                .iter()
                .rev()
                .copied()
                .find(|c| !chosen.contains(c) && named(g, *c, name));
            if let Some(c) = found {
                chosen.push(c);
                continue;
            }
            let found = g.command.iter().copied().find(|c| {
                let o = g.obj(*c);
                o.face_down && o.owner == p && !supplementary.contains(c) && named(g, *c, name)
            });
            supplementary.extend(found);
        }
        set_top(g, p, &chosen);
        g.command.retain(|c| !supplementary.contains(c));
        for (k, c) in supplementary.into_iter().enumerate() {
            g.command.insert(k, c);
        }
    }
}

/// The cards of `cards` that are in `p`'s library now, each as the object it is now: a card
/// can become a new object without leaving its library (a top card revealed again, CR
/// 401.6) while an effect that looked at it is still putting it somewhere in that library.
fn in_library_now(g: &Game, p: PlayerId, cards: &[ObjectId]) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = Vec::new();
    for c in cards {
        let c = g.current(*c);
        if g.player(p).library.contains(&c) && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// Reorders the library so `top_first` are on top in that order.
fn set_top(g: &mut Game, p: PlayerId, top_first: &[ObjectId]) {
    let top_first = in_library_now(g, p, top_first);
    let before = Before::of(g, p, &top_first);
    set_top_knowing(g, p, &top_first, before);
}

/// [`set_top`] of cards already followed ([`in_library_now`]), with what was true of them
/// before.
fn set_top_knowing(g: &mut Game, p: PlayerId, top_first: &[ObjectId], before: Before) {
    let lib = &mut g.players[p.idx()].library;
    lib.retain(|c| !top_first.contains(c));
    for c in top_first.iter().rev() {
        lib.push(*c);
    }
    rearranged(g, p, top_first, before);
}

/// What a rearrangement needs to know of the cards it puts in positions of a library from
/// before it moves them: where the card was if there's one, and which of them were
/// revealed (CR 701.20d: those "that are reordered" were revealed as they were reordered;
/// a card revealed only while it's on top, under a permission to play it "for as long as
/// that card remains on top of your library", isn't revealed once it's been moved).
struct Before {
    place: Option<usize>,
    revealed: Vec<ObjectId>,
}

impl Before {
    fn of(g: &mut Game, p: PlayerId, cards: &[ObjectId]) -> Before {
        let place = match cards {
            [c] => g.player(p).library.iter().position(|x| x == c),
            _ => None,
        };
        let revealed = crate::reveal::revealed_in_library(g, p, cards);
        Before { place, revealed }
    }
}

/// CR 701.20d, 401.4: `cards`, in `p`'s library, were just put in positions of it by one
/// instruction (`before`: where the card was, if there's one, and which were revealed).
/// They're reordered (register `library-reorder-which-cards`): two or more cards put there
/// together, in an order a player chose or at random (which the other players don't learn,
/// CR 401.4), are reordered even if they end up where they were; one card alone is
/// reordered if its place in the library changed. The revealed ones become new objects
/// ([`crate::reveal::reordered`]). Every rearrangement of cards in a library goes through
/// here or through a shuffle ([`Game::shuffle_library_by`]).
fn rearranged(g: &mut Game, p: PlayerId, cards: &[ObjectId], before: Before) {
    match cards {
        [] => return,
        [c] if before.place == g.player(p).library.iter().position(|x| x == c) => return,
        _ => {}
    }
    let revealed: Vec<ObjectId> = before
        .revealed
        .into_iter()
        .filter(|c| cards.contains(c))
        .collect();
    crate::reveal::reordered(g, p, &revealed);
}

/// Puts cards already in `p`'s library on top of it, in the given order (first on top).
/// Cards not in that library are ignored; a card that became a new object there (CR 401.6)
/// is followed.
pub fn put_on_top(g: &mut Game, p: PlayerId, top_first: &[ObjectId]) {
    set_top(g, p, top_first);
    tell_position(g, p, top_first, LibraryPosition::Top);
}

/// Tells every player that `cards`, in `p`'s library, were put at `pos` of it by an
/// instruction, whether or not that changed where they were
/// ([`crate::zones::library_position_event`]). They're told in the order of the cards'
/// objects, not the order the cards were put there, which isn't revealed (CR 401.4).
fn tell_position(g: &mut Game, p: PlayerId, cards: &[ObjectId], pos: LibraryPosition) {
    let mut cards = cards.to_vec();
    cards.sort_unstable();
    for c in in_library_now(g, p, &cards) {
        if let Some(e) = crate::zones::library_position_event(p, c, pos) {
            g.emit(e);
        }
    }
}

/// `cards` in a random order, for an instruction to put them on the bottom of `p`'s
/// library in a random order: with that player's randomness, as their library is shuffled
/// ([`Game::rng_for`]), or as the agent of a scripted game says ([`Chance::Bottom`]).
pub(crate) fn random_order(g: &mut Game, p: PlayerId, cards: &[ObjectId]) -> Vec<ObjectId> {
    let (order, _) = at_random(g, p, cards);
    order
}

/// [`random_order`] for cards that go to the bottom one after the other, each below the one
/// before it.
pub(crate) fn random_order_of_moves(
    g: &mut Game,
    p: PlayerId,
    cards: &[ObjectId],
) -> Vec<ObjectId> {
    let (mut order, said) = at_random(g, p, cards);
    if said {
        order.reverse();
    }
    order
}

/// A random order of `cards`, and whether the agent of a scripted game said it.
fn at_random(g: &mut Game, p: PlayerId, cards: &[ObjectId]) -> (Vec<ObjectId>, bool) {
    use rand::seq::SliceRandom;
    let mut order = cards.to_vec();
    order.shuffle(g.rng_for(p));
    if cards.len() > 1 {
        if let Some(said) = g.loaded_order(p, |cards| Chance::Bottom { cards }, cards) {
            return (said, true);
        }
    }
    (order, false)
}

/// Puts cards already followed ([`in_library_now`]) on the bottom, with what was true of
/// them before.
fn to_bottom_knowing(g: &mut Game, p: PlayerId, cards: &[ObjectId], before: Before) {
    let lib = &mut g.players[p.idx()].library;
    lib.retain(|c| !cards.contains(c));
    for (i, c) in cards.iter().enumerate() {
        lib.insert(i, *c);
    }
    rearranged(g, p, cards, before);
}

/// Puts cards already in `p`'s library `n`th from the top of it (0: on top), the first
/// of them highest, or on the bottom if the library is too small ("then shuffle and put
/// that card third from the top", CR 701.24b). Cards not in that library are ignored; a
/// card that became a new object there (CR 401.6) is followed.
pub fn put_from_top(g: &mut Game, p: PlayerId, cards: &[ObjectId], n: u32) {
    let cards = in_library_now(g, p, cards);
    let before = Before::of(g, p, &cards);
    let lib = &mut g.players[p.idx()].library;
    lib.retain(|c| !cards.contains(c));
    // CR 401.7: the bottom, if the library has too few cards.
    let pos = if lib.len() < n as usize {
        LibraryPosition::Bottom
    } else {
        LibraryPosition::FromTop(n)
    };
    let idx = lib.len().saturating_sub(n as usize);
    for c in cards.iter() {
        lib.insert(idx, *c);
    }
    rearranged(g, p, &cards, before);
    tell_position(g, p, &cards, pos);
}

/// Cards an instruction puts in a position of the library they're already in, in the order
/// they go there. They don't change zones (CR 400.7), so this isn't one of the moves of
/// [`Game::move_objects`]; one instruction can do both at the same time
/// ([`crate::one_move::arrange`]).
#[derive(Clone, Debug)]
pub struct Arrangement {
    /// Whose library.
    pub library: PlayerId,
    /// The first highest; for a position at the bottom, the first lowest.
    pub cards: Vec<ObjectId>,
    pub pos: LibraryPosition,
}

impl Arrangement {
    /// `library` is shuffled.
    pub(crate) fn shuffled(library: PlayerId) -> Arrangement {
        Arrangement {
            library,
            cards: Vec::new(),
            pos: LibraryPosition::Shuffled,
        }
    }
}

/// Puts the cards of `a` in their position.
pub(crate) fn arrange(g: &mut Game, a: &Arrangement) {
    match a.pos {
        LibraryPosition::Top => put_on_top(g, a.library, &a.cards),
        LibraryPosition::Bottom | LibraryPosition::BottomRandom => {
            put_on_bottom(g, a.library, &a.cards)
        }
        // (0: they stay where they are, `dig_steps::in_place`.)
        LibraryPosition::FromTop(0) => {}
        LibraryPosition::FromTop(n) => put_from_top(g, a.library, &a.cards, n),
        LibraryPosition::Shuffled => g.shuffle_library(a.library),
    }
}

/// Puts cards already in `p`'s library on its bottom (`bottom`, the first at the very
/// bottom) and on its top (`top`, the first on top) at the same time: the cards looked at
/// while scrying or fatesealing (CR 701.22a, 701.29a). Which of them were revealed is
/// taken before either part moves (a top card revealed while it's on top, put on the
/// bottom, was revealed as it was reordered, CR 701.20d).
pub fn put_on_top_and_bottom(g: &mut Game, p: PlayerId, top: &[ObjectId], bottom: &[ObjectId]) {
    let top = in_library_now(g, p, top);
    let bottom = in_library_now(g, p, bottom);
    let before_top = Before::of(g, p, &top);
    let before_bottom = Before::of(g, p, &bottom);
    set_top_knowing(g, p, &top, before_top);
    // (The bottom card's place is where it was before both parts.)
    to_bottom_knowing(g, p, &bottom, before_bottom);
    tell_position(g, p, &top, LibraryPosition::Top);
    tell_position(g, p, &bottom, LibraryPosition::Bottom);
}

/// CR 701.22a: look at the top N cards, put any number on the bottom in any order and
/// the rest on top in any order. See [`crate::scry_rules`].
pub fn scry(g: &mut Game, p: PlayerId, n: u32) {
    crate::scry_rules::perform(g, &[p], n, crate::scry_rules::Look::Scry, None);
}

/// CR 701.25a: look at the top N cards, put any number into the graveyard and the rest
/// on top in any order. See [`crate::scry_rules`].
pub fn surveil(g: &mut Game, p: PlayerId, n: u32) {
    crate::scry_rules::perform(g, &[p], n, crate::scry_rules::Look::Surveil, None);
}

/// Puts cards already in `p`'s library on the bottom of it, the first one lowest. Cards
/// not in that library are ignored; a card that became a new object there (CR 401.6) is
/// followed.
pub fn put_on_bottom(g: &mut Game, p: PlayerId, cards: &[ObjectId]) {
    let cards = in_library_now(g, p, cards);
    let before = Before::of(g, p, &cards);
    to_bottom_knowing(g, p, &cards, before);
    tell_position(g, p, &cards, LibraryPosition::Bottom);
}

/// Searches `owner`'s library for up to `n` cards matching `filter` (CR 701.23). The
/// searcher may fail to find cards in a hidden zone (CR 701.23b... 'find' is optional).
pub fn search(
    g: &mut Game,
    searcher: PlayerId,
    owner: PlayerId,
    filter: &Filter,
    n: u32,
    ctx: &Ctx,
) -> Vec<ObjectId> {
    search_excluding(g, searcher, owner, filter, n, &[], ctx)
}

/// [`search`], except that the cards in `taken` can't be found: they were found by an
/// earlier part of the same search (CR 701.23h: searching a library again before it's
/// shuffled is a single search for all those cards, so a card is found once).
pub fn search_excluding(
    g: &mut Game,
    searcher: PlayerId,
    owner: PlayerId,
    filter: &Filter,
    n: u32,
    taken: &[ObjectId],
    ctx: &Ctx,
) -> Vec<ObjectId> {
    if !crate::search_rules::can_search(g, searcher, owner, ctx) {
        return vec![];
    }
    // CR 701.23f: an effect may replace searching the library with searching its top
    // cards.
    if searcher == owner {
        crate::cast_rules::searching_library(g, searcher);
    }
    let mut cands: Vec<ObjectId> = crate::search_rules::searched_cards(g, searcher, owner, ctx)
        .into_iter()
        .filter(|c| !taken.contains(c) && g.matches(*c, filter, ctx))
        .filter(|c| !crate::search_rules::already_found(g, searcher, owner, *c, ctx))
        .collect();
    // "Any number of creature cards with total mana value 6 or less": one with mana value 7
    // can't be among the cards found, and no more are found than can be together ("with
    // different names").
    crate::target_groups::retain_together(g, filter, &mut cands, 0, n as usize, ctx);
    let max = n.min(cands.len() as u32);
    let n = crate::target_groups::most_together(g, filter, &cands, n as usize, ctx) as u32;
    // CR 701.23b, 701.23d: cards with a stated quality needn't be found; a quantity of
    // cards must be.
    let min = if crate::search_rules::quantity_only(filter) {
        n
    } else {
        0
    };
    let found: Vec<ObjectId> = if cands.is_empty() || n == 0 {
        vec![]
    } else {
        let bounds = (min as usize, n as usize);
        let prompt = crate::prompts::search(g, searcher, filter, bounds, ctx);
        let decision = Decision::ChooseEntities {
            source: ctx.source,
            prompt: prompt.clone(),
            candidates: cands.iter().map(|c| Entity::Object(*c)).collect(),
            min,
            max: n,
        };
        // "While they're searching their libraries" (CR 724.2).
        let ans = if searcher == owner {
            crate::player_control::while_searching(g, searcher, |g| g.ask(searcher, decision))
        } else {
            g.ask(searcher, decision)
        };
        let chosen: Option<Vec<ObjectId>> = match ans {
            Answer::Entities(v) => {
                let objs: Vec<ObjectId> = v.iter().filter_map(|e| e.object()).collect();
                let mut uniq = objs.clone();
                uniq.sort();
                uniq.dedup();
                (objs.len() == v.len()
                    && uniq.len() == objs.len()
                    && objs.len() as u32 >= min
                    && objs.len() as u32 <= max
                    && objs.iter().all(|o| cands.contains(o)))
                .then_some(objs)
            }
            _ => None,
        };
        let found = match chosen {
            Some(v) => v,
            // Default (or invalid) answers: automated agents prefer finding cards.
            None if g.search_finds_by_default => cands.iter().copied().take(n as usize).collect(),
            None => cands.iter().copied().take(min as usize).collect(),
        };
        // "Up to three artifact cards with different names": the cards found must have
        // the relationship (see `target_groups::fit_together`): the searcher chooses again
        // what completes a choice that doesn't.
        let source = ctx.source;
        crate::target_groups::fit_together(
            g,
            filter,
            found,
            &cands,
            min as usize,
            ctx,
            &mut |g, c, lo, hi| {
                let ask = |g: &mut Game| g.ask_objects(searcher, source, &prompt, c, lo, hi);
                if searcher == owner {
                    crate::player_control::while_searching(g, searcher, ask)
                } else {
                    ask(g)
                }
            },
        )
    };
    // CR 701.23h: searching a library again before it's shuffled is the same search.
    if crate::search_rules::begin(g, searcher, owner, ctx) {
        g.emit(Event::Searched {
            player: searcher,
            library: owner,
        });
    }
    crate::search_rules::note_found(g, searcher, owner, &found, ctx);
    found
}

/// Look at (or reveal) the top N cards, take some matching `filter`, put the rest
/// somewhere else.
#[allow(clippy::too_many_arguments)]
pub fn dig(
    g: &mut Game,
    p: PlayerId,
    n: u32,
    reveal: bool,
    filter: &Filter,
    take: u32,
    up_to: bool,
    take_to: &Destination,
    rest_to: &Destination,
    ctx: &mut Ctx,
) {
    let cards = top_cards(g, p, n);
    if reveal {
        // CR 701.20a: revealed while the effect needs them.
        crate::reveal::reveal_in(g, p, &cards, Some(ctx));
    }
    ctx.set_var(
        vars::REVEALED,
        cards.iter().map(|o| Entity::Object(*o)).collect(),
    );
    // "From among them", "the rest" (`dig_steps.rs`).
    crate::dig_steps::set_dug(ctx, cards.iter().map(|o| Entity::Object(*o)).collect());
    crate::dig_steps::set_dug_from(ctx, &[p]);
    let mut cands: Vec<ObjectId> = cards
        .iter()
        .copied()
        .filter(|c| g.matches(*c, filter, ctx))
        .collect();
    crate::attach::retain_enterable(g, &mut cands, take_to, ctx);
    let k = take.min(cands.len() as u32);
    let min = if up_to { 0 } else { k };
    // ("For each card type, ... a card of that type": the cards taken must be chosen
    // together, see `target_groups::choose_together`.) They're chosen by the player
    // performing the instruction, whose library it may not be ("look at the top four
    // cards of target opponent's library, exile one of them").
    let step = crate::prompts::taking(filter, take as usize, up_to, take_to);
    let prompt = crate::prompts::take(g, ctx.controller, &step, &cands, ctx);
    let taken = crate::target_groups::choose_together(
        g,
        ctx.controller,
        ctx.source,
        &prompt,
        filter,
        cands,
        min,
        k,
        ctx,
    );
    // (A card kept on top of the library doesn't leave it, CR 400.7: Aladdin's Lamp.)
    let by = Some(ctx.controller);
    let (kept, leaving) = crate::dig_steps::rearrange_in_libraries(g, taken.clone(), take_to, by);
    let moves = g.destination_moves(leaving, take_to, ctx);
    let chosen: Vec<ObjectId> = moves.iter().map(|m| m.obj).collect();
    let (moved, started) = g.move_objects_started(moves);
    // A chosen card that can't enter the battlefield (a land with Worms of the Earth, CR
    // 101.2) is one of the rest, as when steps take the cards (`dig_steps.rs`).
    let stayed = |c: &ObjectId| {
        let i = chosen.iter().position(|o| o == c);
        take_to.zone == ZoneKind::Battlefield
            && i.is_some_and(|i| moved[i].is_none() && !started[i])
    };
    let rest: Vec<ObjectId> = cards
        .iter()
        .copied()
        .filter(|c| !taken.contains(c) || stayed(c))
        .collect();
    let moved: Vec<ObjectId> = kept
        .into_iter()
        .chain(moved.into_iter().flatten())
        .collect();
    // "Look at the top four cards ..., exile one of them face down".
    crate::one_move::looked_then_exiled(g, ctx.controller, &moved);
    ctx.set_var(vars::IT, moved.iter().map(|o| Entity::Object(*o)).collect());
    ctx.prev_affected = moved.iter().map(|o| Entity::Object(*o)).collect();
    // "You may put a land card from among them onto the battlefield tapped. If you don't,
    // ...": whether a card began to move (CR 118.12); "if you didn't put a card into your
    // hand this way" (`Condition::PutThisWay`): whether one got there.
    if take > 0 {
        let event = crate::one_move::got_there(g, &moved, take_to.zone);
        ctx.set_done(event, started.contains(&true));
    }
    if take == 0 {
        // "Look at the top N cards": the looked-at cards are "them" for what follows.
        ctx.set_var(vars::IT, cards.iter().map(|o| Entity::Object(*o)).collect());
    }
    crate::dig_steps::note_placed(ctx, &moved);
    if rest_to.zone != ZoneKind::Library {
        crate::one_move::next_action(g);
    }
    let placed = place_rest(g, p, rest, rest_to, ctx);
    crate::dig_steps::note_placed(ctx, &placed);
}

/// Puts the cards left over from looking at or revealing cards from the top of `p`'s
/// library where `rest_to` says. In the library: `Top` — back on top in the order `p`
/// chooses; `FromTop(_)` — left where they are; `Bottom` — on the bottom in the order `p`
/// chooses; `BottomRandom` — on the bottom in a random order; `Shuffled` — shuffled in.
pub(crate) fn place_rest(
    g: &mut Game,
    p: PlayerId,
    rest: Vec<ObjectId>,
    rest_to: &Destination,
    ctx: &mut Ctx,
) -> Vec<ObjectId> {
    if rest_to.zone != ZoneKind::Library {
        // (One revealed on top again since is still one of them, CR 401.6.)
        let now = |c: &ObjectId| crate::zones::revealed_again(g, *c);
        let rest: Vec<ObjectId> = rest.iter().map(now).collect();
        return g.move_to_destination(rest, rest_to, ctx);
    }
    let pos = rest_to.position;
    let order = match pos {
        LibraryPosition::Top => {
            choose_order(g, p, &rest, "Order the cards to put on top (top first)")
        }
        LibraryPosition::Bottom => {
            // Listed top first; the last one ends up at the very bottom.
            let mut order = choose_order(
                g,
                p,
                &rest,
                "Order the cards to put on the bottom (top first)",
            );
            order.reverse();
            order
        }
        LibraryPosition::BottomRandom => random_order(g, p, &rest),
        LibraryPosition::Shuffled => rest.clone(),
        LibraryPosition::FromTop(_) => return rest,
    };
    crate::one_move::arrange(
        g,
        Arrangement {
            library: p,
            cards: order,
            pos,
        },
    );
    // (Cards rearranged in their library stay the same objects, CR 400.7, except revealed
    // ones, CR 701.20d; a card revealed again on top meanwhile is a new one, CR 401.6.)
    rest.iter().map(|c| g.current(*c)).collect()
}

/// Asks `p` to order `cards` (known to them); returns them in the chosen order.
fn choose_order(g: &mut Game, p: PlayerId, cards: &[ObjectId], prompt: &str) -> Vec<ObjectId> {
    let names = cards
        .iter()
        .map(|c| g.obj(*c).chars.name.to_string())
        .collect();
    g.ask_order(p, prompt, names)
        .into_iter()
        .map(|i| cards[i])
        .collect()
}

/// Reveal cards from the top until one matches; that card goes to `found_to`, the rest
/// to `rest_to`.
pub fn reveal_until(
    g: &mut Game,
    p: PlayerId,
    filter: &Filter,
    found_to: &Destination,
    rest_to: &Destination,
    ctx: &mut Ctx,
) {
    let lib: Vec<ObjectId> = g.player(p).library.iter().rev().copied().collect();
    let mut revealed = Vec::new();
    let mut found = None;
    for c in lib {
        if g.matches(c, filter, ctx) {
            found = Some(c);
            break;
        }
        revealed.push(c);
    }
    // "Reveal cards from the top of your library until you reveal ...": the cards are
    // revealed (CR 701.20a) while the effect needs them. ("Exile cards ... until you
    // exile ..." below doesn't reveal them.)
    if !(found_to.zone == ZoneKind::Exile && rest_to.zone == ZoneKind::Exile) {
        let shown: Vec<ObjectId> = revealed.iter().copied().chain(found).collect();
        crate::reveal::reveal_in(g, p, &shown, Some(&*ctx));
    }
    // "Exile cards from the top of your library until you exile ...": the cards are
    // exiled one at a time, in order, each its own event (Laelia, the Blade Reforged's
    // rulings: "that player exiles those cards one at a time").
    if found_to.zone == ZoneKind::Exile && rest_to.zone == ZoneKind::Exile {
        let mut rest_moved = Vec::new();
        for c in revealed {
            let c = crate::zones::revealed_again(g, c);
            rest_moved.extend(g.move_to_destination(vec![c], rest_to, ctx));
            g.one_at_a_time_step();
        }
        let found_moved = match found {
            Some(f) => {
                let f = crate::zones::revealed_again(g, f);
                let m = g.move_to_destination(vec![f], found_to, ctx);
                g.one_at_a_time_step();
                m
            }
            None => vec![],
        };
        let it: Vec<Entity> = found_moved.into_iter().map(Entity::Object).collect();
        ctx.set_var(vars::IT, it.clone());
        ctx.set_var(vars::DUG_FOUND, it.clone());
        let mut dug = it;
        dug.extend(rest_moved.iter().map(|o| Entity::Object(*o)));
        ctx.set_var(
            vars::REVEALED,
            rest_moved.into_iter().map(Entity::Object).collect(),
        );
        crate::dig_steps::set_dug(ctx, dug);
        return;
    }
    if let Some(f) = found {
        // A library position "from the top" leaves the card where it is: a later
        // instruction says what happens to "that card".
        let in_place = found_to.zone == ZoneKind::Library
            && matches!(found_to.position, LibraryPosition::FromTop(_));
        let moved = if in_place {
            vec![f]
        } else {
            g.move_to_destination(vec![f], found_to, ctx)
        };
        ctx.set_var(vars::IT, moved.iter().map(|o| Entity::Object(*o)).collect());
    } else {
        // No card was found: "that card" doesn't exist.
        ctx.set_var(vars::IT, vec![]);
    }
    let mut dug: Vec<Entity> = ctx.vars.get(&vars::IT).cloned().unwrap_or_default();
    ctx.set_var(vars::DUG_FOUND, dug.clone());
    if dug.is_empty() {
        // One that can't enter the battlefield was revealed all the same ("damage to you equal
        // to the number of cards revealed this way", Madcap Experiment).
        dug.extend(found.map(Entity::Object));
    }
    if rest_to.zone == ZoneKind::Library {
        dug.extend(revealed.iter().map(|o| Entity::Object(*o)));
        place_rest(g, p, revealed, rest_to, ctx);
    } else {
        crate::one_move::next_action(g);
        // A later instruction can find the other cards ("put the rest on the bottom of
        // your library in a random order" after exiling them).
        let moved = g.move_to_destination(revealed, rest_to, ctx);
        dug.extend(moved.iter().map(|o| Entity::Object(*o)));
        ctx.set_var(
            vars::REVEALED,
            moved.into_iter().map(Entity::Object).collect(),
        );
    }
    // All the cards revealed, for "the rest" (`dig_steps.rs`).
    crate::dig_steps::set_dug(ctx, dug);
}
