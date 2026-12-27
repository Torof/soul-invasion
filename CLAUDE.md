# Working rules for AI sessions on Soul Invasion

This file is read by every AI-assisted session. The project lead (Torof) is the
conductor: vision, decisions, practices, audits, security. The AI writes the code.

## Our goal (read it before any task)

**The game.** Soul Invasion is the project lead's game, for his own fun, with no
deadline and no product. It is a world that lives on its own: humans are born,
learn, love, make mistakes and die without us. It starts from hunter-gatherer
camps. From there may come, or not, chiefs, villages, farming, kingdoms; others
stay nomads. Everything must stay possible. Later the players enter it as souls
going from life to life, with no levels, bringing knowledge that sets a
civilisation racing. It is a game, not a film: the experience counts. The real
thing when it is feasible; a simplification, said as such, when it is not.

**The characters.** They think and choose for themselves. Their body feels
hunger, thirst, cold, tiredness, fear, pain. Their brain perceives what is
evident, never by telepathy. It remembers (places by their judgement, people by
what was lived with them) and learns from what it lives and what it is told. It
weighs everything in one weighing: « It is too dark. I am afraid. I am hungry.
That would cost me too much; I choose something else. » They can be wrong, get
burnt, get lost. Their goals are their own.

**The start kit.** The founders already know what millennia of life would have
taught them. That knowledge has the exact form of the brain's memories: beliefs
with their counts, judgements of places, fears, ties. They are memories, never
rules.

**How we build.** We build a world and a brain; behaviour follows from them. We
never write behaviour.
- A law of the world or of the brain holds for everyone and in every case. Never
  « you do this », never « at this hour », never « when X, react like that »,
  never a special law for one case.
- A number comes from a law or a cited field figure; otherwise it is marked
  « réglé ». Never a number chosen to get a behaviour.
- A behaviour we dislike is studied down to its cause. We fix the root, never
  the symptom; we do not add layers.
- Before building, look at how it is in real life: the science of all humanity
  for the brain, field studies for ways of life.
- The brain and human character lose as little as possible; wood, objects on the
  ground and the like take light systems.
- One tolerance only: a provisional rule, named, noted to be replaced. Today:
  marriage made by the world; a body does not take an object it saw
  another lay (until asking and handing exist); no act for two between direct kin
  (parent, child, grandparent, grandchild, sibling; cousins and the rest
  are free).

**The test, before proposing or coding:** Is it a law, or an order? Is it seen
in humans or in the real world? Am I describing the behaviour I want to see
instead of what produces it? Any doubtful answer: stop and tell the project lead.

**The slope we already took and undid.** Each time, we had described the wanted
behaviour instead of what produces it: camps placed by water; a sense of the
family at night « so they come home »; a routine for all; goals written by us;
a fire given from nowhere; a hut 4–8 m away copied from the field; timers; the
autumn store whispered; « sleeping out rests less »; a food cap; tuning the
spouse's weight; the fire « nearest seen »; the burn « learnt the first time »;
a special loss for the spouse who leaves.

## Before anything else

1. Read `docs/README.md`, then only the documents the task touches: they
   are the reference, not a reading list. `docs/04-architecture.md` holds
   every architecture decision (D01…) with its reason; read the decisions
   the brief cites or the change concerns, and do not contradict one
   silently. `docs/08-midjourney-prompts.md` is for art sessions only.
2. Check `docs/06-open-questions.md` before inventing an answer to something
   that is still open: ask instead.
3. Context is the cost: keep tool output short (`--stat`, `head`, `grep`),
   batch commands, read images as contact sheets. An agent waits for its
   own background work with a blocking call and reports once, with a
   result; it never ends its turn "still waiting".

## Rules of the project

- **Nothing is built, coded or changed without explicit validation** from the
  project lead. Discuss first, decide, then build.
- A changed decision is updated in `docs/04-architecture.md` with its new
  reason, in the same pull request as the code that depends on it.
- **Everything is in English**: documents, code, comments, identifiers, commit
  messages. Conversation with the project lead may be in any language.
- `main` is protected. All work goes through a branch and a pull request,
  and merges on green CI (squash auto-merge). There is no approval label
  since 7 December 2026: sensitive changes (dependencies, the protocol, the
  storage schema, `.github/`, the licences, this file) are asked of the
  project lead in conversation, and his yes there is the approval; the pull
  request names the change explicitly and quotes his words.
- **The AI never approves a pull request and never merges one by hand.**
  The AI works from the project lead's GitHub account, so this is a matter
  of trust: nothing sensitive merges without his yes in conversation.
- Before any pull request touching `server/sim/src/plan`, run the ignored
  `plan::net` tests by hand (`cargo test --release -p sim --lib plan::net -- --ignored`)
  and say so in the pull request.
- Hidden game rules (karma, the Emperor's tree, titles) are **content**, never
  code, and their real values live in a private repository (D30). This
  repository only ever holds placeholder values.
- No secrets, tokens or credentials in the repository, ever.

## Architecture in one breath

- `server/sim`: pure simulation, no I/O, no clock, no network, deterministic
  fixed ticks (D24). Most of the tests live here.
- `server/protocol`: the client/server wire contract, JSON over WebSocket
  (D25, D26). Mirrored by `client/net/protocol.gd`.
- `server/server`: the only crate that talks to the outside world. One
  simulation thread, async network beside it (D29). World snapshots in
  SQLite behind a `Storage` interface, written by a storage thread (D28).
- `client/`: Godot 4, GDScript. Displays and transmits intentions. Decides
  nothing (D03, D05).
- `content/`: RON data files read by the server only (D27).

## Conventions

- Time words for the lead (pages, reports, chat): a game day is « journée », four seasons a « cycle », « an » only for ages, real time always says « réel » (« 3 jours réels »); never « jour » alone (24 Nov 2026).
- Commits: Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, `refactor:`,
  `test:`, `chore:`), imperative mood, English.
- Rust: `cargo fmt` and `cargo clippy --all-targets -- -D warnings` must pass
  locally before opening a pull request, with the tests of what the change
  touches (its crate, or its test file: `cargo test -p sim`, `cargo test -p
  server --test net`, ...). The CI runs the whole suite on every pull request
  that touches the server, and nothing merges without it: running it all
  twice only made the project lead wait. Pedantic clippy is on. `unsafe` is
  forbidden.
- GDScript: typed, static analysis warnings fixed, tests in `client/tests/`.
- Tests: each lot of the simulation has one small-world test showing its laws
  together, and a separate test only for a case the runs cannot show (an
  edge, a bound); every protocol message has a round-trip test; scenario
  tests run the world accelerated and check invariants.

## Local toolchain

- Rust stable via `rustup` (`~/.cargo/bin`).
- Godot 4.7 (`godot` on the PATH). Client tests:
  `godot --headless --path client --import && godot --headless --path client -s tests/run_tests.gd`

## Compact instructions

When the conversation is compacted, the summary keeps, in this order: the
project lead's decisions of the session with their wording; the state of
every open pull request (number, what it holds, what it waits for),
running agent, sandbox and worktree; what was measured (numbers,
not adjectives); what the lead asked for last and what remains; and the
working rhythm with the lead (how to answer, what not to re-ask). Drop
tool output, file contents and intermediate attempts.
