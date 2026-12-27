# Progress — the save file

A session can be cut off at any moment by a usage limit, with no warning. This file, plus the last
saved commit, is all a new session needs to carry on. The rules are in `05-stages.md` §2.

**The live copy is on the current `stage/*` branch, not on `main`,** until that stage is merged.

## Now

| Field | Value |
|---|---|
| Stage | 4 · Documentation (Haiku 5.5, Medium). Stages 1–3 are signed off; CR-006 and CR-007 are merged |
| Branch | `stage/4-docs`, from `main` at `6098781`. Commits are local only so far (see the Stage 4 decisions) |
| Current checkpoint | 4.4 done. Stage 4 is complete and awaits the owner's sign-off |
| State | Checkpoints 4.1–4.4 are committed locally on `stage/4-docs`. Nothing is pushed: this session has no GitHub credentials |
| **Next action** | Owner, on the Mac: `git push -u origin stage/4-docs`, then open the pull request into `main` (commands in `STATUS.md`). Run the Rust checks or let CI run them. Review and merge. Nothing is left in this stage |
| Failing or unfinished | The Rust checks (`cargo fmt`, `clippy`, `test`) have not run in this session: no Rust toolchain here (see the Stage 4 decisions) |
| Save target | Local commits on `stage/4-docs` in the owner's clone. Push and open the pull request on the Mac: this session has no GitHub credentials |
| Merged branches | Owner request: delete a merged `stage/*` branch, locally and on GitHub. The local `stage/3-release` is still checked out in `.claude/worktrees/stage-3`. Never delete `learn`. |

## Checkpoints

Tick a box only in the same commit that makes its "Done when" line true.

**Stage 1 · Playable quiz**
- [x] 1.1 Scaffold & CI
- [x] 1.2 Data loading, validation, item-text verification
- [x] 1.3 Standard scoring
- [x] 1.4 Result codes & quiz state
- [x] 1.5 Extended scoring & age rule
- [x] 1.6 Calibrator & scoring benchmark
- [x] 1.7 Age gate & Standard quiz flow
- [x] 1.8 Extended flow, plain result page, `learn` branch, stage close

**Stage 2 · Finished app**
- [x] 2.1 Written content & content lint
- [x] 2.2 Standard result page
- [x] 2.3 Extended result panels
- [x] 2.4 About & error pages
- [x] 2.5 Theme: foundations, the hall, landing, age gate, quiz
- [x] 2.6 Theme: living Hat, reveal, crests, house palettes
- [x] 2.7 Responsive, accessibility, screenshots, stage close

**Stage 3 · Release**
- [x] 3.1 Hardening
- [x] 3.2 Docker
- [x] 3.3 Conformance suite
- [x] 3.4 Benchmark script & performance report
- [x] 3.5 Verification & defect fixing
- [x] 3.6 Owner measurements, release

**CR-006 · Languages**
- [x] L.1 Page texts in data files; English pages unchanged
- [x] L.2 Addresses, language switcher, errors in the right language
- [x] L.3 Indonesian and Dutch texts, content lint per language
- [x] L.4 Conformance, browser check, documents, close

**Stage 4 · Documentation**
- [x] 4.1 README
- [x] 4.2 Architecture & HTTP API
- [x] 4.3 Scoring & science
- [x] 4.4 Contributing, changelog, deploy, stage close

## Decisions made without asking

Small choices the plan did not settle. The owner reviews them at the end of the stage.

