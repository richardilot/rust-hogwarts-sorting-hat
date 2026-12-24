# Rust exercises

Four modules of the Sorting Hat, emptied for you to write. Signatures, doc comments and tests are
still there: make the tests pass. Work at any pace. Nothing in the app waits for this branch.

- `todo!()` marks what to write. You may add private helper functions.
- Do the exercises in order. Exercises 3 and 4 need exercise 2, because the app checks its data with
  `stats.rs` when it starts.
- When a module is done, delete its `#![allow(...)]` line and run `just lint`.
- Claude explains, hints and reviews here, but never writes the function bodies.
- The finished versions are on `main` (after Stage 1 is merged). Try not to peek.

**Use a separate folder,** so Claude can keep working in the main one:

```bash
git worktree add ../rust-hogwarts-learn learn
```

| Order | Module | Teaches | Specification | Command |
|---|---|---|---|---|
| 1 | `src/domain/age.rs` | pure functions, comparisons, boundary tests | 02 §11.1 | `cargo test --lib domain::age` |
| 2 | `src/domain/stats.rs` | arrays, `f32`, iterators, numeric care | 02 §§3–4 | `cargo test --lib domain::stats` |
| 3 | `src/domain/code.rs` | `u128`/`u64` maths, base64, error enums, `Result` and `?` | 02 §6, §11.5 | `cargo test --lib domain::code` |
| 4 | `src/bin/calibrate.rs` | randomness, Cholesky, performance | 02 §7.1, §11.4 | `cargo test --bin calibrate` |

The specification is `docs/plan/02-psychometrics.md`. After exercise 3, `cargo test` should pass for
everything except exercise 4.

## Hints

### 1 · `age.rs`
- What are the only two situations in which someone is certainly 18?
- Before coding, write down what should happen for a birthday in the current month, and find the test
  that checks it.
- Rust compares tuples from left to right. Which order of year and month makes that useful?

### 2 · `stats.rs`
- `normal_cdf`: formula 26.2.17 only covers `z ≥ 0`. What does the symmetry of the bell curve tell you
  about the other half? The constants are p = 0.2316419 and b1…b5 = 0.319381530, −0.356563782,
  1.781477937, −1.821255978, 1.330274429.
- `softmax`: try `exp` of 1000 in `f32`. What happens to the shares if you subtract the same number from
  every score first?
- `l2_normalise`: what would a row of zeros divide by?
- `cholesky`: solve a 2 × 2 example on paper first. Which entries must exist before you can compute
  `L[row][column]`? Where does an impossible matrix show itself?

### 3 · `code.rs`
- Write two private helpers first: responses → number, and number → responses. Test them on
  three answers by hand.
- The first answer is the *least* significant digit. From which end is it easiest to build the number?
- After taking out 40 digits, what must be left of a valid number?
- `decode`: each check has its own `CodeError`. Which one must come first? Look at `split_first_chunk`
  for slices, `map_err` and `ok_or`.
- `QuizState`: `checked_sub` and `?` work well together in a function that returns `Option`.

### 4 · `calibrate.rs`
- Start with `winner` and `shares`, then `raw_affinities`. The app's own `affinity` already does the maths.
- `simulate_visitors`: which numbers can you draw directly, and what does the lower-triangular matrix
  do to them?
- `calibrate`: if a house wins too often, should its offset go up or down?
- `report`: finding a median does not need a full sort. Look at `select_nth_unstable_by`.
- Only measure speed with `--release`. Time a million samples before you optimise anything, and then
  ask what is allocated inside the loop.
