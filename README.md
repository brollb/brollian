# brollian

Rust lints for the review comments **clippy does not cover**.

Each rule here was written by hand in review often enough to be worth mechanizing, and was
checked against a real corpus before being added: a few hundred review comments across
several dozen Rust PRs in a large production codebase.

```
brollian src/                        # check a tree
brollian --list                      # what it knows, and which tier
brollian --only ignored-errors       # one rule
brollian --print-config              # settings in effect, and where they came from
brollian --no-fail                   # report, exit 0

brollian --confirm --diff master...  # what this change adds, for a reviewer
```

Exits non-zero when a **deny**-tier rule reports, so it drops into pre-commit or CI
unchanged.

## Two tiers

A rule is either `deny` or `confirm`, and the line between them is whether the rule can be
wrong about the *code* or only about the author's *intent*.

A **deny** rule reports something the code says plainly — an error is discarded, a crate
root holds logic. It runs by default and a finding fails the run.

A **confirm** rule reports a decision the syntax cannot settle either way. It exists to
make that decision explicit rather than default, so its findings are questions, and a
question that fails CI is a gate wearing a different name. Confirm rules are opt-in
(`--confirm`, or naming one with `--only`) and **never affect the exit code**. They are
for a human or an agent reading a diff.

## Rules

| rule | tier | flags | why clippy can't |
|---|---|---|---|
| `ignored-errors` | deny | `if let Err(e) = x { <only logging> }` | no lint exists |
| `pseudo-builder` | deny | a constructor plus chained by-value `self -> Self` setters | no lint exists; `new_without_default` and `return_self_not_must_use` fire nearby but ask for unrelated things |
| `error-naming` | deny | an error type not named `…Error`, or named for a subsystem rather than the operation | `enum_variant_names` is about variants sharing an affix, not about what the type is called |
| `newtype-privacy` | deny | a newtype whose inner field is `pub` | no lint exists; the wrapper still compiles, it just stops separating anything |
| `crate-root-logic` | deny | a `lib.rs` holding logic rather than docs and re-exports | not a lint-shaped question at all — it is about where code lives |
| `visibility` | confirm | every `pub` declaration a change adds | `unreachable_pub` proves a `pub` is *unreachable*; nothing can prove a reachable one is *wanted* |
| `silent-wildcard` | confirm | a `_` arm absorbing variants of an enum the other arms enumerate | `wildcard_enum_match_arm` wants every variant named always; this asks only where exhaustiveness was being attempted |
| `log-only-arm` | confirm | a two-arm `Option`/`Result` match where one arm only logs | `manual_inspect` only rewrites `.map(\|v\| { log; v })`; it says nothing about a `match` |
| `conversion-by-match` | confirm | a `match` turning one type into another, written inline | no lint exists; `manual_inspect` and friends rewrite closures, none ask where a conversion belongs |
| `prefer-iterators` | confirm | a loop that builds one list from another, via `continue`/`break` and `push` | no lint reads the whole shape: `needless_range_loop` wants an index loop, `manual_flatten` one fixed nesting, and none of them see `continue`-as-filter or a bare `loop` stepping an iterator |
| `prefer-partition` | confirm | a loop filling two collections in one pass | no lint exists; `prefer-iterators` stops at one list by design |
| `combinator-chain` | confirm | a method chain longer than `max-chain` (4): bind a stage to a name | no lint counts a spine: `cognitive_complexity` asks about a whole function, and rustfmt only breaks the line |
| `detached-spawn` | confirm | a spawn whose returned handle is dropped at birth | no lint reads ownership: a dropped `JoinHandle` is a type-level fact, and the `if let Err` shape *looks* handled |
| `flag-argument` | confirm | a bare `bool` parameter the call site cannot read | no lint reads intent: the blindness lives at the call site, and the definition is all a linter sees |
| `fragile-drop` | confirm | a `Drop` impl that can panic or block | no lint exists; `await_holding_lock` is about `.await`, not about destructors |
| `prefixed-fields` | confirm | struct fields sharing a prefix (`pod_uid`, `pod_name`, `pod_namespace`), at two when all are `Option` | `struct_field_names` fires only when *every* field shares an affix, which is the case this rule leaves alone |

### `ignored-errors`

Both forms discard the error. The `if let` reads like handling, so a reader has to check the
body to learn nothing recovers; `let _ =` says so at the binding.

```rust
// flagged
if let Err(e) = std::fs::remove_file(&path) {
    warn!(error = %e, "failed to unlink cache file");
}

// not flagged — the body does work
if let Err(e) = durable.upload(&key, &location).await {
    warn!(error = %e, "upload failed");
    queue.yield_turn(&key);
    continue;
}
```

A guard or an `if`/`else` **around** the logging is still log-only — the condition asks a
question, it does not have an effect. An `else` on the outer `if let` is a real two-way
branch and is left alone, as is an empty body, which is a deliberate silent drop.

Suppress a line with `// brollian:allow(ignored-errors)`, on the line or the one above.

