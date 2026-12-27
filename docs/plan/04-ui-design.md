# 04 — UI / Visual Design Specification

> **The approved look is `docs/mockup/hall-mockup.html`** (CR-003, 2026-12-25). Open it in a browser. For how the
> hall, Hat, crests, cards and buttons look and move, the mock-up wins over this text. For content, behaviour,
> accessibility and anything the mock-up does not show, this document and 01–03 win. The mock-up's Hat lines,
> taglines, trait texts and scores are placeholders.

## 1. Art direction: "The Great Hall at Night"

Mood: candlelit, inky night sky, old parchment, gold-leaf detail. It should feel **mature
enough for adults and exciting for teens**: storybook-elegant, not cartoonish or childish.
Think illuminated manuscript meets a modern editorial layout: generous whitespace, strong
typography, restrained motion.

It must be **recognisably "wizarding"** without using any franchise asset (00 §6). All art is
made in-repo and pre-rendered to WebP from `docs/mockup/art-source/`. Two pieces are exempt from "original
design" while the project is private: the Hat and the four crest animals (00 §6).

### Design pillars
1. **Typography first.** Big, beautiful serif headlines carry the theme. Decoration is accent.
2. **One focal object per screen.** The question card during the quiz, with the Hat as its companion. Then the
   Hat, then the house banner. The hall is always a dim, soft backdrop and never competes with the text.
3. **Light is a material.** Warm candle glow (radial gradients) against cool night blue.
4. **The hall is alive, the ceremony is loud.** Ambient motion (Hat, candles, crowd) is slow and small during the
   quiz. Big motion is saved for the reveal. All of it can be paused with "Still the hall" (NFR-A4) and is
   disabled under `prefers-reduced-motion`.

## 2. Design tokens (CSS custom properties in `static/css/app.css`)

### Colour
| Token | Hex | Use |
|---|---|---|
| `--night-900` | `#070a14` | page background base |
| `--night-800` | `#0d1324` | sky gradient |
| `--night-700` | `#18203a` | raised surfaces on dark |
| `--parchment-100` | `#f4e8cc` | card surface |
| `--parchment-200` | `#e8d5a9` | card edge/shading |
| `--ink-900` | `#2a1d10` | text on parchment (contrast ≥ 10:1 on parchment-100) |
| `--ink-600` | `#5a4228` | secondary text on parchment (≥ 4.5:1) |
| `--gold-400` | `#e3c26b` | highlights, focus ring on dark |
| `--gold-600` | `#b8923a` | borders, rules, foil gradient stop |
| `--candle` | `#ffcf7a` | glow colour (use at low alpha) |
| `--text-on-night` | `#efe6d2` | body text on dark (≥ 12:1) |

House palettes (fan-standard colour pairs, generic and not trademarks). Set them via
`[data-house="…"]` on `<body>` for the result page:

| House | `--house-primary` | `--house-secondary` | Element motif |
|---|---|---|---|
| Gryffindor | `#7f0909` scarlet | `#d3a625` gold | Fire |
| Hufflepuff | `#ecb939` yellow | `#372e29` near-black | Earth |
| Ravenclaw | `#0e1a40` blue | `#946b2d` bronze | Air |
| Slytherin | `#1a472a` green | `#aaaaaa` silver | Water |

Every text/background pairing must be contrast-checked in checkpoint 2.7. Example: on Hufflepuff
yellow use `#372e29` text, never white.

### Typography (self-hosted woff2, SIL OFL; get the files via `npm pack @fontsource/<name>`)
| Role | Font | Notes |
|---|---|---|
| Display (H1/H2, house name) | **Cinzel** 600/700 | Roman inscriptional capitals with a classic feel. Letter-spacing 0.04em. |
| Body & question text | **Cormorant Garamond** 500/600 (+ italic) | Elegant book face. Body ≥ 18 px, since it runs small. |
| UI labels, buttons, numbers | **Cormorant SC** or Cinzel 500 | Small caps for labels. Tabular figures for %. |

