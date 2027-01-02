//! CR 701.23 Search.
//!
//! * Searching a hidden zone for cards with a stated quality, a player needn't find them
//!   (CR 701.23b); searching for a quantity of cards ("a card"), they must find that many
//!   if they can (CR 701.23d). A quality that's undefined matches no card (CR 701.23c).
//!   "Exactly N" cards are N or none, and none if N can't be found together (register
//!   `exactly-n-cards-are-n-or-none`).
//! * Found cards aren't revealed unless the effect says so (CR 701.23e).
//! * "If an opponent would search a library, that player searches the top four cards of
//!   that library instead." (Aven Mindcensor): the search is of that portion, and the
//!   rest of the effect still refers to the library (CR 701.23f).
//! * Searching a library several times before it's shuffled is a single search: it's
//!   reported once (CR 701.23h), and a portion of the library it's limited to is the same
//!   for all of it, even once some of those cards have left the library.
//! * Several players searching at once look at the cards at the same time, choose in
//!   APNAP order, and then the found cards move (CR 701.23i).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::MoveEv;
use crate::target_groups::{all_ok, entities, most_of};
use crate::types::*;

/// `StaticEffect::Custom` prefix: "search portion:[N]:[who]" — a player searching a
/// library searches only its top N cards (who: "opponents", "you", or "each").
pub const SEARCH_PORTION: &str = "search portion:";

/// Searches of a library in progress: (searcher, library owner, the resolving spell or
/// ability). A search ends when that library is shuffled.
#[derive(Clone, Debug, Default)]
pub struct SearchState {
    pub open: Vec<(PlayerId, PlayerId, Option<ObjectId>)>,
    /// The cards each search in progress has found, by its library's owner: a card found
    /// and left in the library isn't found again by a further instruction of the same
    /// search (CR 701.23h: a single search "for all those cards").
    pub found: Vec<(PlayerId, PlayerId, ObjectId)>,
    /// The cards a search in progress is limited to, if it is to a portion of the library
    /// ([`searched_cards`]).
    pub portions: Vec<(PlayerId, PlayerId, Vec<ObjectId>)>,
}

/// The cards of `owner`'s library that `searcher` looks through for the resolving spell or
/// ability in `ctx`, from the top: all of them, or a portion of the library if an effect
/// limits the search to one (CR 701.23f). A further instruction of a search already begun
/// is part of it (CR 701.23h), so it goes through the same cards, those still there: "the top
/// four cards remain the same throughout the entire search" (Aven Mindcensor's ruling).
pub fn searched_cards(g: &Game, searcher: PlayerId, owner: PlayerId, ctx: &Ctx) -> Vec<ObjectId> {
    let library = g.player(owner).library.iter().rev().copied();
    let SearchState { open, portions, .. } = &g.searches;
    if open.contains(&(searcher, owner, ctx.stack_obj.or(ctx.source))) {
        return match portions.iter().find(|x| (x.0, x.1) == (searcher, owner)) {
            Some((.., these)) => library.filter(|c| these.contains(c)).collect(),
            None => library.collect(),
        };
    }
    let portion = portion(g, searcher).unwrap_or(usize::MAX);
    library.take(portion).collect()
}

/// How many cards from the top of a library `searcher` searches, if an effect limits the
/// search to a portion of it (CR 701.23f).
fn portion(g: &Game, searcher: PlayerId) -> Option<usize> {
    let mut out: Option<usize> = None;
    for (_, ctl, name) in &g.statics.customs {
        let Some(spec) = name.strip_prefix(SEARCH_PORTION) else {
            continue;
        };
        let Some((k, who)) = spec.split_once(':') else {
            continue;
        };
        let Ok(k) = k.parse::<usize>() else {
            continue;
        };
        let applies = match who {
            "opponents" => g.are_opponents(*ctl, searcher),
            "you" => *ctl == searcher,
            "each" => true,
            _ => false,
        };
        if applies {
            out = Some(out.map_or(k, |o| o.min(k)));
        }
    }
    out
}

/// Whether a search is simply for a quantity of cards ("a card", "three cards"): the
/// filter states no quality (CR 701.23d).
pub fn quantity_only(f: &Filter) -> bool {
    match f {
        Filter::Any | Filter::Card | Filter::InZone(_) | Filter::OwnedBy(_) => true,
        Filter::And(v) => v.iter().all(quantity_only),
        _ => false,
    }
}