| Checkpoint | Decision | Why |
|---|---|---|
| 1.1 | Request logs show the route pattern (`/r/{code}`), never the real URI | A result code contains every answer, and a query string could carry a birth date (NFR-S1, FR-27) |
| 1.1 | Hashed asset URLs, ETag and immutable caching built now instead of in 3.1 | `rust-embed` already supplies the content hash |
| 1.2 | All 40 IPIP texts and keys match ipip.ori.org. SD3 items M7 and M8 and the SD3 instruction were corrected to the appendix of Jones & Paulhus (2014) | The PsyToolkit copy differs from the published paper; checkpoint 1.2 says to correct wording to the original |
| 1.2 | `Domain` is built once in `main` and passed in, instead of a global `LazyLock` | Bad data then stops startup with a clear message, without `expect()` |
| 1.2 | `Trait` has ten variants (the sketch in 03 §3 has seven), and `Answers` has private fields with a checked constructor | One code path scores both modes; responses outside 1–5 cannot exist |
| 1.3 | Golden vectors live in an always-compiled, doc-hidden `domain::testdata` module | Benchmarks and HTTP tests need them too, and a feature flag would complicate every command. The linker drops them from the server binary |
| 1.3 | The `TIE_*` vectors are found by a fixed pseudo-random search instead of hand-written answers | They stay valid after recalibration |
| 1.3 | In Extended mode the straight-lining guard looks at the 40 Standard answers only | 02 §5a defines it over the 40 answers |
| 1.4 | `mode.rs` was written here instead of in 1.5, and the Extended scoring and Shadow code in 1.3 | Codes and quiz state need the mode, and both modes share one scoring path |
| 1.6 | The calibrator stops at ±0.1 % instead of ±1 % | At ±1 % the shares stop right at the limit; this gives 25.0 % ± 0.1 % and moves the offsets by less than 0.011 |
| 1.6 | No `rayon` in the calibrator | One thread already needs only 0.1 s for 1M samples |
| 1.7 | `Origin: null` is accepted only if `Sec-Fetch-Site` says `same-origin` or `none` | Our `Referrer-Policy: no-referrer` makes browsers send `Origin: null` with plain form posts, so rejecting it would break the quiz without JavaScript |
| 1.7 | The interlude's Continue button posts to `/quiz/answer` without an answer, which is valid only at that point | It needs no extra route or state |
| 1.7 | The Extended flow, `app.js`, landing copy and plain result page were written together with 1.7 | They share the same handlers and templates; 1.8 verifies them |
| 1.7 | A minimal `/about` page exists already | The landing page must link to it (FR-01); the real text comes in 2.4 |
| 1.8 | Card transitions have no animation for now | Browsers ignore clicks on content captured by a running view transition, so fast clicks were lost. **For 2.5:** keep the card out of the captured content, or animate it with plain CSS |
| 4.1 | Stage 4 runs on `stage/4-docs` from `main`, as the owner asked. The clone was on `docs/cr-003-mockup-look`; switching back to `main` left 50 files with old content, because the sandbox refused the deletes git needs. Each was restored in place from `main` after checking it matched the old branch | Nothing was committed on the old branch, whose tip `466d29e` is unchanged |
| 4.1 | Commits use the identity `Claude <noreply@anthropic.com>`, passed on the command line, not written to the clone's config | The clone has no git identity set |
| 4.1 | The Rust checks were not run for Stage 4: this session has no Rust toolchain, and the Rust installer is not reachable. The CI workflow runs them on the pull request | Stage 4 changes no code. The documents were checked by reading the code. The worked example was recomputed in Python from the raw answers and matches `results.json` |
| 4.1 | The worked example in `scoring.md` is the LION golden vector from `conformance/fixtures/results.json` | It is recomputed from the answers, and matches the fixture to four decimals |
| 4.2 | Mermaid diagrams were not rendered: this session has no browser or Mermaid tool. The syntax was checked by hand, with labels quoted | The owner should view `architecture.md` on GitHub before the pull request is merged |
| 4.3 | Every number in `scoring.md` comes from the fixtures or the code. The LION worked example was recomputed from the raw answers, with intermediate values printed. The `X_SERPENT` figures are copied from the fixture | Stated in the document. The fixtures are the test output the plan asks for |
| 4.4 | The changelog's `1.0.0` date is the tag's date, 2026-12-27. The changelog lists the three languages, the share card and the rename as unreleased, because they come after the tag. Deploy notes state the release blockers and do not say the app is ready for public use | The tag `v1.0.0` is the release record. The owner's merge is the sign-off |
| 4.3 | `science.md` says the app has no reliability or validity study of its own, and gives the published short-form evidence only | The plan states "inspired by research, not a validated instrument"; the About page says the same |
| 4.4 | The changelog's `1.0.0` date is the tag's date, 2026-12-27. The changelog lists the three languages, the share card and the rename as unreleased, because they come after the tag. Deploy notes state the release blockers and do not say the app is ready for public use | The tag `v1.0.0` is the release record. The owner's merge is the sign-off |
| 2.1 | Trait texts have a high, a middle and a low version, split at the outer thirds | "High" or "low" would be wrong for someone near the average |
| 2.1 | The Hat's two thoughts at the reveal belong to the house–trait links; a third line is the house's closing thought | They then always match the reasons shown below them |
| 2.2 | Match percentages are whole numbers that add up to 100; percentiles stay between 1 and 99 | Decimals suggest a precision the provisional norms don't have |
| 2.2 | Bars are SVG `<rect width="63%">` | The CSP forbids inline styles |
| 2.2 | The share section says that the link contains the visitor's answers | It does (FR-09), and people should know before they share it |
| 2.4 | A themed 405 page as well as 400, 404 and 500 | Opening the address of a quiz step again gives a 405 |
| 2.5 | The hall's markup is generated by `art-source/export.mjs` from the mock-up's own scene code; its pictures are CSS backgrounds | A phone then never downloads the wide hall |
| 2.5 | Static files are prepared once at startup, and URLs inside `app.css` get a hash too. A debug build no longer reads them from disk while running | Pictures and fonts can be cached for ever as well |
| 2.5 | "Still the hall" scrolls with the page instead of staying fixed | On a phone it would cover text on the long pages |
| 2.5 | The Hat's line sits inside `#card`, beside the Hat, and is `aria-hidden` | It changes with the question; the Hat itself stays outside |
| 2.6 | The reveal is one CSS timeline of 8.6 s; `app.js` only ends it early. Without JavaScript or with reduced motion the result shows at once | 04 §4.3 asks for it, and a script error can't leave anyone stuck |
| 2.6 | Hover effects apply only to devices that hover | On a phone the button under the last tap stayed lit on the next question, which hinted at the previous answer |
| 2.6 | The SD3 source label is "Short Dark Triad (Jones & Paulhus, 2014)" | The wording in 04 §4.2, and it carries the attribution |
| 3.1 | `clippy` refuses `unwrap`, `expect` and `panic!` outside tests in the whole library, instead of a one-time audit | The audit then repeats itself in CI. It was clean from the start |
| 3.1 | The 10 s limit covers a request from its headers on. Clients that never finish their headers are not cut off by the app | `axum::serve` has no such setting. A reverse proxy does this in a public deployment; mention it in `docs/deploy.md` (4.4) |
| 3.1 | FR-19 (preview images, priority "could") is not built | Previews work only on a public site, which RB-1 to RB-3 block, and the pictures would use the crests that RB-3 says must be replaced |
| 3.2 | The runtime image is `distroless/cc-debian12`, as 03 §8 says. A static musl build would be about 35 MB smaller unpacked | glibc's memory allocator is much faster than musl's, and this app is about speed |
| 3.3 | The HTTP contract is a Python script that uses only the standard library, instead of `hurl` | `hurl` isn't installed, 05 allows an equivalent, and every Mac and CI machine with Python can run it. It also plays the quiz, which `hurl` files can hardly do |
| 3.3 | The fixtures are written by a Cargo *example*, not a program in `src/bin` | Its JSON library stays out of the app's dependencies. A test fails when the committed fixtures are out of date |
| 3.3 | 40 pseudo-random answer sets on top of the golden vectors, and CI runs the suite too | A port could get 10 vectors right by luck |
| 3.4 | Pages use the fastest brotli level, and zstd is off | The default level took 57 MiB under load, against a limit of 57 (60 MB). Now 29 MiB and nearly twice the throughput, for about 7 KB more on a first visit. The table is in `docs/perf-report.md` |
| 3.4 | The benchmark uses the default settings, with request logging and compression on | That is what visitors get |
| 3.6 | "Save as PDF" opens the browser's print window. No PDF library, and nothing is made on the server | It keeps the stack and the statelessness, and every phone and computer can do it |
| 3.6 | The PDF page has no margin of its own; the content has padding instead | Browsers print the page's address in the margin, and the address contains every answer |
| 3.6 | "Copy link" copies a selected text field first and uses the clipboard API only if that fails | The API doesn't exist over plain http, so the button was hidden or broke on a phone in the home network |
| CR-006 | The language is in the path, and nothing chooses it automatically | No cookies are allowed, and a shared link should show the same page to everybody |
| CR-006 | The app's name and "Hatstall" stay English in every language | The first is a name, the second a term fans know. The owner renamed the app to "The Witch and Wizard Sorting Hat" on 2026-12-27: `common.app` in the three `ui.toml` files. The project, repo and program keep "Rust Sorting Hat" |
| CR-006 | The Dutch stem is "Over het algemeen geldt: ik…" | The published Dutch items leave out "ik" and start with the verb, so the sentence stays correct |
| CR-006 | After a language switch, the mark on an earlier answer is gone. On the version page the switcher leads back to the age gate | Neither page has an address, and the birth month must not be passed on (FR-27) |
| CR-006 | Errors are now rendered by one middleware | Only there is the language of the address known |
| CR-006 | Trait names are translated freely, such as "Zorgvuldigheid" and "Kesungguhan" for Conscientiousness | Plain words for readers of 13 and up, instead of the academic terms |