Subset to Latin and `font-display: swap`. Preload only the display font plus regular body.
Type scale: `clamp()` fluid sizes, with H1 from 2.25 rem (mobile) to 4 rem (desktop).

### Space, radius, shadow
- 4 px base grid. Card padding `clamp(1.5rem, 4vw, 3rem)`.
- Parchment cards use a radius of 6 px with a deckled edge from an SVG mask, or simply 2 px
  if the mask is too costly.
- Shadows: `0 30px 60px -20px rgb(0 0 0 / .6)` plus a warm inner glow
  `inset 0 0 80px rgb(255 207 122 / .12)`.

## 3. Signature components

| Component | Spec |
|---|---|
| **The hall** (`_hall.html`, FR-29) | A fixed, `aria-hidden` scene behind every page, built from pre-rendered 2.5D layers with a slight parallax, one set for wide and one for narrow screens, back to front: night sky seen through tall arched windows; stone walls and roof beams with four plain banners in the house colours; floating candles and fire bowls; two long tables in perspective; a crowd of robed students **seen from behind, as silhouettes without faces**. The layers use soft shapes instead of a live blur, and a dark veil sits behind the card so that text contrast never depends on the art. Ambient motion: candles bob and flicker, and a few heads turn or lean at random-looking intervals. Below 768 px: one table and a short crowd band. Original composition, not a copy of a film set or still. |
| **Night sky** | The furthest layer of the hall: two layered radial gradients plus stars (no JS). Optional 120 s slow drift (reduced-motion: off). |
| **Floating candles** | About 12 candles at two depths on desktop and 5 on mobile, part of the hall on every page, with a `@keyframes` flicker on flame opacity/scale (2–4 s, staggered) and a soft glow. Reduced-motion: static. |
| **Parchment card** | Background `--parchment-100` with a subtle grain from an inline SVG `feTurbulence` data-URI (≤ 2 KB) plus edge darkening via `radial-gradient`. Text is `--ink-900`. |
| **Gold foil text** | `background: linear-gradient(100deg, gold-600, gold-400 40%, #fff3c4 50%, gold-400 60%, gold-600)` with `background-clip: text`. Used for H1 and the house name only. |
| **Rune scale (answer buttons)** | 5 large pill/medallion buttons in a row on desktop, stacked full-width on mobile below 520 px. Each shows its full label (never just numbers) plus a small numeral `1–5` hint for the keyboard. Hover/focus gets a gold ring and a slight lift. The selected state (on back navigation) is a filled gold border with a ✓ icon, so it isn't shown by colour only. |
| **Progress ribbon** | A thin gold line with 41 tick marks under the header, filling as you go, plus the text "12 of 41". The 41st tick is a small hat icon. |
| **Wax-seal button** | Primary CTA ("Begin", "Reveal my house"): a circular red-brown seal (CSS radial gradients) with an embossed original glyph, beside a text label. Secondary buttons are ghost buttons with a gold-600 border. |
| **The Hat** (FR-28) | The mock-up's pre-rendered Hat (`partials/_hat.html`): old brown leather, patched, frayed and dirty, with folds for a brow and a tear near the brim for a mouth. No drawn eyes or nose. Grumpy, curious, kind underneath; never frightening. One sprite sheet of 36 frames, played with CSS. It resembles the film and game Hat, so it is for private use only (00 §6, RB-3). |
| **Hat states** | `idle`: breathes and sways, with small shifts of the folds. `considering`: the same 0.8 s fold-shift and brow-raise after **every** answer, never delaying the next question. `speaking`: the mouth tear moves while a line shows. `verdict`: reveal only, a large twist and then a shout. The first three follow the neutral-Hat rule (02 §5b). |
| **Hat's line** | A short speech line beside the Hat, in Cormorant italic, at about five fixed points in the quiz (start, each quarter, the Hat's Question). Original, neutral text from `content.toml`. `aria-hidden`, because it is decorative. |
| **"Still the hall"** | A small ghost control in the page corner with a text label, at least 44 px tall. Pauses all ambient motion (NFR-A4). |
| **House crests** | 4 pre-rendered crests: an ornate scrolled shield in gold (Gryffindor, Hufflepuff) or silver (Ravenclaw, Slytherin) holding a lion, badger, eagle or serpent. The shields are our own; the animals are traced from a reference picture and are for private use only (00 §6, RB-3). Decorative, so `alt=""`: the house name is always text beside them. |
| **Radar chart** | 7-axis SVG drawn server-side (`web/svg.rs` computes the polygon points). It has a grid at 25/50/75/100 percentiles, the user's polygon filled with `--house-primary` at 35 % alpha plus a stroke in `--house-secondary`, and axis labels in small caps. It includes `<title>`/`<desc>` and a visually hidden data table alternative. |
| **Match bars** | 4 horizontal bars, sorted house first, with the house colour, the name and a tabular `%`. The sorted house's bar has a gold outline. |