/// Records that `searcher` searches `owner`'s library for the resolving spell or ability
/// in `ctx`. Returns false if that's a further search of a library already being searched
/// by it (the same search, CR 701.23h).
pub fn begin(g: &mut Game, searcher: PlayerId, owner: PlayerId, ctx: &Ctx) -> bool {
    let key = (searcher, owner, ctx.stack_obj.or(ctx.source));
    if g.searches.open.contains(&key) {
        return false;
    }
    let limited = portion(g, searcher).map(|_| searched_cards(g, searcher, owner, ctx));
    // Only one spell or ability resolves at a time: searches for any other are over.
    let SearchState {
        open,
        found,
        portions,
    } = &mut g.searches;
    open.retain(|(_, _, s)| *s == key.2);
    let is_open = |s: PlayerId, o: PlayerId| open.iter().any(|x| (x.0, x.1) == (s, o));
    found.retain(|(s, o, _)| is_open(*s, *o));
    portions.retain(|(s, o, _)| is_open(*s, *o));
    portions.extend(limited.map(|cards| (searcher, owner, cards)));
    open.push(key);
    true
}

/// `searcher` starts looking through `owner`'s library for the resolving spell or ability
/// in `ctx` ([`begin`], whose answer this gives). As a search of their own library begins,
/// they may cast the cards that can be cast while they search it, of the cards they see. A
/// portion of the library the search is limited to is settled before that: casting one of
/// its cards brings no other card into it. A further instruction of the same search comes
/// once cards have been found, which is too late for that (Panglacial Wurm's ruling: "you
/// must do so before you find any cards with the search effect").
pub fn look_through(g: &mut Game, searcher: PlayerId, owner: PlayerId, ctx: &Ctx) -> bool {
    let new = begin(g, searcher, owner, ctx);
    if new && searcher == owner {
        let seen = searched_cards(g, searcher, owner, ctx);
        // CR 724.5: a player who controls them while they search decides (Opposition Agent).
        crate::player_control::while_searching(g, searcher, |g| {
            crate::cast_rules::searching_library(g, searcher, &seen);
        });
    }
    // (Again in case paying for one of those cards shuffled the library.)
    begin(g, searcher, owner, ctx) || new
}

/// Whether `card` was already found by the search of `owner`'s library that `searcher` is
/// making for the resolving spell or ability in `ctx` (an earlier instruction of it: the
/// library hasn't been shuffled since, CR 701.23h).
pub fn already_found(
    g: &Game,
    searcher: PlayerId,
    owner: PlayerId,
    card: ObjectId,
    ctx: &Ctx,
) -> bool {
    let key = (searcher, owner, ctx.stack_obj.or(ctx.source));
    g.searches.open.contains(&key)
        && g.searches
            .found
            .iter()
            .any(|(s, o, c)| *s == searcher && *o == owner && g.current(*c) == card)
}

/// Records the cards a search ([`begin`]) found.
pub fn note_found(
    g: &mut Game,
    searcher: PlayerId,
    owner: PlayerId,
    cards: &[ObjectId],
    ctx: &Ctx,
) {
    let key = (searcher, owner, ctx.stack_obj.or(ctx.source));
    if g.searches.open.contains(&key) {
        let found = cards.iter().map(|c| (searcher, owner, *c));
        g.searches.found.extend(found);
    }
}

/// A library was shuffled: searches of it are over.
pub fn library_shuffled(g: &mut Game, owner: PlayerId) {
    g.searches.open.retain(|(_, o, _)| *o != owner);
    g.searches.found.retain(|(_, o, _)| *o != owner);
    g.searches.portions.retain(|(_, o, _)| *o != owner);
}

/// Whether the resolving spell or ability in `ctx` can have `searcher` search `owner`'s
/// library: not if they can't search libraries (Stranglehold, Leonin Arbiter), or if it
/// can't cause them to (its controller, with an opponent's Ashiok, Dream Render).
pub fn can_search(g: &Game, searcher: PlayerId, owner: PlayerId, ctx: &Ctx) -> bool {
    !g.player_restricted(searcher, |r| matches!(r, Restriction::CantSearch(_)))
        && !crate::rule_statics::caused_actions::search_forbidden(g, searcher, owner, ctx)
}

/// `Condition::Custom`: the player of the current "for each player" iteration can search
/// their library ([`can_search`]). One who can't can't choose to search ("each player may
/// search their library ..."), so they don't shuffle either (CR 701.23, 118.12b).
pub const ITERATED_CAN_SEARCH: &str = "search: the player can search libraries";

/// `Condition::Custom`: "if you search your library this way" — the resolving spell or
/// ability had you search your library, and it hasn't been shuffled since.
pub const YOU_SEARCHED_THIS_WAY: &str = "search: you searched your library this way";