## Questions for the owner

Collected here and asked together at the end of the stage. Real blockers are the only exception
(`05-stages.md` §2.4).

| Checkpoint | Question | What was done meanwhile |
|---|---|---|
| 1.2 | SD3 items M7 and M8 follow the 2014 paper ("…to preserve your reputation", "…benefit yourself, not others"). PsyToolkit prints other wording. Is the paper's version right for you? | Used the paper, as the primary source. **Owner, 2026-12-24: yes** |
| 1.8 | The mandatory disclaimer (02 §8.3) says "real public-domain personality items", but the SD3 is not public domain. Should Extended pages say "published" instead? | Used the mandatory text everywhere. **Owner, 2026-12-24: yes.** Changed (CR-002) |
| 4.1 | `Cargo.toml` says `version = "0.1.0"`, but the release tag is `v1.0.0`. Bump the version to `1.0.0` in its own change? | Not changed. `CHANGELOG.md` follows the tag |
| 2.4 | `/about` is open to all ages. 05 asks for an Extended section there, but the content rules allow the words Dark Triad, Machiavellianism and so on only on Extended result pages. Is it right to avoid them? | The section says "a published research scale of everyday 'dark' personality traits". The words appear only inside the titles in the reference list, which must be quoted exactly. **Owner, 2026-12-26: yes, keep them out** |
| CR-006 | ~~Should the Dutch pages use the Dutch book names of the houses?~~ | **Yes** (owner, 2026-12-27): Griffoendor, Huffelpuf, Ravenklauw, Zwadderich, set in `data/nl/items.toml`. In page code use `Domain::house_name`, not `House::name`, which is always English. CR-007 needs this too |
| CR-006 | Could a native speaker read both translations, above all the 47 Dutch and 37 Indonesian statements we translated ourselves? | They are labelled as our own and untested |