## 4. Screens

**Language switcher (CR-006), every page:** `EN · ID · NL` at the top left, the current one in gold and underlined, 44 px targets. Screen
readers hear the full name. During the quiz on a phone the question counter needs that corner, so the switcher sits below the
card. The PDF leaves it out.

### 4.1 Landing `/`
- The full hall, with the Hat resting on a stool at the centre, idling. Centred Cinzel H1 in gold foil: "Which House Are You, *Really*?"
- Subtitle in Cormorant italic: "Forty questions from real personality science. One very
  old hat."
- Three small "chips": `≈ 7 minutes` · `No sign-up, nothing stored` · `Based on published research`
- Wax-seal CTA **Begin the Sorting**, plus a link "How does this work?" → `/about`.
- Directly under the seal, "What kind of test is this?" opens three short lines (FR-32).
- Footer: the short disclaimer and the IP disclaimer, in small type.

### 4.1a Age gate `/start` (FR-21)
- A parchment card titled "Before the Hat is placed upon your head…" with the subtitle "When were
  you born?". Two fields: **Month** (`<select>` whose first option is an empty "Month" placeholder)
  and **Year** (`<input inputmode="numeric" maxlength="4">`, empty, no placeholder year).
- A small privacy note under the fields: "We only use this to choose your questions. It isn't
  saved anywhere."
- Wax-seal button **Continue**. Nothing on this screen mentions 18, "adult", "unlock" or Extended.
- Under-18 submissions go straight to quiz item 1, with no interstitial.

### 4.1b Version choice (adults only, FR-22)
- Two cards side by side (stacked on mobile):
  - **The Standard Sorting** (primary, gold border, wax-seal button): "40 questions · ≈ 7 min".
  - **The Extended Sorting** (secondary, a darker night-blue card with a silver edge and a small
    "18+" chip): "67 questions · ≈ 12 min · adds everyday 'dark' traits and your house's Shadow
    Side". Selecting it expands an inline notice with the consent text from 02 §11.8 and a
    "I understand — begin" button. No JS needed: use `<details>`.

### 4.2 Quiz `/quiz`
- The hall stays behind the card, dimmer than on the landing page. The Hat sits on the top edge of the card,
  about 160 px tall on desktop and 88 px on mobile, outside `#card` so that it keeps moving between questions.
- At 390 × 844 the Hat, the statement and all five answers fit on one screen. If they do not, shrink the Hat first.
- Header: the progress ribbon and the "n of 41" counter.
- **Parchment card** (max-width 720 px), centred:
  - The instruction line on item 1 only (02 §2), in italic `--ink-600`.
  - The stem "Generally or typically, I…" in small caps `--ink-600`.
  - The statement in Cormorant 600, `clamp(1.6rem, 4vw, 2.4rem)` — for example
    "*can face my fears.*" (lower-cased first letter after the stem; do the casing in the
    template, keep the data verbatim).
  - The rune scale (5 buttons).
  - Footer row: a "← Back" ghost button (hidden on item 1), and the source footnote
    "From a real research questionnaire", which opens "Source: IPIP · Big-Five Factor Markers" (FR-13).