/// The choice to take part in "each [player] may search their library ..." (`opt_in`, the
/// iterated player's "may"), offered only to a player who can search their library
/// ([`ITERATED_CAN_SEARCH`]): one who can't can't choose to search, so they don't shuffle
/// either (Stranglehold's ruling; CR 701.23, 118.12b). Other choices are returned as they are.
pub fn guard_search_opt_in(instruction: &Effect, opt_in: Effect) -> Effect {
    fn searches(e: &Effect) -> bool {
        match e {
            Effect::Search { .. } => true,
            Effect::SearchCards(spec) => spec.zones == [ZoneKind::Library],
            Effect::Seq(v) => v.first().is_some_and(searches),
            Effect::AsPlayer { effect, .. } | Effect::May { effect, .. } => searches(effect),
            _ => false,
        }
    }
    if !searches(instruction) {
        return opt_in;
    }
    Effect::If {
        cond: Condition::Custom(ITERATED_CAN_SEARCH.into()),
        then: Box::new(opt_in),
        otherwise: Box::new(Effect::Noop),
    }
}

pub fn custom_condition(g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
    if name == YOU_SEARCHED_THIS_WAY {
        let p = ctx.controller;
        let key = ctx.stack_obj.or(ctx.source);
        return Some(g.searches.open.contains(&(p, p, key)));
    }
    (name == ITERATED_CAN_SEARCH).then(|| ctx.iter_player.is_none_or(|p| can_search(g, p, p, ctx)))
}

/// Whether `spec` can be performed by at least one of its searchers ("you may search
/// ..."): one who can't search libraries can search other zones only.
pub fn possible(g: &Game, spec: &SearchSpec, ctx: &Ctx) -> bool {
    if spec.zones.iter().any(|z| *z != ZoneKind::Library) {
        return true;
    }
    let mut searchers = g.eval_players(&spec.who, ctx);
    if searchers.is_empty() {
        searchers.push(ctx.controller);
    }
    searchers.into_iter().any(|p| {
        let owner = g.eval_player(&spec.whose, &searcher_ctx(spec, ctx, p));
        can_search(g, p, owner.unwrap_or(p), ctx)
    })
}

/// Whether `def`, an effect of `ctx`'s source that lets a player search instead of something
/// else ("If you would draw a card, you may instead search your library ...", Archmage
/// Ascension), is for a player who can't search: then they can't choose to (interpretation
/// `replacement-by-a-forbidden-search-not-offered`; for searches only).
pub(crate) fn forbidden_replacement(g: &Game, def: &ReplacementDef, ctx: &Ctx) -> bool {
    fn first(e: &Effect) -> &Effect {
        match e {
            Effect::Seq(v) if !v.is_empty() => first(&v[0]),
            _ => e,
        }
    }
    if !def.optional {
        return false;
    }
    let ReplacementAction::Instead(effect) = &def.action else {
        return false;
    };
    let search = first(effect);
    matches!(search, Effect::Search { .. } | Effect::SearchCards(_))
        && !crate::draw_rules::can_choose(g, search, ctx)
}

/// The found cards that a search put somewhere from a hand ("draws a card for each card
/// exiled from their hand this way").
pub const FROM_HAND: Var = vars::USER + 7023;

/// The cards a search found, kept for instructions after others that change "it"
/// ("Search ... for five cards and exile the rest. Put the chosen cards on top ...").
pub const FOUND: Var = vars::USER + 7024;

/// What one searcher found.
struct Found {
    searcher: PlayerId,
    owner: PlayerId,
    cards: Vec<ObjectId>,
    library_searched: bool,
}

/// The context of one searcher's search: "their library" in "each player searches their
/// library" or "any number of target players may each search their library" is each
/// searcher's (the iterated player). A single searcher inside an outer "for each player"
/// ("For each player, search that player's library for a nonland card", Jace, Architect of
/// Thought) keeps the outer iterated player.
fn searcher_ctx(spec: &SearchSpec, ctx: &Ctx, p: PlayerId) -> Ctx {
    let mut c = ctx.clone();
    // Searchers that can be several players: each searches as the iterated player.
    let each = matches!(
        spec.who,
        PlayerRef::EachPlayer
            | PlayerRef::EachOpponent
            | PlayerRef::EachOtherPlayer
            | PlayerRef::Each(_)
            | PlayerRef::TriggerPlayers
            | PlayerRef::Target(_)
            | PlayerRef::Var(_)
    );
    if each || ctx.iter_player.is_none() {
        c.iter_player = Some(p);
    }
    c
}

