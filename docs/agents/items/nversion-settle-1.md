# nversion-settle-1: a clean-room reference for state-based actions and putting triggered abilities on the stack (CR 704, 603.3, 117.5, 101.4)

WHY (user approved #4, Dec 10): referent-sweep-1 (1a468f64) found the last static gap to be the order of
simultaneous triggered abilities (CR 603.3b with APNAP, 101.4), and recommended a small clean-room reference on
scripted multiplayer boards rather than a Forge run. The cycle that produces those triggers — state-based actions
performed simultaneously and repeated until none apply, then triggers put on the stack in APNAP order, then the
check repeated (CR 117.5, 704.3) — is one unit; build a reference for that whole cycle. A later item
(nversion-settle-2) compares it with crates/mtg-engine's sba.rs/triggers.rs settle loop.

## Clean-room rule (hard)
Do NOT read crates/mtg-engine/src or its tests, the other *-ref crates, docs/interpretations, docs/agents reports or
item files about state-based actions or triggers, or docs/agents/engine-gaps.md. Work only from
data/comprehensive-rules.txt (and its examples), card rulings (data/rulings.jsonl.gz) and Oracle text
(data/oracle_cards.jsonl.gz). The reviewer subagent checks the same; tell every subagent this rule.

## Work
- A new crate `crates/mtg-settle-ref` with its own small model: players (life, poison, drew from empty library,
  teams, turn order, active player, multiplayer "leaves the game" with what that removes, 800.4), permanents and
  cards with the characteristics SBAs read (toughness, damage marked, deathtouch damage, loyalty, defense, +1/+1 and
  -1/-1 counters, legendary/world/planeswalker names, Auras and Equipment and what they're attached to and may be,
  battles and protectors, tokens and copies off the battlefield, Sagas and lore counters, Rooms if simple), and
  pending trigger events with the triggered abilities they match (as data: controller, source, intervening-if as a
  boolean the caller supplies).
- Functions: (1) one simultaneous SBA check (every 704.5 sub-rule the model can express, 704.6 variants as options),
  returning every event performed together; (2) the 117.5 loop: SBAs repeated until none, then triggered abilities
  waiting to be put on the stack are put there in APNAP order (each player orders their own, 603.3b), then the loop
  repeats; with decision points for each player's ordering (Policy: first listed or scripted) so a harness can replay
  our engine's choices; (3) "legend rule" and "world rule" choices as decision points too.
- Its own tests: every example in CR 704, 603.3 and 117.5 it covers, plus card rulings of SBA- and trigger-order-heavy
  cards (check each card's Oracle text first): Platinum Angel, Lich's Mastery, Phyrexian Unlife, Worship, Gideon of
  the Trials, Teferi's Protection, Hallowed Moonlight is not this — skip, Blood Artist, Zulaport Cutthroat, Grave
  Pact, Butcher of Malakir, Kokusho, Mirror Gallery, Brothers Yamazaki, Sakashima, Necropotence-type draw — skip,
  Lich, Nefarious Lich, Sylvan Library — skip, Saga final chapter + sacrifice ordering, Rhythm of the Wild — skip;
  choose cards whose rulings speak of simultaneous SBAs or trigger order and quote them with `ruling!`. Cite `cr!`.
- A clear serde JSON input format so nversion-settle-2 can feed it states extracted from our engine.
- Where the CR is ambiguous, write the reading you took in the crate's README (not the register).
Report (docs/agents/reports/nversion-settle-1.md): what it covers, what it doesn't, its readings, and what the
comparison harness will need.

Effort high; reviewer at max checks the clean-room rule and the rules reading. Parallel sessions: several (touches no
engine file). Merge the branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.
