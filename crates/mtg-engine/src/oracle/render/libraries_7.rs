//! Wordings of the cards of the `cards7-libraries` work item
//! (`oracle/patterns/libraries_7.rs`). Each is said only of the exact form that means it.

use super::players::Case;
use super::*;
use crate::ability::PlayTerms;

/// "that card's owner", as `OwnerOf(Target(slot))`.
fn owner_of_target(p: &PlayerRef) -> Option<u8> {
    match p {
        PlayerRef::OwnerOf(s) => match s.as_ref() {
            Sel::Target(i) => Some(*i),
            _ => None,
        },
        _ => None,
    }
}

/// The variable of "the cards in `x` that are still in exile", with whether lands are left
/// out.
fn still_exiled(f: &Filter) -> Option<(Var, bool)> {
    let Filter::And(v) = f else { return None };
    let (group, nonland) = match v.as_slice() {
        [Filter::In(s), Filter::InZone(ZoneKind::Exile)] => (s, false),
        [Filter::In(s), Filter::InZone(ZoneKind::Exile), Filter::Not(l)]
            if matches!(l.as_ref(), Filter::Type(CardType::Land)) =>
        {
            (s, true)
        }
        _ => return None,
    };
    match group.as_ref() {
        Sel::Var(x) => Some((*x, nonland)),
        _ => None,
    }
}

/// One player's look at the top cards of a library, then exiling them face down: who, whose
/// library, how many, and the variable that keeps them.
fn looks_and_exiles<'e>(
    a: &'e Effect,
    b: &Effect,
) -> Option<(&'e PlayerRef, &'e PlayerRef, i32, Var)> {
    let (Effect::AsPlayer { who, effect }, Effect::Store { var, sel }) = (a, b) else {
        return None;
    };
    let Effect::Seq(v) = effect.as_ref() else {
        return None;
    };
    let [Effect::Exile {
        what: Sel::TopOfLibrary(whose, Value::Const(n)),
        face_down: true,
        link: false,
    }, Effect::Custom(c)] = v.as_slice()
    else {
        return None;
    };
    (c == crate::zones::MAY_LOOK_AT_EXILED && matches!(sel, Sel::Var(vars::IT)))
        .then_some((who, whose, *n, *var))
}