/// Performs [`Effect::SearchCards`] (CR 701.23).
pub fn perform(g: &mut Game, spec: &SearchSpec, ctx: &mut Ctx) {
    let mut searchers = g.eval_players(&spec.who, ctx);
    // The players who chose to search ("each opponent may search") or were chosen ("any
    // number of target players") can be no one.
    if searchers.is_empty() && !matches!(spec.who, PlayerRef::Var(_) | PlayerRef::Target(_)) {
        searchers.push(ctx.controller);
    }
    // CR 701.23i: players searching at once look at the cards at the same time and
    // choose in APNAP order (the order players are listed in); then the found cards move.
    let mut founds: Vec<Found> = Vec::new();
    let mut shuffles: Vec<PlayerId> = Vec::new();
    for p in searchers {
        let c = searcher_ctx(spec, ctx, p);
        let owner = g.eval_player(&spec.whose, &c).unwrap_or(p);
        // "Search your library ..., then shuffle": the library is shuffled even though the
        // player can't search it (Leonin Arbiter's ruling), unless they may choose whether
        // to search it ("you may search", "if you search your library this way, shuffle").
        // So it is if the search is asked for no times (`SearchSpec::for_each`).
        let told = !spec.for_each || spec.parts.iter().any(|s| g.eval_value(&s.count, &c) > 0);
        if spec.shuffle != SearchShuffle::No
            && !spec.optional
            && !spec.zones_optional
            && spec.zones.contains(&ZoneKind::Library)
            && (!told || !can_search(g, p, owner, &c))
            && !shuffles.contains(&owner)
        {
            shuffles.push(owner);
        }
        if !told {
            continue;
        }
        if let Some(f) = search_one(g, spec, p, owner, &c) {
            founds.push(f);
        }
    }
    let searched = !founds.is_empty();
    let mut all: Vec<ObjectId> = Vec::new();
    // What each instruction moves (`SearchDest::then`).
    let mut moves: Vec<Vec<MoveEv>> = vec![Vec::new()];
    // Found cards that stay in a library that's shuffled are revealed after the shuffle:
    // they aren't part of it (CR 701.24b), so they don't become new objects (CR 701.20d).
    let mut late_reveals: Vec<(PlayerId, Vec<ObjectId>, Ctx)> = Vec::new();
    for f in &founds {
        let mut c = searcher_ctx(spec, ctx, f.searcher);
        let mut cards = f.cards.clone();
        let stays = spec.shuffle == SearchShuffle::Before
            || (spec.dests.is_empty() && spec.shuffle != SearchShuffle::No);
        // CR 701.23e: revealed only if the effect says so.
        if spec.reveal && !cards.is_empty() {
            if stays && f.library_searched {
                late_reveals.push((f.searcher, cards.clone(), c.clone()));
            } else {
                crate::reveal::reveal_in(g, f.searcher, &cards, Some(&c));
            }
        }
        // A rule that deals with the cards found in a search of a library instead ("they
        // exile each card they find"): the rest of the effect still applies. A search of
        // several zones including the library is one search: every card it found, in any
        // of those zones (Opposition Agent ruling).
        let found_here: Vec<ObjectId> = if f.library_searched {
            cards
                .iter()
                .copied()
                .filter(|o| g.obj(*o).owner == f.owner)
                .collect()
        } else {
            Vec::new()
        };
        if !found_here.is_empty()
            && crate::cast_rules::search_found(g, f.searcher, f.owner, &found_here)
        {
            cards.retain(|o| !found_here.contains(o));
        }
        let shuffle = f.library_searched && spec.shuffle != SearchShuffle::No;
        if spec.shuffle == SearchShuffle::Before {
            // CR 701.24b, 701.24g: the library is shuffled except the found cards, which
            // are then put where the effect says (they don't change zones). "Shuffle and put
            // those cards on top in any order" is one action: the card on top before they're
            // put there in the order chosen isn't revealed (Vampiric Tutor's ruling).
            crate::zones::at_the_same_time(g, |g| {
                if shuffle {
                    g.shuffle_library(f.owner);
                    for c in &mut cards {
                        *c = crate::shuffle_rules::still_in_its_library(g, *c);
                    }
                }
                place_in_library(g, f.searcher, f.owner, &cards, spec);
            });
            all.extend(cards);
            continue;
        }
        if spec.dests.is_empty() {
            all.extend(cards.iter().copied());
        } else {
            let mut instruction = 0;
            let places = split(g, f.searcher, &cards, spec, &c);
            for ((objs, to), dest) in places.into_iter().zip(&spec.dests) {
                instruction += usize::from(dest.then);
                if moves.len() <= instruction {
                    moves.push(Vec::new());
                }
                moves[instruction].extend(g.found_card_moves(f.searcher, objs, &to, &mut c));
            }
        }
        if shuffle && !shuffles.contains(&f.owner) {
            shuffles.push(f.owner);
        }
    }
    // The found cards one instruction puts somewhere go there at the same time.
    let mut from_hand: Vec<Entity> = Vec::new();
    for moves in moves.into_iter().filter(|m| !m.is_empty()) {
        if !all.is_empty() {
            crate::one_move::next_action(g);
        }
        let in_hand: Vec<bool> = moves
            .iter()
            .map(|m| matches!(g.obj(m.obj).zone, Zone::Hand(_)))
            .collect();
        for (moved, hand) in g.move_objects(moves).into_iter().zip(in_hand) {
            if let Some(o) = moved {
                if hand {
                    from_hand.push(Entity::Object(o));
                }
                all.push(o);
            }
        }
    }
    ctx.set_var(FROM_HAND, from_hand);
    for o in shuffles {
        g.shuffle_library(o);
    }
    for (p, cards, c) in late_reveals {
        let live: Vec<ObjectId> = cards
            .into_iter()
            .map(|o| crate::shuffle_rules::still_in_its_library(g, o))
            .filter(|o| g.is_live(*o))
            .collect();
        crate::reveal::reveal_in(g, p, &live, Some(&c));
    }
    ctx.prev_affected = all.iter().map(|o| Entity::Object(*o)).collect();
    // CR 118.12b: "if you do" after a search checks whether the player searched.
    ctx.prev_happened = searched;
    ctx.set_var(vars::IT, all.into_iter().map(Entity::Object).collect());
}

