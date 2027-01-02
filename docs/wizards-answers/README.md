# What Wizards' rules team answered on Bluesky, checked on this engine

Three people who write or wrote Magic's rules at Wizards of the Coast answer players' questions on Bluesky, often on situations no ruling
covers. Each statement of theirs on play has a row here, so that nothing is done twice and a question can be looked up by its cards.

| `who` | Account | Who |
|---|---|---|
| `Dunks` | `wotcjess.bsky.social` | Jess Dunks, Game Rules Architect |
| `Levine` | `raginglevine.com` | Eric Levine, Game Rules Manager |
| `Tabak` | `wotcmatt.bsky.social` | Matt Tabak, rules manager in earlier years |

## What a statement is worth

Strong evidence, not a ruling. The Comprehensive Rules in `data/`, the cards' Oracle texts and the rulings win over a post; where they are
silent or can be read two ways, a post is the best evidence there is. The tag `#WotCstaff` marks a post as written in the person's official
capacity; many answers don't have it. Look at the date (a rule may have changed since), at the hedges ("I'd expect", "off the top of my
head"), and at whether the person took it back later: the note says so. One of them contradicting another, or themself, settles nothing.
A test asserts what the rules say; the post is named beside the `cr!` and `ruling!` citations in a comment.

## Terms

The posts are other people's texts. Never copy one, nor the question it answers: describe the situation in our own words and give the post's
address and date, with at most a sentence quoted of what the Wizards person said. Never name the person who asked. The feeds stay outside
the repository.

A post's address is `https://bsky.app/profile/<account>/post/<id>`.

## The index

`index.tsv` has a row for each statement, by date: `post` (the ids of its posts, the main one first, separated by spaces), `date` (of the
main one), `who`, `cards` (those the statement or its question names, or examples of what they describe; `-` if none), `status`, `batch`,
`ref` (tests as `tests/<dir>/<file>.rs::<fn>` in `crates/mtg-engine` and register entries that cite the post or that it bears on as `interp:<id>`,
separated by `; `) and `note`: the situation, an arrow, the answer, and in brackets the hedges and what the rules in `data/` say.

| Status | Meaning |
|---|---|
| `open` | testable, not played out here yet |
| `agrees` | the rules and the engine agree with the statement, and a test written for it says so (an older test may be named with it) |
| `covered` | an older test, named, already asserts the same thing |
| `differs` | the engine does something else, for a reason that the test or the register entry named gives |
| `register` | nothing to play out: it only bears on a judgment call of the register, named |
| `unsettled` | the person gave no definite outcome |
| `withdrawn` | the person took it back |
| `outdated` | a dated rules or Oracle change overtook it |
| `out-of-scope` | nothing an engine can test: why a card is worded as it is, tournament policy, plans, mistakes in a text since corrected, cards of `docs/DEFERRED.md` |

`batch` numbers the testable rows in groups of about a hundred, so that they can be taken in parts; statements that share a card are in the
same batch. A row keeps its batch when its status changes. A row may be `open` although a test already covers it: look before writing one.

`cargo test -p mtg-data` checks that the rows are well formed and that the tests and entries they name exist
(`crates/mtg-data/src/wizards_answers.rs`).

## Newer posts

Read so far, up to Jan 1, 2027 (nothing on play since Dec 30, 2026):

| `who` | First post read | Newest post read |
|---|---|---|
| `Dunks` | Jan 14, 2026 | `3n2ll4ehifc26` (Nov 18, 2026) |
| `Levine` | Sept 2, 2023 | `3n5w5dtxeos2v` (Dec 30, 2026) |
| `Tabak` | July 3, 2023 | `3n5zsz4cyoc2z` (Jan 1, 2027) |

Bluesky's public interface gives an account's posts and replies, newest first, without an account of one's own:

```
https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed?actor=<account>&limit=100&filter=posts_with_replies
```

Each answer has a `cursor`; add `&cursor=<it>` for the next hundred, and stop at the newest post read (the last part of a post's `uri` is its
id, and ids sort by time). A reply comes with its parent and the thread's first post, which is usually the question. Wait three seconds between
requests. Skip reposts and other people's posts. Then add a row for each statement on play, give the testable ones the next batch number, look
for register entries they bear on, and update the table above.