## Resume log

One line per session, so a gap or a repeated failure is visible.

| Date | Model | From → to | Note |
|---|---|---|---|
| 2026-12-24 | Opus 5.6 | 1.1 → 1.8 | First session, whole stage. Owner's uncommitted plan edits committed on this branch at their request. |
| 2026-12-25 | Opus 5.6 | between stages | Mock-up and CR-003 on `docs/cr-003-mockup-look`. No checkpoint started. |
| 2026-12-25 | Opus 5.6 | 2.1 → 2.7 | Whole stage in one session, in the worktree `.claude/worktrees/stage-2`. |
| 2026-12-26 | Opus 5.6 | 3.1 → 3.6 | In the worktree `.claude/worktrees/stage-3`. Merged branch `stage/2-finished-app` deleted, as the owner asked. |
| 2026-12-27 | Opus 5.6 | L.1 → L.4 | CR-006 in one session, in the worktree `.claude/worktrees/cr-006`. PR #4 was still open, so this is built on `stage/3-release`. |
| 2026-12-27 | Opus 5.6 | W.1 → W.4 | CR-007, in the worktree `.claude/worktrees/cr-007`. Decisions are in `cr-007-share-card.md`. |
| 2026-12-27 | Haiku 5.5 | 4.1 → 4.1 | Stage 4 on `stage/4-docs`, from `main`, in the owner's clone. README rewritten. Nothing pushed: this session has no GitHub credentials. |
| 2026-12-27 | Haiku 5.5 | 4.2 → 4.2 | `architecture.md` and `http-api.md`, from `src/web` and the templates. Every route, form field and status code was read from the code. Links to `scoring.md` and `CONTRIBUTING.md` resolve in 4.3 and 4.4. |
| 2026-12-27 | Haiku 5.5 | 4.3 → 4.3 | `scoring.md` (formulas, the code layout, the LION example, calibration, changing the science) and `science.md` (reader-facing). Claims checked against the plan, the code and the fixtures. Several overstated sentences were corrected before the commit. |
| 2026-12-27 | Haiku 5.5 | 4.4 → 4.4 | `CONTRIBUTING.md`, `CHANGELOG.md` and `docs/deploy.md`. Every command, recipe name, anchor, path, the health body, the log span and the perf figures were checked against the repo. Four claims were corrected: the defect log (D-02 and D-03), the test locations, the fixtures check and the start-up error. README links added. All relative links resolve. Stage closed. |