/// One searcher's search: `None` if they don't search at all.
fn search_one(
    g: &mut Game,
    spec: &SearchSpec,
    p: PlayerId,
    owner: PlayerId,
    ctx: &Ctx,
) -> Option<Found> {
    let src = ctx.source;
    let mut zones: Vec<ZoneKind> = spec.zones.clone();
    if !can_search(g, p, owner, ctx) {
        zones.retain(|z| *z != ZoneKind::Library);
    }
    if zones.is_empty() {
        return None;
    }
    if spec.optional {
        let prompt = format!("Search {}?", crate::prompts::zones(p, owner, &zones));
        if !g.ask_yes_no(p, src, &prompt, true) {
            return None;
        }
    }
    // "Search your library and/or graveyard": the searcher chooses which zones; searching
    // the library matters (it's shuffled, and searching it can trigger).
    if spec.zones_optional
        && zones.len() > 1
        && zones.contains(&ZoneKind::Library)
        && !g.ask_yes_no(p, src, "Search the library too?", true)
    {
        zones.retain(|z| *z != ZoneKind::Library);
    }
    let library_searched = zones.contains(&ZoneKind::Library);
    let new_search = library_searched && look_through(g, p, owner, ctx);
    // CR 701.23b lets a player leave unfound only cards in a hidden zone, so what they look
    // for in a graveyard they search is found. A player told to search one zone "and/or"
    // another who searches a hidden zone could have searched only that one (register
    // `graveyard-match-must-be-found`).
    let graveyard_found = !spec.zones_optional || zones.iter().all(|z| *z == ZoneKind::Graveyard);
    let mut cands: Vec<ObjectId> = Vec::new();
    for z in &zones {
        match z {
            // CR 701.23f: an effect may replace searching the library with searching its top
            // cards.
            ZoneKind::Library => cands.extend(searched_cards(g, p, owner, ctx)),
            ZoneKind::Graveyard => cands.extend(g.player(owner).graveyard.iter().copied()),
            ZoneKind::Hand => cands.extend(g.player(owner).hand.iter().copied()),
            // The cards the owner has outside the game (CR 400.11b), unless the rules
            // keep them there (CR 903.11).
            ZoneKind::Outside => cands.extend(
                g.player(owner)
                    .sideboard
                    .iter()
                    .copied()
                    .filter(|c| !crate::zones::kept_outside(g, *c)),
            ),
            _ => {}
        }
    }
    if library_searched {
        cands.retain(|c| !already_found(g, p, owner, *c, ctx));
    }
    let cards = if library_searched && p == owner {
        // "While they're searching their libraries" (CR 724.2).
        crate::player_control::while_searching(g, p, |g| {
            choose(g, spec, p, &cands, graveyard_found, ctx)
        })
    } else {
        choose(g, spec, p, &cands, graveyard_found, ctx)
    };
    // CR 701.23h: searching a library again before it's shuffled is the same search.
    if new_search {
        g.emit(crate::events::Event::Searched {
            player: p,
            library: owner,
        });
    }
    if library_searched {
        note_found(g, p, owner, &cards, ctx);
    }
    Some(Found {
        searcher: p,
        owner,
        cards,
        library_searched,
    })
}