- Card transition: the new card rises in with a short plain-CSS animation (≤ 200 ms) and accepts clicks at once.
  No View Transitions (03 §4). Reduced-motion: instant.
- **Extended only, the SD3 interlude (after item 40):** the parchment card darkens to a
  "midnight parchment" variant (`--night-700` surface, `--text-on-night` ink, silver rule lines).
  It shows the interlude title and text from `items.toml [dark]` and a "Continue" button. Items
  41–67 keep this darker card and use the agreement scale labels. The stem line is hidden, because
  SD3 items are full sentences. The source footnote reads "Source: Short Dark Triad (Jones &
  Paulhus, 2014)".
- Item 41 / 68 (the Hat's Question): the card turns night-blue with gold ink. It offers 5 options
  laid out as 4 house-coloured seals plus "Let the Hat decide", with the reassurance note
  from `items.toml`.

### 4.3 Reveal & result `/r/{code}`
1. **Ceremony (≈ 5 s, skippable, reduced-motion → none):** the hall dims and the Hat moves centre-stage. This is
   where it finally judges: its folds twist and its brows work while 2–3 original "thinking" lines type out (e.g. "Hmm… plenty of
   nerve here… but what's this — a mind that won't sit still…"). Lines are chosen from
   `content.toml` based on the top-2 traits. Hatstall gets its own line ("Now *this* is
   difficult…"). A "Skip ›" link is always visible. CSS-only animation, with `app.js` only for
   skip. No-JS users see the result immediately (the ceremony is decorative and
   `aria-hidden`). Then the verdict: the Hat shouts the house name, the light warms to the house colours, and
   the crowd rises, claps and waves for about 3 s before settling. Every house gets the same celebration.
2. **Banner:** a full-width house-colour banner unfurls (`clip-path` animation) with the
   crest, then the house name in gold foil Cinzel, then a one-line tagline.
3. **Sections** (cards on dark background):
   - *Your match with each house* → match bars. If Hatstall: a callout "The Hat hesitated
     between X and Y — and took your wish into account."
   - *Why the Hat chose {House}* → 3 reason cards, each with: trait name, percentile meter,
     and a 1–2 sentence explanation linking the trait to the house virtue, plus a tiny
     "research: Baran et al. 2025" tag or "design hypothesis".
   - *How did the Hat know?* (FR-32) → three cards with an icon each: the statements, your scores, your house. They use the
     line icons in `static/img/icons.svg`, which are our own drawings.
   - *Your trait profile* → the radar chart plus 7 rows (name, plain-language meaning,
     percentile bar).
   - *Your second house* → a small card in the secondary house's colours.
   - *Your darker traits* (**Extended only**, FR-25): 3 silver bars (Machiavellianism,
     Narcissism, Psychopathy) with percentiles, a plain-language line each, and the
     "everyday, subclinical — not a diagnosis" label.
   - *The Shadow Side* (**Extended only**, FR-26): a full-width card in a desaturated version of
     the house colours on near-black, with a thin silver border and a faint smoke texture (SVG
     turbulence, static). It shows the shadow type chip (**Dark** or **Obsession**), the shadow
     name in Cinzel (e.g. *Forbidden Knowledge*), a 3-step intensity meter
     (faint · stirring · strong), and the lore paragraph. Under it, a small "What this is based on"
     line lists the construct anchors and their evidence level. A visible **"Lore, not science"**
     badge sits top-right. Reduced-motion: no smoke drift.
   - *Answer breakdown* → `<details>` with a table (FR-11). In Extended mode it adds the 27 SD3
     rows.
   - *Show your friends* → the wizard card (CR-007): choose story or post, see a preview, then share or save the picture. In a
     story, the top and bottom 250 px hold no text. Text is never smaller than 30 px. Samples: `docs/screenshots/cr-007/`.
   - *Share* → "Save as PDF" (the browser's print window with our print styles, CR-005) with
     an "Include my answers in the PDF" tick box, off by default, "Copy link"
     (the URL is the code) and "Take it again".
   - The disclaimer box and a link to `/about`.

### 4.4 About `/about`
- "In one minute" (FR-32) is always open: three steps, one warning, and four types of test as cards.
- Below it, an editorial long-read on parchment. Every section folds, and all of them print. Sections: What this is · Why not the DSM-5 ·
  The traits we measure · How the Hat decides (plain-language version of 02 §§3–5) ·
  What the research found (00 §3) · Limitations (02 §9) · Privacy (nothing stored) ·
  References · Not affiliated (IP).

### 4.5 Errors
- 404 "This corridor doesn't exist… (the staircases moved)" and 400 "That result code has
  been Confunded." (Spell names as generic words are fine. No book quotes.) Each has a
  button home.

## 5. Responsive & accessibility checklist (checkpoint 2.7 exit criteria)

Evidence of 2026-12-26: release build in headless Edge on the owner's Mac. Contrast was measured by taking each page
without its text and comparing every line of text with the pixels behind it (1st percentile), on 15 page states at 1440 and
390 px, including all four house palettes and Extended.

- [x] Layout works at 360, 390, 768, 1024 and 1440 px widths. *No sideways scrolling on any page. At 390 × 844 all five
      answers fit on the screen for all 67 items.*
- [x] Touch targets ≥ 44 px. The rune scale stacks below 520 px. *Every control measured at all five widths; links inside
      running text are exempt.*
- [x] All text contrast ≥ 4.5:1, verified per house palette. *Lowest body text 4.63:1 (Hufflepuff). Large gold headings
      are at least 3.17:1, where 3:1 is the limit.*
- [x] Focus is visible everywhere (gold ring on dark, ink ring on parchment).
- [x] The answer group is plain buttons with clear labels in a labelled group. Screen readers announce the question and
      "Question 12 of 41". *Checked in the markup only; a VoiceOver pass is still to do in 3.5.*
- [x] `aria-live="polite"` on the card container. Focus moves to the new question heading after a swap.
- [x] `prefers-reduced-motion: reduce` turns off all keyframes, transitions and the ceremony. *0 running animations.*
- [x] "Still the hall" pauses every ambient animation, by keyboard and with JavaScript off (NFR-A4). *Two screenshots 1.5 s
      apart are identical.*
- [x] Text contrast is measured over the brightest part of the hall, not only over plain night blue. *See above.*
- [x] `lang="en"`, a logical heading order, no text baked into images, and the SVG chart has a table alternative.
- [x] No-JS walkthrough of the whole quiz succeeds. *Extended, 68 answers.*

Lighthouse 12 (mobile, simulated): accessibility 100 and best practices 100 on `/`, `/start`, `/about` and a result page.

## 6. Page-weight budget (NFR-P7)
| Asset | Budget (compressed) |
|---|---|
| HTML per page | ≤ 15 KB |
| `app.css` | ≤ 25 KB |
| `htmx.min.js` | ≈ 16 KB br |
| `app.js` | ≤ 2 KB |
| Fonts (3–4 subset woff2) | ≤ 220 KB |
| Art on one page (hall, Hat, first crest, props) | ≤ 700 KB |
| **Total first load, any page, empty cache** | **≤ 1000 KB** |

**Measured 2026-12-26** (KB transferred, empty cache):

| Page | Phone (390 px) | Desktop (1440 px) |
|---|---|---|
| `/` | 538 | 605 |
| `/start` | 543 | 610 |
| `/about` | 319 | 386 |
| Result, first load | 736 | 803 |
| Result, scrolled to the end (second crest) | 825 | 891 |

By type on the heaviest page: art 732, fonts 117, JavaScript 20, CSS 11, HTML 11.

Raised from 350 KB by CR-003. Mock-up sizes: hall 170 KB wide or 55 KB narrow, Hat 256 KB, crests 86–96 KB each,
students, props and cheering crowd about 180 KB. Later pages reuse the cached hall and Hat.
