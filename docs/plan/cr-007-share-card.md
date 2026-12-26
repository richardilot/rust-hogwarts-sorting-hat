# CR-007 — The wizard card: a result picture that is safe to share

Plan, requirements and save file of one sub-stage. It runs **beside** CR-006 (languages), in its own
branch and folder. Everything a session needs to start or resume is in this file.

## Now (the save file)

| Field | Value |
|---|---|
| Branch | `stage/cr-007-share-card`, in the worktree `.claude/worktrees/cr-007`. Built on `stage/3-release` |
| Current checkpoint | complete |
| State | Finished in three languages and joined with CR-006. PR #6 is ready for the owner |
| **Next action** | none here; see `PROGRESS.md` |
| Failing or unfinished | nothing |

- [x] W.1 Card content, with privacy tests
- [x] W.2 The picture, story and post size
- [x] W.3 Share and save buttons
- [x] W.4 Join with CR-006, translations, documents, close

**Model and effort:** Opus 5.6, Medium. **Prompt, to start and to resume:**

```
Continue the share card, CR-007. Follow docs/plan/cr-007-share-card.md.
```

While two stages run side by side, don't use the general prompt "Continue the Rust Sorting Hat project": it
looks for *the* unmerged stage branch, and there are two.

## Request (owner, 2026-12-27)

Share a result on WhatsApp or Instagram, as a post or a story, without giving away private data. Only
"wizard" data: the crest and house name, "Your match with each house", "Why the Hat chose …" and
"Welcome to …".

This replaces the WhatsApp *link* that CR-005 postponed. A link contains every answer; a picture does not.

## Requirements

| ID | Requirement |
|---|---|
| SC-1 | The result page offers a picture in two sizes: **story** 1080 × 1920 and **post** 1080 × 1350 (PNG, at most 2 MB). |
| SC-2 | It shows, in this order: crest and house name, the four house percentages, "What you bring" (added by the owner, 2026-12-27), "Why the Hat chose …", "Welcome to …", and one line saying that it is an unofficial fan project, for fun and not a diagnosis. |
| SC-3 | **Never on the picture, in its file name, in its metadata or in the text shared with it:** answers, the result code, the page address, trait names, trait scores or percentiles, the trait profile, the Dark Triad, the Shadow Side, the mode (Standard or Extended), the low-confidence note, age. |
| SC-4 | "Why the Hat chose …" uses the Hat's sentences only, without trait name, bar, percentile or research line. A reason that comes from Machiavellianism, Narcissism or Psychopathy is replaced by the next "You might also recognise this" line of that house. |
| SC-5 | The picture is made in the visitor's own browser. Nothing is sent to the server, and no new route exists. |
| SC-6 | "Share" opens the device's share window, where the visitor picks WhatsApp or Instagram. Where the browser can't share files, only "Save picture" shows. Without JavaScript neither shows. |
| SC-7 | All text comes from the server's page in the visitor's language, so CR-006 translates the card too. |
| SC-8 | Existing limits hold: strict CSP, no third-party requests, `app.js` ≤ 2 KB, page ≤ 1000 KB. The card's own script is ≤ 4 KB compressed and loads only when it is asked for. |

**Why SC-4 leaves out more than the owner's list:** on the result page this block prints lines such as
"Psychopathy: higher than about 99 % of people", and an Extended result is for adults only. The content
rules also allow those words on Extended result pages only.

## Design

- `src/web/share_card.rs` (new): `ShareCard` holds only what SC-2 allows. It has no field for a trait, a score
  or a mode, so a later change cannot leak one by accident.
- `templates/_share_card.html` (new): the buttons, a preview, and the card's text in a `<template>` element.
- `static/js/share-card.js` (new): draws on a `<canvas>` with the page's own crest and fonts, once
  `document.fonts` has loaded them. `app.js` or a `<script defer>` tag loads it; choose what keeps SC-8.
- `static/css/share-card.css` (new).
- **Story:** keep the top and bottom 250 px free of text, because Instagram and WhatsApp put their own buttons there.
  "Welcome to …" shows the first paragraph.
- **Post:** smaller crest; "Welcome to …" shows only the first sentence.
- Text wraps and shrinks to fit, never below 30 px, and is never cut off. If a text still doesn't fit, drop
  the last reason, then log it here.
- The sharing API needs `https` or `localhost`. On a phone at `http://192.168…` only "Save picture" appears,
  and the visitor attaches it in WhatsApp. That is expected.

## Working beside CR-006

CR-006 is changing `templates/`, `src/web`, `src/domain`, `app.css` and `app.js` at the same time. So:

1. Work only in `.claude/worktrees/cr-007`. Never touch, stash or switch the other worktrees.
2. Put new code in the new files above. In shared files add only the lines that connect them: one
   `include` in `result.html`, one field in `result_page.rs`, one `mod`, one stylesheet link.
3. **Don't edit `PROGRESS.md`, `STATUS.md` or `01`–`06` before W.4.** Save progress in this file.
4. Test on another port: `PORT=3920`. Stop only servers that this session started.

## Checkpoints

Saving, decisions and quality checks follow `05-stages.md` §§2.2, 2.4 and 2.5. Decisions go in the table below.