/// Chooses the cards found for each part of the search, in order. `graveyard_found`: cards
/// in a graveyard must be found.
fn choose(
    g: &mut Game,
    spec: &SearchSpec,
    p: PlayerId,
    cands: &[ObjectId],
    graveyard_found: bool,
    ctx: &Ctx,
) -> Vec<ObjectId> {
    let mut chosen: Vec<ObjectId> = Vec::new();
    for part in &spec.parts {
        let asked = g.eval_value(&part.count, ctx).max(0) as usize;
        let named_ok = |g: &Game, o: ObjectId, chosen: &[ObjectId]| {
            !spec.distinct_names
                || chosen
                    .iter()
                    .all(|x| !g.obj(o).chars.shares_name_with(&g.obj(*x).chars))
        };
        let mut pc: Vec<ObjectId> = cands
            .iter()
            .copied()
            .filter(|o| !chosen.contains(o) && g.matches(*o, &part.filter, ctx))
            .filter(|o| named_ok(g, *o, &chosen))
            .collect();
        // "Any number of creature cards with total mana value 6 or less": one with mana value
        // 7 can't be among the cards found.
        let least = if part.exactly { asked } else { 0 };
        crate::target_groups::retain_together(g, &part.filter, &mut pc, least, asked, ctx);
        if pc.is_empty() || asked == 0 {
            continue;
        }
        let public = |g: &Game| -> Vec<ObjectId> {
            let in_public = |o: &ObjectId| matches!(g.obj(*o).zone, Zone::Graveyard(_));
            pc.iter().copied().filter(in_public).collect()
        };
        // "All cards with that name": every one in a public zone is found (CR 701.23b
        // lets the searcher leave only those in hidden zones).
        let forced: Vec<ObjectId> = if part.all { public(g) } else { vec![] };
        // The relationships the cards found must have ("with different names").
        let mut groups = crate::relational::groups_of(&part.filter);
        if spec.distinct_names {
            groups.push(TargetGroup::DifferentNames);
        }
        let most = |g: &Game, of: &[ObjectId], n: usize| most_of(g, &groups, &entities(of), n, ctx);
        // As many as can be found together.
        let n = if part.all {
            pc.len()
        } else if part.exactly {
            asked.min(pc.len())
        } else {
            most(g, &pc, asked)
        };
        // As many of those in the graveyard as fill it, unless the effect says "up to".
        let known: Vec<ObjectId> = if graveyard_found && !part.all && !part.exactly && !part.up_to {
            public(g)
        } else {
            vec![]
        };
        // "Exactly N" (`SearchPart::exactly`): N cards or none. If N can't be found together
        // (with different names, or the relationship the cards must have), none are; the
        // zones are still searched (register `exactly-n-cards-are-n-or-none`).
        let grouped = !crate::relational::groups_of(&part.filter).is_empty();
        // (Of more than can go together, those that do are kept below.)
        let max = if grouped { asked.min(pc.len()) } else { n };
        let together = if part.exactly {
            match exactly_together(g, spec, part, &pc, asked, ctx) {
                Some(v) => Some(v),
                None => continue,
            }
        } else {
            None
        };
        // CR 701.23b, 701.23d: cards with a stated quality needn't be found (except those in
        // a public zone); a quantity of cards must be.
        let min = if !part.up_to && quantity_only(&part.filter) {
            n
        } else {
            forced.len().max(most(g, &known, n))
        };
        // The forced cards are found without being offered; the searcher chooses among
        // the rest (if any).
        let optional: Vec<ObjectId> = pc.iter().copied().filter(|o| !forced.contains(o)).collect();
        let valid = |g: &Game, v: &[ObjectId]| {
            let mut seen: Vec<ObjectId> = Vec::new();
            v.len() >= min
                && v.len() <= max.max(n)
                && (!part.exactly || v.is_empty() || v.len() == n)
                && forced.iter().all(|f| v.contains(f))
                // One in the graveyard is left only if it can't be found with the others.
                && (v.len() >= n
                    || known.iter().all(|k| {
                        let with = [v, std::slice::from_ref(k)].concat();
                        v.contains(k) || !all_ok(g, &groups, &entities(&with), ctx)
                    }))
                && v.iter().all(|o| {
                    let ok = pc.contains(o) && !seen.contains(o) && named_ok(g, *o, &seen);
                    seen.push(*o);
                    ok
                })
        };
        let picked: Option<Vec<ObjectId>> = if optional.is_empty() || n <= forced.len() {
            Some(forced.clone())
        } else {
            let prompt = match (part.exactly, min) {
                (false, _) => crate::prompts::search(g, p, &part.filter, (min, n), ctx),
                (true, 0) => format!("Search: choose exactly {n} cards, or none"),
                (true, _) => format!("Search: choose exactly {n} cards"),
            };
            let decision = crate::decision::Decision::ChooseEntities {
                source: ctx.source,
                prompt,
                candidates: optional.iter().map(|c| Entity::Object(*c)).collect(),
                min: min.saturating_sub(forced.len()) as u32,
                max: (n - forced.len()) as u32,
            };
            match g.ask(p, decision) {
                crate::decision::Answer::Entities(v) => {
                    let mut objs: Vec<ObjectId> = forced.clone();
                    objs.extend(v.iter().filter_map(|e| e.object()));
                    (objs.len() == v.len() + forced.len() && valid(g, &objs)).then_some(objs)
                }
                _ => None,
            }
        };
        let picked = picked.unwrap_or_else(|| {
            // Default (or invalid) answers: the forced cards, then (automated agents
            // prefer finding cards) others in order; "exactly N": N found together.
            let want = if g.search_finds_by_default { n } else { min };
            if let Some(v) = together.as_ref().filter(|_| want == n) {
                return v.clone();
            }
            let mut v = forced.clone();
            let mut order = pc.clone();
            if want < n {
                order.sort_by_key(|o| !known.contains(o));
            }
            for o in &order {
                if v.len() >= want.max(forced.len()) {
                    break;
                }
                if !v.contains(o) && named_ok(g, *o, &v) {
                    v.push(*o);
                }
            }
            v
        });
        // "up to two basic land cards that share a land type", "up to four creature cards
        // with different powers": the cards found together must have the relationship
        // (`target_groups::fit_together`).
        let picked = if !grouped {
            picked
        } else {
            // "Exactly N": cards found are completed to N.
            let need = if part.exactly && !picked.is_empty() {
                n
            } else {
                min
            };
            let source = ctx.source;
            let prompt = crate::prompts::search(g, p, &part.filter, (min, n), ctx);
            crate::target_groups::fit_together(
                g,
                &part.filter,
                picked,
                &pc,
                need,
                ctx,
                &mut |g, c, lo, hi| g.ask_objects(p, source, &prompt, c, lo, hi),
            )
        };
        // "Exactly N": N or none.
        let picked = if part.exactly && picked.len() != n {
            Vec::new()
        } else {
            picked
        };
        chosen.extend(picked);
    }
    chosen
}