### `pseudo-builder`

Half a builder costs what both whole answers give you. A real builder can require what must
be set and validate once at `build()`; a plain constructor makes the required arguments the
signature. A type constructed and then reconfigured can be observed in a state the
constructor never promised.

```rust
// flagged — and the failure is real: `start()` later does
// `.ok_or_else(|| "ControlHandler::start without agent")`
impl ControlHandler {
    pub fn with_agent(agent: Arc<Agent>) -> Self { … }
    pub fn on_connection(mut self, connection: ConnectionId) -> Self { … }
}
```

Matched on the shape, not the `with_` prefix, so a chained `enable_jitter(mut self) -> Self`
is the same finding, and so is a plain `self` setter that rebuilds the value,
`with_backend_name(self, name) -> Self { Self { backend_name: name, ..self } }`. A plain
`self -> Self` taking no argument is left alone: with nothing passed in it sets nothing, and
that is the shape of a consuming transform like `normalized(self) -> Self`. A `&mut self`
setter is an ordinary setter and left alone, as is a typestate transition (it returns
another type) and a trait impl (it cannot choose its signatures). One finding per type, not
per setter — the setters are one design decision.

Test code is held to the rule by default, since it is a deny rule. A project that would
rather let a `#[cfg(test)]` knob on a production type stand — `fail_punch_after(self, n)` to
inject a fault — sets `skip-test-code = true`: setters under `#[cfg(test)]` (on the method,
its impl block, or a module) and whole test files are then left alone.

### `error-naming`

Two checks, because the convention has two halves and they do not hold equally well.

**The suffix half is crisp.** A type that derives `Error` and is not named `…Error` reads as
an ordinary value everywhere it appears — `Result<T, DaemonRefusal>` does not say which
parameter is the failure.

```rust
// flagged
#[derive(Debug, thiserror::Error)]
pub struct DaemonRefusal { … }
```

**The shape half is a heuristic, deliberately.** `UploadError` names its operation in one
word; `TransportError` names a subsystem and leaves "which call failed" to the reader. A word
count cannot tell those apart, so `min-words` starts at the convention's floor of three and is
meant to be tuned against a real tree. An acronym counts once, so `ParseS3EndpointError` is
four words rather than six.

On the corpus the suffix check found the error types that had been renamed by hand in
review, which this rule was written from, and the shape check roughly doubles the count at
`min-words = 3`.

### `newtype-privacy`

`struct WorkerId(Uuid)` exists so the compiler refuses to mix it with any other `Uuid`. A
public field hands the value back at every call site — `id.0` is a `Uuid` again — so the
wrapper becomes a formality.

```rust
pub struct WorkerId(pub uuid::Uuid);   // flagged
pub struct WorkerId(uuid::Uuid);       // with `into_inner()` where callers need it
```

Two shapes are exempt because a public field is the idiom there, and both are **visible in
the file** rather than needing a config entry:

- a type built by hand under `#[cfg(test)]` (including `cfg(any(test, …))`)
- a type a framework destructures, which is what an `impl FromRequestParts`/`FromRequest`
  says — a handler writes `BearerToken(token): BearerToken`

Only a single unnamed field counts: two is a pair and named fields are a record, and neither
has one wrapped value whose identity the wrapper is protecting.

On the corpus the guards removed about a third of the candidate declarations: `Mock*`
doubles go on `#[cfg(test)]`, axum extractors on their `FromRequest` impls, and the rest on
their paths.

A third exemption comes from the path: a whole file of test code carries no `#[cfg(test)]`
to read, so `testing.rs`, `test_support.rs`, a `foo_test.rs` sibling and anything under
`tests/` or `benches/` are skipped. Turn that off with `skip-test-code = false`.

### `crate-root-logic`

`lib.rs` is the first thing a reader opens, and its job is to say what the crate contains and
where to find it. Logic living there has no name of its own to be found under.

`mod`, `use`, `pub use`, type aliases and constants are what a root is for, so none of them
count. An `impl` block counts once — it is one thing to move, not one per method. Items under
`#[cfg(test)]` do not count: tests in the root are a separate question from logic in the root.

A root that must hold an entry point is exempt, and the file says which — a
`#[proc_macro_derive]` or a `#[pymodule]` has nowhere else it can legally live.

On the corpus the findings were crates holding a dozen or more items in the root. Derive and
pyo3 crates drop out on their entry points, and a crate with one newtype and its two impls
sits exactly at the ceiling.

Unlike the other rules the fix here is a move rather than an edit, so adopting it is real work
rather than a one-line change.

### `visibility`

Visibility is the one property of an item that cannot be checked by reading the item.
`pub fn drain` is right if callers outside the crate drain and wrong if they do not, and
the declaration does not say which. So this rule proves nothing: it lists the `pub`
declarations whose visibility the author chose, and asks of each whether a narrower answer
would do.