**W.1 Card content, with privacy tests.** `ShareCard` and the hidden text in the page.
*Done when:* for every golden vector in both modes, a test finds none of the SC-3 items in the card's markup,
including results where all three reasons are dark traits; the card never contains a word the content rules forbid.

**W.2 The picture.** Both sizes for all four houses.
*Done when:* headless Edge produces every house in both sizes, plus the longest texts, a Hatstall and an all-dark
Slytherin; each picture was looked at; no text is cut off or in the story's unsafe zones; no console or CSP error.

**W.3 Share and save buttons.** Preview, size choice, share, save, a status message for screen readers.
*Done when:* keyboard and screen-reader names work; sharing passes exactly one PNG and no address (checked with a
stub); saving works over plain `http`; cancelling the share window shows no error; pressing the buttons sends no
request that contains the result code.

**W.4 Join with CR-006 and close.** Needs PR #4 and the CR-006 pull request to be merged first. If they aren't,
save, open a **draft** pull request, tell the owner what it waits for, and stop.
Then merge `origin/main` into this branch, solve conflicts in favour of CR-006's structure, move the card's labels
to its text files, and add Indonesian and Dutch. Redo the W.2 pictures in all three languages, since Dutch and
Indonesian run longer. Copy SC-1 to SC-8 into 01 (new FR), 03, 04 and 06; add the CR-007 row and the session log to
`STATUS.md`; run the conformance suite and the page-weight check.
*Done when:* all quality commands and CI pass, and the pull request is ready with sample pictures.

## Open points for the owner

| Point | Default until answered |
|---|---|
| **The crest on a public post.** The crest animals may be used only while the project is private (CR-003, RB-3). A card in a public story makes them public. | Build with the current crests. The pull request says: private chats only until RB-3 replaces the art. The crest is one picture per house, so replacing it later needs no other change. |
| Should the card say where to take the quiz? | No. There is no public address yet. |

## Decisions made without asking

| Checkpoint | Decision | Why |
|---|---|---|
| W.1 | `ShareCard` renders its own template, and `result.html` prints it with one line instead of an `include` | An included template can read every field of the result page. This one can't reach a trait or a score, even by accident |
| W.1 | The low-confidence note and the Hatstall note are not on the card | SC-3 names the first; SC-2 doesn't list the second |
| W.1 | The privacy test also covers an all-dark Slytherin and 400 pseudo-random answer sets, and allows no number besides the four matches | A score or percentile then can't hide under any wording |
| W.2 | A third small script, `share-card-button.js` (0.4 KB), shows the section and loads the drawing script on request. `app.js` is unchanged | `app.js` is already at 2.0 KB of its 2 KB, and CR-006 is changing it |
| W.2 | The preview is the canvas itself, not an `<img>` | The CSP doesn't allow `blob:` pictures, and it stays as it is |
| W.2 | Stars only around the crest; numbers in Cinzel | Behind the text, stars looked like stray full stops, and Cormorant's 0 looks like an "o" |
| W.2 | No English text needed a dropped reason. The smallest text is 30 px | Longest texts of all houses, both sizes. PNGs are 1.1 to 1.5 MB |
| W.3 | The PNG comes from `toDataURL`, not `toBlob` | After a key press, Chromium kept `toBlob` waiting for up to 6.7 s, so keyboard users got no picture. `toDataURL` takes about 30 ms |
| W.3 | The section "Show your friends" stands above "Keep it or share it" | It is the safe way to share, so it comes first |
| W.3 | On the result page, scrolling still loads the second crest with the page's address as referrer, as before this change | It goes only to the app itself, and logs show the route pattern only. The card's buttons cause no such request |
| W.3 | The conformance check "static files are cached for ever" asks for pictures only in `app.css`, not in every stylesheet | `share-card.css` has none. Its caching, hash and ETag are still checked |
| W.3 | "What you bring" stands between the matches and the reasons. The crest is smaller: 330 px in a story and 190 px in a post | Same order as the result page. The room goes to the text, which stays at 32 to 36 px; Dutch and Indonesian will need some of it in W.4 |
| W.4 | The card may use the word "keberanian" (Indonesian) or "moed" (Dutch) inside a sentence | They name the trait Bravery, but they are also the plain words for courage. The tests forbid them as a label, and every other trait name everywhere |
| W.4 | The file name uses the house name of the language, such as `ravenklauw-story.png` | SC-7 |

## Evidence

2026-12-27, release build, headless Edge, 20 pictures (`docs/screenshots/cr-007/`): four houses, a Hatstall, an all-dark
Slytherin and the longest texts per house, in both shapes. Every text was complete and between y = 436 and 1650 in a
story. PNG files hold only picture data (`IHDR`, `IDAT`, `IEND`). The button checks passed eight times in a row: keyboard,
names, one PNG and nothing else handed to a stubbed share window, cancelling, a real failure, saving over plain `http`,
no result code in any request, a blocked script, and no JavaScript. The conformance
suite passes 22 of 22. Served sizes: `share-card.js` 3.8 KB,
`share-card-button.js` 0.4 KB, `share-card.css` 0.5 KB, `app.js` unchanged.

W.4, the same day: 60 pictures, 20 per language, all complete. No reason had to be dropped; the smallest main text is
31.5 px (Indonesian Ravenclaw post). Conformance 26 of 26. The heaviest page weighs 923 KB, or 928 KB with a picture.

Not tested: a real share window on a phone, and Safari or Firefox.