/// `n` of the candidates `pc` of an "exactly N" part that can be found together: with
/// different names if the search requires them (CR 201.2b; looked for as a group, since a
/// split card has both its names, CR 709.4a) and with the relationship the part's filter
/// requires. `None` if no `n` of them can be.
fn exactly_together(
    g: &Game,
    spec: &SearchSpec,
    part: &SearchPart,
    pc: &[ObjectId],
    n: usize,
    ctx: &Ctx,
) -> Option<Vec<ObjectId>> {
    let f = if spec.distinct_names {
        Filter::and(vec![
            part.filter.clone(),
            Filter::Together(TargetGroup::DifferentNames),
        ])
    } else {
        part.filter.clone()
    };
    crate::target_groups::find_together(g, &f, pc, n, ctx)
}

/// Splits the found cards among the destinations: each takes its count (as many as
/// possible) of the cards, chosen by the searcher, and the last the rest.
fn split(
    g: &mut Game,
    p: PlayerId,
    cards: &[ObjectId],
    spec: &SearchSpec,
    ctx: &Ctx,
) -> Vec<(Vec<ObjectId>, Destination)> {
    let mut rest: Vec<ObjectId> = cards.to_vec();
    let mut out = Vec::new();
    for (i, d) in spec.dests.iter().enumerate() {
        let last = i + 1 == spec.dests.len();
        let take: Vec<ObjectId> = match &d.count {
            Some(n) if !last || rest.len() as i64 > g.eval_value(n, ctx) => {
                let n = (g.eval_value(n, ctx).max(0) as usize).min(rest.len());
                if n == rest.len() {
                    rest.clone()
                } else {
                    // ("Into your hand or graveyard": where is chosen next.)
                    let prompt = if d.or.is_empty() {
                        let step = crate::prompts::taking(&Filter::Any, n, false, &d.to);
                        crate::prompts::take(g, p, &step, &rest, ctx)
                    } else {
                        "Choose cards to take".into()
                    };
                    g.ask_objects(p, ctx.source, &prompt, rest.clone(), n as u32, n as u32)
                }
            }
            _ => rest.clone(),
        };
        rest.retain(|o| !take.contains(o));
        // "Into your hand or graveyard": the searcher chooses where these go.
        let to = if d.or.is_empty() || take.is_empty() {
            d.to.clone()
        } else {
            let all: Vec<&Destination> = std::iter::once(&d.to).chain(d.or.iter()).collect();
            let labels = all.iter().map(|d| destination_label(d)).collect();
            let i = g.ask_option(p, ctx.source, "Choose where to put the found cards", labels);
            all.get(i).copied().unwrap_or(&d.to).clone()
        };
        out.push((take, to));
    }
    out
}

fn destination_label(d: &Destination) -> String {
    match d.zone {
        ZoneKind::Battlefield => "Put onto the battlefield".into(),
        ZoneKind::Hand => "Put into hand".into(),
        ZoneKind::Graveyard => "Put into graveyard".into(),
        ZoneKind::Exile => "Exile".into(),
        ZoneKind::Library => "Put into library".into(),
        ZoneKind::Command => "Put into the command zone".into(),
        ZoneKind::Stack => "Put onto the stack".into(),
        _ => "Put it aside".into(),
    }
}

