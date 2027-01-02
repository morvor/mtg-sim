# rulesguru: check the engine against every RulesGuru question

WHY: the user, Dec 24: "We should also leverage rulesguru as much as possible." RulesGuru (https://rulesguru.org) is a public
database of rules questions (1,487 on Dec 24, 2026) written by many people and reviewed by its admins, many of them judges. It's
an oracle nobody on this project wrote, for interactions of several cards, where our own tests are likeliest to share a
misreading. It isn't official: the CR, Oracle texts and rulings win over it, and an answer may predate a rules change.

## The site's terms (its About and API pages, read Dec 24, 2026): keep to them

- "Any individual or organization may freely utilize questions from RulesGuru for any non-commercial purpose so long as proper
  attribution is provided." The questions are "the intellectual property of Isaac King". So **never commit a question's or an answer's
  text** (this repository is public and MIT): describe the situation in your own words, and cite the question's id and link.
- "RulesGuru data may not be used for the development of machine learning models without first obtaining explicit permission."
  Nothing here may feed a model's training. The user says the engine is meant neither for that nor for commercial use
  ("Neither", Dec 24); if that changes, ask the site's owner first.
- The API (https://rulesguru.org/api/documentation/) allows one request every 2 seconds, but the site refused one every 6 (Dec 24) and one a
  minute (Dec 30): send one every five minutes, 20 questions a request (`count`, `previousId`), and stop at the first refusal.
  Fetch once, in rulesguru-1; the later sessions fetch only their own ids.
  Leave `from` out or generic: never the project's or the user's name.

## rulesguru-1: the tool, the triage and the first 58
DONE Dec 24. The 58 (rg-00): 42 agree, 9 covered, 7 differ, 0 outdated. The site has the tag "Unsupported answers" on 76 questions, not 58: the other
18, after id 4159, are batch rg-01. The API gave nothing for ids 2270-2329 and 4160-4163 (docs/rulesguru/README.md).


1. Fetch every question (all levels, complexities and legalities, `"tags":[]`) into the session's scratchpad, outside the
   repository. The API fails on some ids: step past them and list them.
2. `docs/rulesguru/index.tsv`: `id<TAB>status<TAB>test or register entry<TAB>note in our own words`, statuses `open`,
   `agrees` (a test pins it), `covered` (an existing test already asserts the same thing: name it), `differs` (see below), `outdated` (the
   rule or Oracle change that overtook it, dated), `out-of-scope` (docs/DEFERRED.md, tournament policy, untestable).
   `docs/rulesguru/README.md`: what it is, the attribution (RulesGuru, created by Isaac King, https://rulesguru.org), the terms above.
3. `rulesguru!(1234);` beside `cr!` and `ruling!` in crates/mtg-data (fails if the id isn't in the index), a check in
   `cargo test -p mtg-data` that the index and the citations agree, and `mtg-tools rulesguru-coverage` (counts by status).
4. The 58 questions tagged "Unsupported answers" (their authors say the rules don't settle them), about 20 of which touch no
   entry of our register. For each: what the engine does, whether an entry covers it, and what RulesGuru says.
5. Split the rest into batches of about 100 by the rules they cite, `docs/rulesguru/batches.tsv` (ids only).

## rulesguru-2 and on: one batch a session
Done: rg-10 (rulesguru-10, Dec 24): 77 agree, 10 covered, 3 differ (447, 4825, 6132, errors of theirs), 0 outdated; two engine bugs. Left to look at:
a permanent entering together with one whose "as this enters" pays life or discards (Vilis with Phyrexian Processor, Bone Miser with Heightened
Awareness) triggers on that: done by engine-fixes-dec24-2 (Dec 25; register `done-as-a-permanent-enters-is-part-of-its-entering`).

rg-08 (rulesguru-rg08, Dec 25): 80 of 100: 78 agree, 1 outdated (2106: the mana ability rule of August 2026), 1 differs (164: that rule, and an error of
the site's); five engine bugs and one of the compiler, three of them found by the review. The site answered HTTP 429 (too many requests) on the 81st, at
one every 6 seconds, one id a request, so nothing more was sent. The other 20 (batches.tsv) are open.
The coordinator, Dec 25: try them again on Dec 26 at the earliest, with the next batch: 20 questions a request, at most one request a minute; at another
429, stop for that day and report it. The same pace holds for every later batch (slower since Dec 31: see rg-11 below). (The merge left four engine bugs to this item, not five: xmage-tests-1 had one first.)

rg-08's other 20 and the first 33 of rg-11, up to id 525 (rulesguru-6, first half, Dec 30): 49 agree, 1 covered, 3 differ (521, 524, 525: errors of
theirs about tokens that Crafty Cutpurse or Gather Specimens gives to another player, register
`who-creates-a-token-that-enters-under-another-players-control`), 0 outdated. Four engine bugs. Met while testing 338: Panglacial Wurm could be cast from
below the top four cards an Aven Mindcensor leaves the search. Found by the review: it was offered again once the same search had found cards, and to the
searching player when Opposition Agent's controller decides; and Crafty Cutpurse's player created and owned the tokens it gives them ("if you would
create", "whenever you create" and "each player gains control of all creatures they own" went by that). One provisional entry:
`crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes`. The test of 524 expected the wrong owner.
Left as it is: 173's ten draws within a draw overflow the 2 MB stack of a test thread in a debug build, so its test takes a larger one. `mtg-sim`, `Session`,
the fuzzers and the settle and stack comparisons give their games 256 MB, and each draw within a draw uses up a replacement effect (614.5), so a game can't
nest without end. (The layers, combat and costs comparisons leave their games the default 2 MB, in release builds.)

The rest of rg-11, from id 526 (rulesguru-6, second half, Dec 31): 39 agree, 1 covered (675), 3 differ (526: Crafty Cutpurse with Gather Specimens,
provisional `crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes`; 1520: the user's `entering-counters-dont-count-as-it-enters`, where the answer is
recorded as evidence against it; 4325: provisional `companion-stays-revealed-outside-the-game`), 1 outdated (2205: since the rules of September 19, 2025 a
modal double-faced card can transform, 701.27a). No engine bug.

The whole of rulesguru-6: 97 questions of the two batches done (88 agree, 2 covered, 6 differ, 1 outdated). Eight of rg-11 weren't fetched then (6477 6514
6670 6886 7167 7233 7419 7758); rulesguru-7 did them.

**The pace of requests from now on:** at one request of 20 questions a minute the site answered HTTP 429 at the sixth download (the seventh request, with a
trial before the first). Three more requests went out after that refusal, by a mistake: the downloads of the two batches were chained, and the second ran
although the first had been refused. So a later session waits five minutes between requests (`PAUSE` in `scripts/rulesguru_fetch.py`) and sends nothing
more that day after the first refusal (the script keeps the date of a refusal in the download folder and won't run with that folder again that day).

The last eight of rg-11 and the first 36 of rg-12, up to id 821 (rulesguru-7, first half, Jan 1): 36 agree, 8 covered, none differs. 60 had been read the
other way, against RulesGuru, until the review: a card exiled until a permanent leaves the battlefield stays exiled if that permanent left the game phased
out with its owner, as the glossary's "Leaves the Battlefield" says (`exiled-until-a-phased-out-permanent-leaves-the-game`, decided by the rules). If only
its controller left, the rules don't quite say (provisional `phased-out-permanent-exiled-as-its-controller-leaves`).
Engine bugs (five): the card of 60 returned, once something else happened; a spell resolving among three or more effects that replace its move to a graveyard
had its controller choose twice (7419), and was offered effects out of its controller's range of influence (801.13); creatures that no legal band could have
were offered for one (620); and "one or more cards" discarded weren't found in the graveyard once madness had put one there (400.7k: Toluz, Conspiracy
Theorist, Pure Intentions). Compiler (three): "return it from your graveyard" found a card that had gone to exile instead (254: Aether Rift; Pure Intentions,
Sivriss), and so did other wordings of it (Sand Golem, the fourth Yidaro cycled, Sproutback Trudge, Syrix); and Builder's Bane counted artifacts that were
exiled instead. When a question is about a term, look it up in the glossary too: it has conditions the rules leave out.

rg-12 from id 919 (rulesguru-7, second half, Jan 1): 51 agree, 7 covered, 6 differ (1208 and 2777: `aura-without-enchant-enchants-nothing`, which Immovable
Rod's ruling settles; 5954: `effects-go-on-applying-to-a-phased-out-permanent`, settled from outside sources; 4834: dredge counts its own number of cards,
whatever Bruvac makes of the mill; 5863: suspending needs priority; 5308: an error of arithmetic for the cards filled in), 0 outdated. Changes: "becomes a 1/1
Blinkmoth artifact creature .... It's still a land." replaces earlier creature types (7715, provisional
`typed-artifact-creature-replaces-creature-types-though-still-a-land`: open, for the user); a face-down card under a face-up merged permanent gave it its
printed abilities (1899, which rulings-oct26-4 found and fixed at the same time), and now gives it the ward {2} it has face down by disguise or cloak, until
it's turned face up (provisional `a-disguised-or-cloaked-component-gives-ward`). Found by the review: a face-down token that wasn't a copy of a card, or a
face-down merged permanent with a token on top, couldn't be turned face up; Hauntwoods Shrieker took a face-down copy of a creature for a creature card; and a
copy of a face-down spell became a face-down token that could be turned up as the original card (`a-copy-of-a-face-down-spell-is-face-up`).

The whole of rulesguru-7: 108 questions (87 agree, 15 covered, 6 differ, 0 outdated). With it rg-11 and rg-12 are done, and no longer in `batches.tsv`.

rg-13 up to id 1881 (rulesguru-8, first half, Jan 1): 47 agree, 4 covered (798, 893, 1022, 1040), 2 differ, 0 outdated. 79: a token created as a copy of a
transformed permanent is double-faced and has its front face's mana value, not 0 (provisional
`token-copy-with-its-back-face-up-has-its-front-faces-mana-value`: the rules of April 14, 2023 and Wizards' notes of 2025 speak for it, the last sentence
of 712.6d and "A creature that's a copy of either has a mana value of 0." against it). 992: Radiate copies a spell for each other permanent every one of
its targets could be (707.10d), not for one that only one "target" could be. In 686 and 1013 a face-down permanent has no "if it would be put into a
graveyard" ability (`own-ability-about-a-move-applies-only-if-the-permanent-has-it`).
Engine bugs of the implementer (three): double-faced copies with the back face up had mana value 0; copies of a spell that had left the stack lacked the
text spliced onto it (1043: epic; storm of a countered spell); and an Aura returned "attached to that creature", when that is both cards of a melded
permanent, went to the first without a choice (12). Found by the review (six): what a static ability makes a copy of a back face or of a melded permanent
(Metamorphic Alteration), or what had been such a copy as it left, kept its own card's mana value, as the code looked only for the copy effects of resolved
spells; so did what was entering as such a copy when Thunderous Velocipede asked for its mana value, and a manifested card (614.12); a double-faced card
that Ertai's Meddling puts back as a copy of a spell with its back face up was the card turned over, not a copy; "Create a token. When you do, ... that
token" with twice as many tokens had each ability be about all of them, not the one created that time (603.12a: Dáin Ironfoot, Forum Filibuster,
Ratonhnhaké꞉ton); Curse of the Werefox's fight happened once with two Roles; and in "each player ..." the first player's "when they do" was counted by the
last player's tokens (no card says it yet). That the controller of each Equipment or Aura chooses which of several objects an effect attaches it to
(301.5c, 303.4d), rulings-notes-4 found and fixed at the same time.
Open beside 79: a merged permanent with a back face on top isn't double-faced (731.2i), so to the letter its mana value is 0; the engine gives it the front
face's (provisional `merged-permanent-with-a-back-face-on-top-has-the-front-faces-mana-value`).
To watch for: "that token" and "that creature" can be several objects (Doubling Season, Chatterfang, both cards of a melded or merged permanent), so ask
which of them each instruction is about and who chooses; and ask the layer system (`GameObject::copiable_changes`) whether something is a copy, never
`Game::effects`, which has no static abilities in it.

rg-13 from id 1916 (rulesguru-8, second half, Jan 1): 48 agree, 2 covered (2143, 7699), 2 differ (4238: RulesGuru takes for granted that an Aura that
would be a creature on the battlefield can enter as an Aura, against `aura-judged-as-it-would-be-on-the-battlefield`, settled from outside sources; 6965: the
card the site filled in is the noncreature back of a creature card, which the Aura can't target), 0 outdated. No question showed a bug by itself. Found by the
review, playing them on with other cards, four in the engine, all about copies of spells. Two of them: a copy of a spell that escaped had escaped too, so a token
copy of Phlage, Uro or Kroxa stayed on the battlefield (702.138b); and a card Ertai's Meddling puts back onto the stack kept what only a cast spell has (the mana
spent, having escaped, a Dragon controlled as it was cast). rulings-notes-4 found the other two at the same time and landed first: a copy of a spell whose offspring
cost was paid made no 1/1 token, and Ertai's Trickery didn't take a copy of a kicked spell for a kicked one. The readings of both items are put together in three
entries: `copied-spell-counts-as-cast-for-the-originals-costs` (settled from outside sources), `a-copy-of-an-escaped-spell-didnt-escape` (decided by Phlage's ruling;
rulings-notes-4 had it the other way) and `a-copy-of-a-compleated-spell-has-the-choice-to-pay-life` (provisional and close: a judge's column answers the very
question the other way; for the user).
To watch for: when a whole batch agrees, play each question on with the other cards, keywords and costs its rule is about; that is where the bugs were. What a
copy of a spell doesn't have of how the original was cast is all in `copy::not_cast`: the costs paid and choices made stay, what only casting gives goes. A
condition that says "was cast" or "the player who cast it" can go either way for a copy, so look each one up. And a fault put into the engine shows nothing until
it's in the code the test runs through: five of the first 32 had to be moved.

The whole of rulesguru-8: 105 questions (95 agree, 6 covered, 4 differ, 0 outdated). With it rg-13 is done, and no longer in `batches.tsv`.

For each question, in this order:
1. Read the question and work out the answer from the CR in data/, the Oracle texts and the rulings **before** reading RulesGuru's.
2. Write the test, asserting the answer the rules give (`cr!`, `ruling!`, `rulesguru!`), **before** running the engine on it. Never fit
   an expected value to what the engine did. The site fills card names into templates: a test with one fitting card is enough.
3. Compare the three: the rules reading, RulesGuru, the engine.
   - All agree: `agrees`. An existing test already asserts exactly that: `covered`, no new test.
   - The engine alone differs: an engine bug. Fix it generally, with the test.
   - RulesGuru differs from the rules reading: an investigator and a skeptic (effort max) on the current CR text; then `outdated`,
     or an error of theirs, or a provisional entry when the rules leave it open.
   - RulesGuru contradicts an entry **the user decided**: change nothing; record it in the entry's Why as evidence against, and
     put it first in your report.
Reviewer at effort max before landing; the reviewer re-derives every `outdated` and `covered` and 20 of the `agrees`.

DONE when no question is `open`, and each `differs` has a fix, a dated reason or a register entry the user has seen.