impl Renderer<'_> {
    /// Whole effects.
    pub(crate) fn libraries7_effect(&mut self, e: &Effect) -> Option<String> {
        match e {
            Effect::AsPlayer { who, effect } => self
                .owner_draws_then_shuffles(who, effect)
                .or_else(|| self.that_player_may(who, effect)),
            Effect::WithPlayTerms { terms, effect } => {
                self.each_plays_what_they_exiled(terms, effect)
            }
            _ => None,
        }
    }

    /// "The owner of up to one target creature draws two cards, then shuffles that creature
    /// into their library."
    fn owner_draws_then_shuffles(&mut self, who: &PlayerRef, e: &Effect) -> Option<String> {
        let slot = owner_of_target(who)?;
        let Effect::Seq(v) = e else { return None };
        let [Effect::Draw {
            who: PlayerRef::You,
            n: Value::Const(n),
        }, Effect::ShuffleIntoLibrary {
            what: Sel::Target(s),
            library,
        }] = v.as_slice()
        else {
            return None;
        };
        if *s != slot || owner_of_target(library) != Some(slot) {
            return None;
        }
        let target = self.target_mention(slot, Case::Obj);
        let noun = target.rsplit(' ').next()?.to_string();
        let cards = match n {
            1 => "a card".to_string(),
            n => format!("{} cards", number_word(*n)),
        };
        Some(format!(
            "the owner of {target} draws {cards}, then shuffles that {noun} into their library"
        ))
    }

    /// "Choose target noncreature spell an opponent controls. That player may exile it."
    fn that_player_may(&mut self, who: &PlayerRef, e: &Effect) -> Option<String> {
        let PlayerRef::ControllerOf(s) = who else {
            return None;
        };
        let Sel::Target(slot) = s.as_ref() else {
            return None;
        };
        let Effect::May {
            who: PlayerRef::You,
            effect,
        } = e
        else {
            return None;
        };
        let Effect::Exile {
            what: Sel::Target(t),
            face_down: false,
            link: false,
        } = effect.as_ref()
        else {
            return None;
        };
        let i = usize::from(*slot);
        if t != slot || self.introduced.get(i) != Some(&false) {
            return None;
        }
        // "That player" is the opponent the target's words name.
        let named = matches!(&self.targets[i].what, TargetKind::Spell(Filter::And(v))
            if v.iter().any(|f| matches!(f, Filter::ControlledBy(PlayerRel::Opponent))));
        if !named {
            return None;
        }
        let target = self.target_mention(*slot, Case::Obj);
        Some(format!(
            "{{alt:choose {target}. That player may exile it|{target}'s controller may exile it}}"
        ))
    }

    /// "Target opponent looks at the top card of your library, then exiles it face down. You
    /// look at the top two cards of their library, then exile them face down. For each card
    /// exiled this way, the player who exiled it may play it for as long as it remains
    /// exiled. Mana of any type can be spent to cast spells this way."
    fn each_plays_what_they_exiled(&mut self, terms: &PlayTerms, e: &Effect) -> Option<String> {
        let any_type = PlayTerms {
            spend_any_type: true,
            ..Default::default()
        };
        if format!("{terms:?}") != format!("{any_type:?}") {
            return None;
        }
        let Effect::Seq(v) = e else { return None };
        let [a1, a2, b1, b2, g1, g2] = v.as_slice() else {
            return None;
        };
        let (p1, of1, n1, x1) = looks_and_exiles(a1, a2)?;
        let (p2, of2, n2, x2) = looks_and_exiles(b1, b2)?;
        let PlayerRef::Target(slot) = p1 else {
            return None;
        };
        let yours = matches!(of1, PlayerRef::ControllerOf(s) if matches!(s.as_ref(), Sel::This));
        let theirs = matches!(of2, PlayerRef::Target(t) if t == slot);
        if !yours || !theirs || !matches!(p2, PlayerRef::You) || x1 == x2 {
            return None;
        }
        let plays = |g: &Effect, p: &PlayerRef, x: Var| {
            matches!(g, Effect::GrantPlayPermission {
                who,
                what: Sel::Var(y),
                duration: Duration::Permanent,
                free: false,
            } if format!("{who:?}") == format!("{p:?}") && *y == x)
        };
        if !plays(g1, p1, x1) || !plays(g2, p2, x2) {
            return None;
        }
        let top = |n: i32, whose: &str| match n {
            1 => (format!("the top card of {whose} library"), "it"),
            n => (
                format!("the top {} cards of {whose} library", number_word(n)),
                "them",
            ),
        };
        let who = self.player(p1, Case::Subj);
        let (c1, i1) = top(n1, "your");
        let (c2, i2) = top(n2, "their");
        Some(format!(
            "{who} looks at {c1}, then exiles {i1} face down. You look at {c2}, then exile {i2} face down. For each card exiled this way, the player who exiled it may play it for as long as it remains exiled. Mana of any type can be spent to cast spells this way"
        ))
    }

    /// Instructions said together: (the text, how many instructions).
    pub(crate) fn libraries7_seq(&mut self, v: &[Effect], i: usize) -> Option<(String, usize)> {
        self.pay_that_much_life_to_draw(&v[i..])
            .or_else(|| self.search_for_each_controller(v, i))
            .or_else(|| self.cast_and_keep_of_those_cards(&v[i..]))
            .or_else(|| self.copies_the_spell_they_cast(&v[i..]))
            .or_else(|| self.that_nonland_card_gains(v, i))
    }

    /// "You may pay that much life. If you do, draw that many cards."
    fn pay_that_much_life_to_draw(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::PayOptional {
            who: PlayerRef::You,
            cost,
            then,
            otherwise,
        }, Effect::SetX {
            value: Value::EventAmount,
        }, Effect::If {
            cond: Condition::PrevHappened,
            then: draw,
            otherwise: not,
        }, ..] = v
        else {
            return None;
        };
        let life = cost.mana.is_none()
            && matches!(
                cost.parts.as_slice(),
                [CostPart::PayLife(Value::EventAmount)]
            );
        let draws = matches!(
            draw.as_ref(),
            Effect::Draw {
                who: PlayerRef::You,
                n: Value::X,
            }
        );
        let nothing = [then, otherwise, not]
            .iter()
            .all(|e| matches!(e.as_ref(), Effect::Noop));
        (life && draws && nothing).then(|| {
            (
                "you may pay that much life. If you do, draw that many cards".into(),
                3,
            )
        })
    }

    /// "For each player who controlled a permanent destroyed this way, search your library
    /// for a basic land card or a Desert card. ...": one search for that many cards.
    fn search_for_each_controller(&mut self, v: &[Effect], i: usize) -> Option<(String, usize)> {
        let [Effect::Store {
            var,
            sel: Sel::Before(b),
        }, Effect::SearchCards(spec), ..] = &v[i..]
        else {
            return None;
        };
        if !matches!(b.as_ref(), Sel::Var(vars::IT))
            || !matches!(v.get(i.wrapping_sub(1)), Some(Effect::Destroy { .. }))
        {
            return None;
        }
        let [part] = spec.parts.as_slice() else {
            return None;
        };
        let Value::CountPlayers(who) = &part.count else {
            return None;
        };
        let (who, c) = match who {
            PlayerFilter::History(c) => ("player", c),
            PlayerFilter::And(v) => match v.as_slice() {
                [PlayerFilter::Opponent, PlayerFilter::History(c)] => ("opponent", c),
                _ => return None,
            },
            _ => return None,
        };
        let Condition::SelNonEmpty(Sel::Matching(among, Filter::And(f))) = c.as_ref() else {
            return None;
        };
        let [what, Filter::ControlledBy(PlayerRel::Iterated)] = f.as_slice() else {
            return None;
        };
        if !part.up_to || !matches!(among.as_ref(), Sel::Var(x) if x == var) {
            return None;
        }
        let noun = self.noun_det(what, nouns::Det::A);
        let mut one = spec.clone();
        one.parts[0].count = Value::Const(1);
        one.parts[0].up_to = false;
        let search = self.effect(&Effect::SearchCards(one));
        // Said after what's searched for, as compare.rs words the card's text.
        let (head, rest) = search.split_once('}')?;
        if !head.starts_with("search your library for {alt:") {
            return None;
        }
        Some((
            format!("{head}}} for each {who} who controlled {noun} destroyed this way{rest}"),
            2,
        ))
    }

    /// "~ deals that much damage to them, then they may cast a spell from among those cards
    /// without paying its mana cost. You put a card from among them that wasn't cast this
    /// way into your hand."
    fn cast_and_keep_of_those_cards(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var,
            sel: Sel::Var(vars::IT),
        }, damage @ Effect::DealDamage { to, .. }, Effect::CastCard {
            who,
            what:
                Sel::Choose {
                    chooser,
                    filter: cast,
                    count: Value::Const(1),
                    up_to: true,
                    store: None,
                },
            free: true,
            optional: false,
        }, Effect::Move {
            what:
                Sel::Choose {
                    chooser: PlayerRef::You,
                    filter: kept,
                    count: Value::Const(1),
                    up_to: false,
                    store: None,
                },
            to: hand,
        }, ..] = v
        else {
            return None;
        };
        // The player dealt the damage casts.
        let same = format!("{who:?}") == format!("{chooser:?}")
            && matches!(to, Sel::Players(p) if format!("{p:?}") == format!("{who:?}"));
        if !same
            || still_exiled(cast) != Some((*var, true))
            || still_exiled(kept) != Some((*var, false))
            || format!("{hand:?}") != format!("{:?}", Destination::zone(ZoneKind::Hand))
        {
            return None;
        }
        // "That much" is the number just chosen, the highest.
        let highest = matches!(damage, Effect::DealDamage {
            source: Sel::This,
            amount: Value::Custom(c),
            ..
        } if c == crate::choices::HIGHEST_NUMBER);
        let d = if highest {
            "~ deals that much damage to them".to_string()
        } else {
            self.effect(damage)
        };
        Some((
            format!(
                "{d}, then they may cast a spell from among those cards without paying its mana cost. You put a card from among them that wasn't cast this way into your hand"
            ),
            4,
        ))
    }

    /// "If they do, you copy that spell. You may choose new targets for the copy. If they
    /// don't, you draw a card.": the spell the player just cast.
    fn copies_the_spell_they_cast(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [cast @ Effect::AsPlayer { effect, .. }, Effect::If {
            cond: Condition::PrevHappened,
            then,
            otherwise,
        }, ..] = v
        else {
            return None;
        };
        let (
            Effect::CastCard { .. },
            Effect::CopySpell {
                what: Sel::Var(vars::IT),
                count: Value::Const(1),
                new_targets: true,
            },
        ) = (effect.as_ref(), then.as_ref())
        else {
            return None;
        };
        let c = self.effect(cast);
        let mut s = format!(
            "{c}. If they do, you copy that spell. You may choose new targets for the copy"
        );
        if !matches!(otherwise.as_ref(), Effect::Noop) {
            let o = self.effect(otherwise);
            s.push_str(&format!(". If they don't, {o}"));
        }
        Some((s, 2))
    }

    /// "That nonland card gains "..."", after cards were exiled until a nonland card was.
    fn that_nonland_card_gains(&mut self, v: &[Effect], i: usize) -> Option<(String, usize)> {
        let modify @ Effect::Modify {
            what: Sel::Var(vars::IT),
            duration: Duration::Permanent,
            ..
        } = &v[i]
        else {
            return None;
        };
        let Some(Effect::RevealUntil {
            filter, found_to, ..
        }) = v.get(i.wrapping_sub(1))
        else {
            return None;
        };
        if found_to.zone != ZoneKind::Exile
            || self.noun_det(filter, nouns::Det::A) != "a nonland card"
        {
            return None;
        }
        let s = self.effect(modify);
        let r = s.strip_prefix("it gains ")?;
        Some((format!("that nonland card gains {r}"), 1))
    }

    /// "Activate only if ~ is exiled.": an ability of a card in exile says where it
    /// functions (CR 113.6b), unless its effect ("put ~ from exile onto the battlefield") or
    /// its condition ("only if ~ is suspended") does.
    pub(crate) fn activated_only_if_exiled(&self, a: &ActivatedAbility, body: &str) -> bool {
        a.zone == FunctionZone::Exile && a.condition.is_none() && !body.contains("from exile")
    }

    /// "Once during each of your turns, you may play a permanent card you own from outside
    /// the game or from your graveyard.": one permission for each place, with one use.
    pub(crate) fn once_each_turn_outside_or_graveyard(
        &mut self,
        abilities: &[Ability],
    ) -> Option<(usize, String)> {
        use crate::oracle::patterns::permission_grammar as grammar;
        let [a, b, ..] = abilities else { return None };
        let (AbilityKind::Static(sa), AbilityKind::Static(sb)) = (&a.kind, &b.kind) else {
            return None;
        };
        let (StaticEffect::PlayPermission(pa), StaticEffect::PlayPermission(pb)) =
            (&sa.effect, &sb.effect)
        else {
            return None;
        };
        if (pa.zone, pb.zone) != (ZoneKind::Outside, ZoneKind::Graveyard) {
            return None;
        }
        // (Each asks the quality of the cards in its own zone, as they are there.)
        let cards = |p: &PlayPermission| {
            let what = grammar::asked_of_the_cards(&p.what)?;
            let mut p = p.clone();
            (p.what, p.zone) = (grammar::besides_zone(what), ZoneKind::Graveyard);
            Some(p)
        };
        let (pa, pb) = (&cards(pa)?, &cards(pb)?);
        let once = Condition::And(vec![
            Condition::YourTurn,
            crate::kw::once_each_turn_cast::once_unused(""),
        ]);
        let when = |s: &StaticAbility| format!("{:?}", s.condition);
        if format!("{pa:?}") != format!("{pb:?}")
            || when(sa) != when(sb)
            || when(sa) != format!("{:?}", Some(once))
            || !matches!(pa.who, PlayerRel::You)
            || !(pa.lands && pa.spells)
            || pa.cost.is_some()
            || pa.flash
            || pa.top_only
            || format!("{:?}", pa.terms) != format!("{:?}", PlayTerms::default())
        {
            return None;
        }
        let n = self.noun_det(&pa.what, nouns::Det::A);
        Some((
            2,
            format!("Once during each of your turns, you may play {n} from outside the game or from your graveyard"),
        ))
    }
}