/// "Then shuffle and put those cards on top in any order", "... third from the top": the
/// found cards (still in the library) go to their position (CR 701.24b).
fn place_in_library(
    g: &mut Game,
    p: PlayerId,
    owner: PlayerId,
    cards: &[ObjectId],
    spec: &SearchSpec,
) {
    let cards: Vec<ObjectId> = cards
        .iter()
        .copied()
        .filter(|c| g.player(owner).library.contains(c))
        .collect();
    if cards.is_empty() {
        return;
    }
    let pos = spec
        .dests
        .first()
        .map_or(LibraryPosition::Top, |d| d.to.position);
    // The searcher chooses the order (the first chosen ends up on top).
    let order = if cards.len() > 1 {
        let names = cards
            .iter()
            .map(|c| g.obj(*c).chars.name.to_string())
            .collect();
        g.ask_order(p, "Order the cards (first on top)", names)
    } else {
        vec![0]
    };
    let ordered: Vec<ObjectId> = order.into_iter().map(|i| cards[i]).collect();
    match pos {
        // Nth from the top (0-based), or the bottom if the library is too small.
        LibraryPosition::FromTop(n) => crate::library::put_from_top(g, owner, &ordered, n),
        _ => crate::library::put_on_top(g, owner, &ordered),
    }
}

/// `Filter::Custom`: "with a mana ability" (CR 605.1a: an activated ability that could add
/// mana, doesn't target, and isn't a loyalty ability; CR 605.1b: or a triggered mana
/// ability).
pub const HAS_MANA_ABILITY: &str = "search: has a mana ability";
/// `Filter::Custom`: "an Aura card with enchant creature" (CR 702.5).
pub const ENCHANT_CREATURE: &str = "search: has enchant creature";

/// These filters for an object with the characteristics `c`: a card is judged by those of the
/// spell it would be cast as (CR 601.3e: "You may cast Aura spells with enchant creature as
/// though they had flash" for a creature card cast with bestow, CR 702.103b).
pub fn characteristics_filter(name: &str, c: &crate::object::Characteristics) -> Option<bool> {
    match name {
        HAS_MANA_ABILITY => Some(c.abilities.iter().any(|a| a.counts_as_mana_ability())),
        ENCHANT_CREATURE => Some(
            c.keywords_of(crate::keywords::KeywordKind::Enchant)
                .any(|k| matches!(&k.filter, Some(Filter::Type(CardType::Creature)))),
        ),
        _ => None,
    }
}

/// `Effect::Custom`: "Put the chosen cards on top of your library in any order."
/// (Doomsday): the cards the search found ([`FOUND`]) go on top of their owners'
/// libraries in the order each owner chooses (CR 401.4). Cards already in that library
/// are rearranged, not moved (it isn't a zone change, CR 400.7).
pub const FOUND_ON_TOP_ANY_ORDER: &str = "search: put the found cards on top in any order";

pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
    if name != FOUND_ON_TOP_ANY_ORDER {
        return false;
    }
    let objs: Vec<ObjectId> = g
        .resolve_objects(&Sel::Var(FOUND), ctx)
        .into_iter()
        .filter(|o| g.is_live(*o))
        .collect();
    let (in_library, elsewhere): (Vec<ObjectId>, Vec<ObjectId>) = objs
        .into_iter()
        .partition(|o| g.obj(*o).zone == Zone::Library(g.obj(*o).owner));
    // (It's one action: only the card on top in the end is revealed there.)
    let all = crate::zones::at_the_same_time(g, |g| {
        let moved = g.move_to_destination(elsewhere, &Destination::library_top(), ctx);
        let all: Vec<ObjectId> = in_library.into_iter().chain(moved).collect();
        let mut owners: Vec<PlayerId> = all.iter().map(|o| g.obj(*o).owner).collect();
        owners.dedup();
        owners.sort_unstable_by_key(|p| p.idx());
        owners.dedup();
        for owner in owners {
            let cards: Vec<ObjectId> = all
                .iter()
                .copied()
                .filter(|o| g.obj(*o).owner == owner && g.player(owner).library.contains(o))
                .collect();
            let names = cards
                .iter()
                .map(|c| g.obj(*c).chars.name.to_string())
                .collect();
            let order = g.ask_order(owner, "Order the cards (first on top)", names);
            let ordered: Vec<ObjectId> = order.into_iter().map(|i| cards[i]).collect();
            crate::library::put_on_top(g, owner, &ordered);
        }
        all
    });
    // (A revealed card put back becomes a new object, CR 701.20d.)
    let all: Vec<ObjectId> = all.into_iter().map(|o| g.current(o)).collect();
    ctx.set_var(vars::IT, all.into_iter().map(Entity::Object).collect());
    true
}