It leaves out everything where `pub` was not a choice — an item in a trait or a trait impl
takes its visibility from the trait — and everything already narrowed, since `pub(crate)`
and `pub(super)` are the answer rather than the question. `pub use` is off by default for
the same reason: a re-export is how a crate narrows what a module exposes.

```rust
pub struct PeerAddress {   // confirm: is this crate's API, or pub(crate)?
    pub host: String,     // a field is its own decision, separate from the type's
    scheme: Scheme,
}
```

**It is only usable against a diff.** On a large tree it reports thousands of declarations —
which is not a finding, it is an inventory. `--diff` narrows it to the lines a change added:

```
brollian --confirm --only visibility --diff master... src/
```

On a 40-file branch that is under two hundred rather than thousands. `--diff` takes any
revision git takes, so `master...` compares against the merge base, which is what a pull
request shows. It applies to both tiers — on a legacy tree it is also how a deny rule
reports only what a change introduces.

A rule that reports several items as one finding — `pseudo-builder`'s setters,
`flag-argument`'s flags, `crate-root-logic`'s items, `fragile-drop`'s calls — sits at the
first of them, which a change growing the group may not touch. Under `--diff` the finding is
kept when the change added any of its items, and reported at the first one it added.

### `silent-wildcard`

`match` on an enum is the one place the compiler tells you about a variant you forgot —
until a wildcard arm takes that away. From then on a new variant falls into the default
silently, and no test fails, because the test for the new variant has not been written.

```rust
// flagged — add a ReplayStatus variant that holds a worker and this returns None for it
match status {
    ReplayStatus::Assigned { worker_id, .. } => Some(*worker_id),
    ReplayStatus::StatePending { worker_id, .. } => Some(*worker_id),
    _ => None,
}

// not flagged — the catch-all refuses, which is what a catch-all should do
_ => panic!("expected a single action, got {actions:?}"),
```

Two things keep it quiet where asking would be wrong, and both are read off the other
arms. An arm that already **raises** (`panic!`, `unreachable!`, `Err(..)`, a `bail!`) is
doing the right thing. And **fewer than two arms naming a variant** means either the
scrutinee is an integer or a string — where a wildcard is mandatory — or the `match` is
an `if let` in disguise that never claimed to cover anything — an `as_dram` whose doc
comment says *"if that's what this is"* is the second case.

`min-named-arms` is that floor, and it is the dial worth turning: on the corpus, going from
the default of 2 to 1 multiplied the findings nearly tenfold.

One limit is worth stating. A qualified constant (`limits::MIN`) parses exactly like a
variant (`Status::Idle`), so a `match` over two such constants is reported; a bare
constant is not, because it parses as a binding instead.

### `log-only-arm`

A two-arm `match` where one arm only logs spends a whole control structure on a branch
that has no effect. The logging arm is what `inspect` is for, and what is left is a
single question about the case that does something.

```rust
// flagged — this was a review comment
match deferred_into {
    Some(into) => { debug!(?into, "deferred output state"); }
    None => self.spawn_output_state_persist(..),
}

// the shape it asks for
deferred_into.inspect(|into| debug!(?into, "deferred output state"));
if deferred_into.is_none() {
    self.spawn_output_state_persist(..);
}
```

Whether that reads better is a judgement — sometimes the symmetry of the `match` is the
clearer thing — so it asks rather than tells.

Deliberately narrow. Only `Some`/`None` and `Ok`/`Err` arms count, because `inspect` and
`inspect_err` exist on `Option` and `Result` and nowhere else; a log-only `None` arm is
left alone because no combinator replaces it; and if *both* arms only log there is no
case left to keep the `match` for, which is a different smell. `max-arms` is the ceiling
on "fairly trivial", at 2 by default.

What counts as "only logging" is one project-wide question, so it is configured once
under `[ignored-errors]` and shared with the rule that discards errors.

Clippy's `manual_inspect` is
warn-by-default and already covers `.map(|v| { log; v })`, but — measured on clippy 1.94
— not `.map_err(|e| { log; e })`, and nothing about a `match`.

### `prefer-iterators`

A loop that only accumulates a list is a pipeline written out by hand: `continue` is a
filter, `break` is a stopping condition, and the `push` is a map. Three constructs doing
what `filter`/`map`/`take_while` + `collect` says in one expression, with no mutable
local holding the reader's place.

```rust
// flagged — wayland/src/keymap_remapper.rs:102
let mut patches = Vec::new();
for entry in unique {
    let keys = keys_producing(base, entry.from.into_inner());
    if keys.is_empty() {
        warn!(from = ?entry.from, "keysym is not produced by the keymap; skipping remap");
        continue;
    }
    for key_name in keys {
        patches.push(KeyPatch { .. });
    }
}
patches
```

All three spellings count — a plain `for`, a `while let Some(x) = it.next()` doing its own
stepping, and a bare `loop` with a `match it.next()` whose `None` arm restates what an
iterator's end already says. Whether the chain reads better is a judgement — sometimes
the loop is the clearer thing — so it asks rather than tells.