/// "Solved — You may look at the top card of your library any time and you may play lands
/// and cast spells from the top of your library."
pub(super) fn join_solved_top(a: &str, b: &str) -> Option<String> {
    let look = "Solved — You may look at the top card of your library any time";
    let play = b.strip_prefix("Solved — {alt:")?.strip_suffix('}')?;
    // (One block of alternatives: other words after it are the permission's terms.)
    if play.contains(['{', '}']) {
        return None;
    }
    let play = play
        .split('|')
        .find(|x| *x == "you may play lands and cast spells from the top of your library")?;
    (a == look).then(|| format!("{look} and {play}."))
}

impl Renderer<'_> {
    /// Notes what the earlier instructions `prev` revealed and drew (see
    /// [`Renderer::is_revealed_this_way`]).
    pub(super) fn note_reveals(&mut self, prev: &[Effect]) {
        for e in prev {
            match e {
                Effect::Custom(n) if n == crate::kw::parley::REVEAL_TOPS => {
                    self.tops_revealed = true;
                    self.drew_since_reveal = false;
                }
                Effect::RevealHand { .. }
                | Effect::RevealUntil { .. }
                | Effect::Dig { reveal: true, .. } => self.drew_since_reveal = false,
                Effect::Draw { .. } => self.drew_since_reveal = true,
                _ => {}
            }
        }
    }

    /// The cards "revealed this way" (see `value_results::this_way_sel`): each player's top
    /// card revealed together; or those a reveal instruction left in [`vars::DUG`], the cards
    /// revealed one at a time that it didn't ([`vars::REVEALED`], where a later draw leaves the
    /// cards drawn instead), and the cards revealed from a hand.
    pub(super) fn is_revealed_this_way(&self, s: &Sel) -> bool {
        let v = match s {
            Sel::Var(v) => return *v == crate::kw::parley::REVEALED && self.tops_revealed,
            Sel::Union(v) if !self.drew_since_reveal => v,
            _ => return false,
        };
        match v.as_slice() {
            [Sel::Var(a), Sel::Matching(b, Filter::Not(n)), Sel::Var(c)] => {
                *a == vars::DUG
                    && matches!(b.as_ref(), Sel::Var(x) if *x == vars::REVEALED)
                    && matches!(n.as_ref(), Filter::In(d) if matches!(d.as_ref(), Sel::Var(x) if *x == vars::DUG))
                    && *c == crate::kw::reveal_from_hand::REVEALED
            }
            _ => false,
        }
    }
}