What keeps the question honest is the guards, each present because a real loop would
otherwise have been asked about in error:

- the loop draws items from another list, and not mutably — `iter_mut()` hides effects a
  mapping cannot have, and sockets' `broadcast` writes to each client as it goes;
- the body's only effect is the accumulation: reading the list back, overwriting an
  entry, building a second list, or carrying state across iterations is a fold, and no
  combinator chain says it — keymap's last-wins dedup and dialog-skia's running text
  width both stop here;
- no `return`, `?`, or `.await`: those leave the function, propagate an error, or take
  an async step, none of which a `map` closure can, so the suggested chain would not
  compile;
- no labeled `break`/`continue`, which cross loop nesting that no single-stream
  combinator expresses;
- and for the `.next()` forms, the body must not step the source iterator a second
  time — a variable number of elements per iteration (fuzzy's `%col` lookahead) has no
  `filter_map` spelling.

The list must also be read after the loop, so the accumulation is the point of the code
rather than a dead local rustc already reports. Two loops in a row filling one list each
get their own question, since each is one stage of the pipeline.

On bento's `rust/` tree this is 10 findings — nine in `core/engine.rs`, one in
`wayland/keymap_remapper.rs`, the file the rule was written from. The stateful
accumulations in the same corpus stay quiet — the last-wins dedup, the running text
width, the buffer-draining line splitter — each for a stated reason above.

### `combinator-chain`

`prefer-iterators`' partner: one rule pushes code toward combinators, and this one
says where to stop. Each link in a method chain is a stage, and none of them has a
name, so the reader holds every stage in mind at once. Naming one gives the
intermediate result a word, and the word is usually the part the author would rather
say — "the visible states", not "the flat_map of stations".

```rust
// flagged — seven stages, no names
let names = self
    .stations
    .iter()
    .filter(|s| s.is_visible())
    .flat_map(|s| s.screen_states.iter())
    .flat_map(|ss| ss.all_views())
    .map(|wv| wv.window_id())
    .filter(|id| self.current_wids.contains(id))
    .collect::<Vec<_>>();

// the stage that carries meaning, named; the trivial ones stay inline
let visible_states = self
    .stations
    .iter()
    .filter(|s| s.is_visible())
    .flat_map(|s| s.screen_states.iter());
let names: Vec<_> = visible_states
    .flat_map(|ss| ss.all_views())
    .map(|wv| wv.window_id())
    .filter(|id| self.current_wids.contains(id))
    .collect();
```

Every method-call link counts — a `.trim()` costs the reader the same as a `filter`,
and no adapter-name list stays current with a project's own methods. The counting is
structural, which is what keeps it honest: one finding per chain, at its start; a
chain inside a closure argument is that closure's chain, asked about where it starts;
`?` and `.await` are stages the reader already sees, and each splits a chain in two;
field accesses are not links; and formatting does not come into it — one link per line
is the same chain, because names carry what line breaks only gesture at.

`max-chain` is the dial, calibrated against the corpus the way `min-words` was: at 4
a project's everyday 3–4 link chains stay quiet — `core/src/engine.rs:751` is one —
and 5 is the first question. Whether naming is better is a judgement, so it asks
rather than tells.

On bento's `rust/` tree this is 17 findings, six in `core/engine.rs`, and the longest
is wayland's `build.rs`: a seven-link git invocation. The rule's first three findings
were in brollian's own tree; fixing them read better each time — a `filter_map` fusing
an `enumerate`/`map` pair, and two named stages in the CLI's collect pipeline.

### `detached-spawn`

A spawn returns the only leash on the work it starts, and dropping it at birth means
nobody waits: a `Child` lingers as a zombie in a parent that outlives it, a task runs
with nothing that ever observes its panic. Fire-and-forget is sometimes the right
call — a reaper thread, a daemon — so this asks rather than tells. Its job is to make
the detachment a decision instead of a default.

```rust
// flagged — wayland/src/input_handler.rs:225, in a compositor that outlives its children
if let Err(e) = Command::new("sh")
    .arg("-c")
    .arg(cmd)
    .envs(envs)
    .spawn()
{
    error!(cmd, err = %e, "failed to spawn shell command");
}
```

The shape is subtle enough to miss in review: the failure *is* handled — reported,
even — and the success is dropped, because the `Ok` arm is where the `Child` lives
and an `if let Err` cannot reach it. Three shapes count: that one, a bare statement
(`tokio::spawn(fut);`), and a visible discard (`let _ = tokio::spawn(fut);` — saying
"I know" does not watch anything).

Two boundaries keep it quiet where asking would be wrong. Only free functions named
`spawn` (plus whatever `spawn-functions` adds) and `spawn` methods rooted in
`Command::new(..)` / `Builder::new(..)` count — the shapes whose handle is
unambiguously the only leash. A `JoinSet`'s or `TaskTracker`'s `spawn` keeps the task
itself, so dropping its return is the design; calloop's `handle.spawn(..)` returns
nothing to drop; and a `fn spawn(..)` is a definition, not a call. The check also
sees through the wrappers that keep the handle inside the value — `inspect`,
`inspect_err`, `map_err`, `ok`, `unwrap` — deliberately: `let _ = ….spawn().inspect_err(..)`
is `ignored-errors`' own remedy, and following that advice must not silence a
still-detached spawn. `.await` ends the walk, because awaited means waited.

The `if let Err` shape stacks with `ignored-errors` when the branch only logs — two
questions on one line: the failure is only reported, and the success is only dropped.
The fix answers both:

```rust
let child = Command::new("sh")
    .arg("-c")
    .arg(cmd)
    .envs(envs)
    .spawn()
    .inspect_err(|e| error!(cmd, err = %e, "failed to spawn shell command"));
if let Ok(mut child) = child {
    self.children.push(child); // reaped when it exits
}
```

On bento's `rust/` tree this is 3 findings, all the `if let Err` shape, each already
carrying an `ignored-errors` finding for the branch that only logs. The `tokio::spawn`
shapes are common async review comments; they are written into the fixtures until a
tree with them gets a measurement of its own.

### `flag-argument`

A bare `bool` parameter makes the call site say nothing. `cmd_resize_column(true)`
sends the reader to the definition to learn which way `true` points — and in the
corpus the answer was already in hand, because the call sits in a match arm named
`GrowColumn` and the bool throws the name away:

```rust
// flagged — core/src/engine.rs:1273, with its call site
GrowColumn   => self.cmd_resize_column(true),
ShrinkColumn => self.cmd_resize_column(false),
fn cmd_resize_column(&mut self, grow: bool) { .. }
```

The fix names the choice where the call makes it: a two-variant enum parameter
(`Resize::{Grow, Shrink}`), or two methods (`grow_column()`, `shrink_column()`).
Whether the rename reads better is a judgement, so it asks rather than tells.

The boundary is the setter idiom, and bento calibrates it: `set_ssd(false)` and
`set_idle_hint(true)` name the thing and the bool is its value, so a function whose
name starts with `set_` (plus whatever `setter-prefixes` adds) stays quiet.
`Option<bool>` is not a flag — `Some(true)` says at the call site what a bare `true`
cannot.

Who chose the signature decides who is asked. A trait *declaration* chose it, for its
implementors and its callers both, so the question goes there; an impl answers a
signature it cannot change and is exempt — `pseudo-builder` exempts trait impls for
the same reason. Test code is skipped wherever its gate is written: a `#[cfg(test)]`
on the function itself counts, a shape bento's own `event.rs` exposed.

One finding per function, at the first bare bool — the signature is one design
decision, not one per parameter (`pseudo-builder` counts a type once for the same
reason).

On bento's `rust/` tree this is 6 findings — the `grow: bool` triple behind the
resize commands, and three more a hand survey missed because they sit in multi-line
signatures: `place_new_window(.., activate: bool)`, `init(.., listen_on_socket: bool)`,
`register_x11_window(.., floating: bool)`. Its first two findings in brollian's own
tree were answered both ways: `message()` was rewritten to take the `Member` it had
been reading four fields of, and `merge()` says `brollian:allow(flag-argument)` — its
callers all pass named `replace_*` fields, so every call site already says what the
bool chooses.

### `prefer-partition`

`prefer-iterators` asks about a loop building *one* list and deliberately stops at two —
"building a second list ... is a fold, and no combinator chain says it". This rule starts
exactly there, because two is the case that does have a spelling.

```rust
for (key, action) in plan {
    match action {
        Evict => displaced.push(key),
        Demote(source) => match start_demotion(..) {
            Ok(demotion) => demotions.push(demotion),
            Err(failed) => displaced.extend(failed.evicted()),
        },
    }
}
```

**It names the shape, not the API.** Which combinator replaces the loop depends on the two
collections' element types, and this linter resolves no types: std's `partition` when both
hold the same type and the split is a predicate, `partition_map` (itertools) when they
differ, `fold` when neither fits. `itertools` is not a dependency of every project, so the
message offers all three rather than prescribing one.

Unlike `prefer-iterators` the body is **not** required to be a pure accumulation. A `map`
closure doing work alongside its mapping is a smell; a partition closure doing work is
ordinary, so a loop that also logs or removes an entry still counts. What disqualifies it
is what a closure could not do at all — `return`, `?`, `.await`, or a labelled jump — plus
a nested loop's own pushes, which belong to that loop.

`insert` and `append` are **not** counted by default. A map or a buffer taking an entry —
a storage tier accepting a demoted key — looks identical to a partition output, and the
receiver's name cannot separate them. On the corpus, every loop that including `insert`
added was a pre-existing structure taking an entry. A project that partitions into sets
adds it back.

On the corpus the names read the way the rule hopes — `kept`/`failed`, `lookups`/`slots` —
and one of them carries the comment `"partitioned as writable"` already.

### `conversion-by-match`

A `match` that turns one type into another is a conversion. Written inline it is read
once and reused never:

```rust
// flagged — this was a review comment
.map_err(|e| match e {
    SubmitError::Persist(_) => ApiError::unavailable(e.to_string()),
    SubmitError::Input(_) | SubmitError::ShellStopped => ApiError::bad_request(e.to_string()),
})

// named, the combinator disappears entirely, because `?` applies `From` itself
self.shell.submit(op, inputs).await?
```

Two shapes carry a conversion, and they are recognised differently. In a **closure** the
combinator says so — `map_err` is the error-conversion call, so no naming heuristic is
needed. In a **function** the name has to say so, because a `match` from `A` to `B` is
just as often a projection: `fn effect(self) -> Effect` reads as "an op *has* an effect",
and `From<Op> for Effect` would be wrong. The `as_`/`to_`/`into_`/`from_` vocabulary is
what separates them, and it is why a getter named after its return type
(`fn memory_kind(&self) -> MemoryKind`) is left alone.

Every arm must build the same named type. An arm that is a cast, a literal or a method
call means the `match` is computing rather than converting — `EncodedText { tokens } =>
tokens.len() as u64` beside `Image { .. } => u64::from(n)` counts tokens.

**The orphan rule is not an exemption.** Where both types are foreign and `impl From` is
illegal, the answer is the same shape with a different home: a named function holding the
`match`. So the rule does not try to detect foreignness — it asks for a name, and the
message offers both places one can live.

### `fragile-drop`

A destructor runs where the caller cannot see it, and two API guidelines say what it must
not do. A `Drop` that panics (C-DTOR-FAIL) **aborts the process** when it runs during an
unwind, because panicking while already panicking has nowhere to go. A `Drop` that blocks
(C-DTOR-BLOCK) stalls whichever thread drops the value — in an async task, a runtime
worker, so unrelated tasks stop with it.

```rust
impl Drop for UploadQueue {
    fn drop(&mut self) {
        let inner = self.inner.lock().expect("poisoned");  // both: may block, can panic
        inner.notify_all();
    }
}
```

Neither is always wrong — a lock held for one field swap is not a stall — which is why
this asks rather than tells. The usual answer is an explicit `close()`/`shutdown()` that
callers can await and handle, leaving `Drop` as the best-effort path. One finding of each
kind per impl, since they are two decisions about the destructor rather than one per line.

### `prefixed-fields`

Fields sharing a prefix are a struct that has not been named yet. The prefix is doing the
job a type would:

```rust
// flagged — and the same three fields recur in other structs
pub struct MountMarker {
    pub version: u32,
    pub pod_uid: String,
    pub pod_name: String,
    pub pod_namespace: String,
}

// named, it is passed whole, and the methods that read all three have a home
pub struct MountMarker {
    pub version: u32,
    pub pod: PodIdentity,
}
```

**Optional fields are asked about sooner.** Three or more fields make a mixed group; two
are enough when every one is an `Option`, because optional fields that move together are
where a half-set state hides. `replication_config: Option<_>` beside
`replication_listen_addr: Option<_>` admits a listen address with no config — a state
nothing means — and one `replication: Option<Replication>` makes it unrepresentable.

A prefix can qualify rather than name: `max_retries` and `max_connections` share a word,
not a thing. Those words (`max`, `min`, `num`, `is`, `has`, `first`, ...) are not
prefixes, and a project adds its own through `qualifiers`. A field named for the prefix
alone — `tls: bool` beside `tls_cert` — joins the group but does not count toward the
floor, so `forward` beside `forward_backward` is one compound word rather than a group.

Three shapes are left alone because the grouping is not this code's to change, or is
already done:

- **every field shares the prefix**, or the struct's name starts with it — the struct
  already is the group, and the prefix is a stutter (clippy's `struct_field_names`)
- **`#[repr(C)]` or `#[repr(packed)]`** — the kernel or a C library owns the names
- **a prost `Message`** — the schema owns them

A CLI struct is **not** exempt. Its flags are an interface, but clap's
`#[command(flatten)]` and serde's `#[serde(flatten)]` keep the interface flat while the
code groups, so the question still has an answer. A project that disagrees names the type
in `allow-types`.

On the corpus the strongest findings are the recurring ones: the same `pod_*` triple in
several structs, and `{read,write}_{policy,token}` optional pairs that are one credential
type repeated. A function-pointer table mirroring a C API (`mem_*`, `ctx_*`) is the
noisiest true negative, and is what `brollian:allow(prefixed-fields)` is for.

## Configuration

Whether emitting a metric is "observability" or "work" is a project's call, so the set is
configurable. Drop a `brollian.toml` anywhere at or above the path being checked — the
nearest one wins, as rustfmt and clippy resolve theirs — or pass `--config`.

```toml
[ignored-errors]
# Macro names that only report. Matched on the last path segment, so `tracing::warn`
# matches `warn`. Added to the built-ins: warn, error, info, debug, trace, eprintln, println
macros = ["counter", "histogram", "gauge"]

# Use `macros` alone and drop the built-ins.
replace-macros = false

# Methods the project reports through — `self.metrics.record_failure(&error)`.
# No built-ins: a method name means nothing without the project's own vocabulary.
methods = ["record_failure"]

[pseudo-builder]
# A type whose name ends in one of these is a real builder. Added to the built-in
# `Builder` unless `replace-builder-suffixes` is set.
builder-suffixes = ["Shaper"]
replace-builder-suffixes = false

# Associated functions that count as a constructor. Added to `new`, `with_capacity`.
constructors = ["create"]

# Types to leave alone, for a shape that is deliberate.
allow-types = ["ApiError"]
# Leave `#[cfg(test)]` setters and test files alone. Off by default.
skip-test-code = false

[error-naming]
# Flag a type that derives `Error` but is not named `…Error`.
require-error-suffix = true
# Flag an error type with fewer than this many camelCase words. 0 turns it off and
# leaves the suffix check alone.
min-words = 3
allow-types = ["ApiError"]

[newtype-privacy]
# Added to the built-in `FromRequestParts` and `FromRequest`.
extractor-traits = ["FromHeaders"]
# Hold test doubles to the same rule by turning this off.
skip-test-code = true
allow-types = ["TestInputState"]

[crate-root-logic]
# Added to the built-in `lib.rs`.
roots = ["prelude.rs"]
# fn / impl / type definitions a root may hold. Items under #[cfg(test)] never count.
max-items = 3
# Leave a root that must hold a #[proc_macro*] or #[pymodule] entry point.
allow-entry-points = true

[silent-wildcard]
# Named-variant arms a `match` needs before its wildcard is worth asking about. 1 reports
# every `Foo::Bar(x) => .., _ => None`; the default of 2 wants exhaustiveness attempted.
min-named-arms = 2
# Added to the built-in panic, unreachable, todo, unimplemented, bail, abort.
raising-macros = ["refuse"]
replace-raising-macros = false
skip-test-code = true

[fragile-drop]
# Added to the built-ins unless the matching replace- flag is set.
panicking = ["expect_or_log"]
replace-panicking = false
# Built-ins include a sync `lock`, since the thread it parks may be a runtime worker.
# A project whose Drop locks are never contended can replace the set.
blocking = ["block_on"]
replace-blocking = false
skip-test-code = true

[log-only-arm]
# Arms a `match` may have and still count as "fairly trivial".
max-arms = 2
skip-test-code = true

[prefer-iterators]
# A test builds lists this way on purpose; hold test code to the rule by turning
# this off.
skip-test-code = true

[combinator-chain]
# Method-call links a chain may have before its stages should get names. 4 keeps
# the everyday 3–4 link chains quiet; 5 is the first question.
max-chain = 4
# A test spells its setup out inline; hold test code to the rule by turning this off.
skip-test-code = true

[detached-spawn]
# Free-function names, matched on the last path segment. Added to the built-in
# `spawn` (tokio::spawn, thread::spawn) unless replace-spawn-functions is set.
spawn-functions = ["spawn_local"]
replace-spawn-functions = false
# A test detaches on purpose all the time; hold test code to the rule by turning
# this off.
skip-test-code = true

[flag-argument]
# Function-name prefixes that make a bare bool a value rather than a flag. Added
# to the built-in `set_` unless replace-setter-prefixes is set.
setter-prefixes = ["apply_"]
replace-setter-prefixes = false
# A test's helper signatures are not worth asking about; hold test code to the
# rule by turning this off.
skip-test-code = true

[prefer-partition]
# Calls that add to a list being built. `insert`/`append` are off by default: a
# pre-existing map or buffer taking an entry looks the same and is far more common.
collection-methods = ["push", "push_str", "extend"]
replace-collection-methods = false
skip-test-code = true

[prefixed-fields]
# Fields a mixed group needs, and an all-`Option` group needs.
min-fields = 3
min-optional-fields = 2
# Prefixes that qualify rather than name. Added to the built-ins (max, min, num, is,
# has, default, total, first, last, next, use, enable, allow).
qualifiers = ["per"]
replace-qualifiers = false
# Structs whose flat shape is deliberate.
allow-types = ["Args"]
skip-test-code = true

[conversion-by-match]
# Combinators whose closure argument is a conversion by definition.
combinators = ["map_err", "map"]
replace-combinators = false
# What marks a function as a conversion rather than a projection. `from` is always one.
conversion-prefixes = ["to_", "into_", "as_", "from_"]
replace-conversion-prefixes = false
min-arms = 2
skip-test-code = true

[visibility]
# Which pub declarations to ask about. Replaces the defaults (type, trait, fn, field,
# mod) rather than adding to them — the point of setting it is to ask about less.
# Also available: const (const and static), use (a pub re-export).
kinds = ["type", "fn"]
# Names whose public visibility is settled: a crate's deliberate entry points.
allow-types = ["Client"]
skip-test-code = true
```

A macro at the bottom of a call chain still counts, so naming `counter` covers
`counter!("…").increment(1)` — the whole chain is one emission.

`brollian --print-config` prints the settings in effect and the file they came from. An
unrecognized key is an error rather than a silent no-op, so a typo cannot quietly disable a
rule.

`prefer-iterators`, `combinator-chain`, `detached-spawn`, and `flag-argument` were measured
against bento's `rust/` tree, the code they were written from, where they give 10, 17, 3,
and 6 findings. The other rules were calibrated against the review corpus above.
`visibility` is an inventory rather than a count, so it is measured against a diff instead —
see its section above.

## Why `syn` and not clippy or dylint

`if let Err(..)` already proves the scrutinee is a `Result`, so **no rule here needs type
information**. That rules out `dylint`, which would buy HIR and a nightly pin for nothing.
A `syn` binary parses a real AST — no regex fragility — and runs anywhere.

### What that costs

`syn` keeps a macro invocation as an opaque token stream, so code written inside one is
invisible to a plain visitor. Two passes recover it: the whole body is tried as statements,
which covers a macro whose body is just code, and then each brace-delimited group is tried in
turn, which reaches the arm bodies of a macro with its own grammar — `tokio::select!`'s
`pat = fut => expr`. Both passes can see the same code, so findings are de-duplicated by
position.

What is left out is a body that is neither statements nor contains a brace group of them. In
principle a brace group belonging to some macro DSL could parse as statements and be read as
code; in practice it would also have to contain a log-only `if let Err` to be reported.

Measured on the corpus, the AST walk found a few more sites than a text-matching prototype,
and comparing the two was instructive in both directions — the AST catches nested patterns
(`if let Err(Err(payload))`) that a regex for `Err(<ident>)` misses, and the prototype saw
inside `select!` bodies before the second pass existed. Both sites it had found there are
now caught.

## Tests

`tests/ui/<rule>/` holds one small Rust snippet per case, in the shape rustc and clippy use:
the expectation is annotated beside the code it is about, so a reviewer reads both at once.

```rust
fn unlink(path: &Path, key: &ObjectKey) {
    if let Err(e) = std::fs::remove_file(path) { //~ ignored-errors
        if e.kind() != std::io::ErrorKind::NotFound {
            warn!(key = %key, error = %e, "failed to unlink cache file");
        }
    }
}
```

| | |
|---|---|
| `//~ rule` | a finding on this line |
| `//~^ rule` | one line above; `//~^^` two, and so on |
| `//~ rule: substring` | also assert part of the message |
| no annotations | assert **no** findings — this is how a negative case is written |
| `<case>.toml` | a sibling `brollian.toml` for a case that needs settings |

A rule is handed the case's path relative to its rule directory, not the real one on disk —
every case lives under `tests/`, which a path-reading rule would otherwise take for test
code. So `newtype-privacy/testing.rs` exercises the test-path skip, and a case under
`newtype-privacy/nested/tests/` exercises the directory one.

Two properties make the suite hard to fool. **Every deny rule runs against every case**,
whatever directory it is in, so a fixture for one rule that trips another fails rather than
passing quietly — that is how `visibility/enum_is_one_decision.rs` was caught naming its
enum `TransferError`, which `error-naming` reports. And an unannotated finding is a failure,
so a rule that starts over-reporting cannot slip through on a green run.

A **confirm** rule runs only against its own directory. It reports on ordinary correct code
by design, so it firing on another rule's fixture carries no signal — it is the expected
behaviour rather than a bug.

Cases are reduced from real code rather than invented, so a disagreement is checked against a
shape that actually occurs. That is load-bearing:
the first run of this suite failed because a reduced `ControlHandler` fixture had dropped the
`new()` the real file has, and the rule was right to stay quiet.

The harness checks itself too — `tests/ui.rs` has unit tests for caret counting, for a missing
finding, for an unannotated one, and for a message that does not match.

`tests/cli.rs` covers what is not in any rule: which tier runs when, and what reaches the
exit code. That is where the confirm tier's promise is pinned — a run whose only findings
are questions stays green, and one deny finding alongside them does not. Each exit-code
assertion is paired with one on the output, because a linter that had stopped working
would also exit 0. The `--diff` filter is covered end to end against a scratch git
repository, asserting both that an added declaration is reported and that an untouched one
is not, and, for each rule that groups items into one finding, that an item added beside the
first is reported at its own line; `src/diff.rs` unit-tests the hunk parsing underneath it.

Each of those guards was checked by mutation: making confirm findings count toward the
exit code fails two of them, running the confirm tier by default fails a third,
disabling the `--diff` filter fails six more, and narrowing it to a finding's first item
fails the four grouped ones.

```
cargo test             # unit tests, every ui case, and the cli guards
cargo test --test ui   # just the cases
cargo test --test cli  # just the tier and --diff behaviour
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in brollian by you, as defined in the Apache-2.0 license, shall be dual licensed
as above, without any additional terms or conditions.
