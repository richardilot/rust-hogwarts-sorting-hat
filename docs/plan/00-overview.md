# 00 — Project Overview

> **Phase:** Requirements & Design (Waterfall phases 1–2) — authored by Claude Opus 5.5 (high effort), 2026-11-30.
> **Status:** Awaiting sign-off by the project owner (Valentino). See `STATUS.md`.

## 1. Vision

A fast, beautiful, **Rust-powered** web app that sorts a visitor into one of the four
Hogwarts houses using **real, published personality-psychology items** instead of
made-up quiz questions. The result page explains *why*: which of the visitor's
measured traits match the house, based on the published studies that link Hogwarts houses to
personality traits.

App name: **The Witch and Wizard Sorting Hat** (owner, 2026-12-27). The project, repo and program keep the working title
**Rust Sorting Hat** (private repo). See §6 before any public release.

## 2. A correction that shapes the whole design

The brief mentions "DSM-5 or something". The **DSM-5 is a diagnostic manual for mental
disorders**, used by clinicians. It is *not* a personality test, and using it here would be
both inaccurate and inappropriate for a fun teen/adult audience.

What personality psychologists actually use for normal personality is **trait models**:

| Model | What it measures | Used here? |
|---|---|---|
| **Big Five / Five-Factor Model** | Extraversion, Agreeableness, Conscientiousness, Emotional Stability, Openness/Intellect | ✅ core |
| **HEXACO** | Big Five + **Honesty-Humility** | ✅ Honesty-Humility only |
| **VIA character strengths** | 24 strengths incl. **Bravery** | ✅ Bravery only |
| Dark Triad (Machiavellianism, narcissism, psychopathy) | "Dark" traits | ⚠️ **Adults only, opt-in** ("Extended mode", Short Dark Triad, 27 items). Everyone under 18, and adults who choose Standard, get low Honesty-Humility instead. See 02 §11 and ADR-001. |
| DSM-5 | Mental disorders | ❌ never |

Standard-mode items come from the **International Personality Item Pool (IPIP)**, which is
**public domain**, so no licensing issues. Extended-mode items come from the **SD3** (Jones &
Paulhus, 2014): free for research use with attribution, but **not** public domain (release
blocker RB-1). Full rationale: `02-psychometrics.md`.

## 3. What the research says (summary)

Three peer-reviewed studies link Hogwarts houses to personality traits:

1. **Crysel, Cook, Schember & Webster (2015)**, *Personality and Individual Differences*, 83, 174–179.
   Gryffindor: (marginally) extraverted. Hufflepuff: agreeable. Ravenclaw: need for cognition.
   Slytherin: Dark Triad.
2. **Jakob, Garcia-Garzon, Jarke & Dablander (2019)**, *Collabra: Psychology*, 5(1), 31.
   Replication with a larger sample. Similar pattern, but **small effect sizes**, and the
   effect vanished for people sorted against their wishes.
3. **Baran, Flakus & Stefanek (2025)**, *PLoS One*, 20(11), e0336123 (HEXACO).
   Hufflepuff: higher agreeableness (d≈.46) and **honesty-humility (d≈.51)**.
   Slytherin: Machiavellianism (d≈.86) and narcissistic rivalry (d≈.89). Ravenclaw: need for
   cognition (d≈.38). Effects were much clearer in readers of the books.

Design consequence: the app is **"inspired by research"**, not a validated instrument. The
UI must say so honestly, and the result page cites these papers (`/about`).

## 4. Waterfall plan & model hand-off

| # | Waterfall phase | Who | Output | Doc |
|---|---|---|---|---|
| 1 | Requirements | **Opus 5.5** (this session) | SRS | `01-requirements.md` |
| 2 | Design | **Opus 5.5** (this session) | Psychometric, architecture, UI design + item bank | `02`, `03`, `04`, `data/*.toml` |
| 3 | Implementation | **Opus 5.6**, Stages 1–2 | Working app | `05-stages.md` |
| 4 | Verification & release | **Opus 5.6**, Stage 3 | Test report, perf report, `v1.0.0` | `06-test-plan.md` |
| 5 | Documentation | **Haiku 5.5**, Stage 4 | README, technical docs | `05-stages.md` |
| 6 | Maintenance | Owner | — | `STATUS.md` change log |

**Gate rule (waterfall):** a stage starts only after the previous stage's exit criteria pass
and the owner merges its pull request. Checkpoints inside a stage need no approval. Requirement changes after sign-off go into the
change-request table in `STATUS.md`. They are not slipped silently into code.

## 5. Document map

```
CLAUDE.md                     ← read first by every model session
docs/plan/
  00-overview.md              ← this file
  01-requirements.md          ← SRS: FR / NFR / constraints (traceable IDs)
  02-psychometrics.md         ← science, traits, scoring algorithm, house weights
  03-architecture.md          ← Rust crates, modules, routes, data flow, perf design
  04-ui-design.md             ← visual language, screens, components, a11y
  05-stages.md                ← the 4 stages, their checkpoints, save/resume rules, the one prompt
  PROGRESS.md                 ← save file: current checkpoint and exact next action
  06-test-plan.md             ← verification plan + traceability matrix
  STATUS.md                   ← stage tracker, sign-offs, change requests
data/
  items.toml                  ← the 40 IPIP items (authored in this phase)
  scoring.toml                ← traits, provisional norms, house weights, tuning
```

## 6. Intellectual-property guardrails (important before any public release)

- Unofficial fan project, **not affiliated** with Warner Bros. Entertainment, Wizarding World
  Digital or J.K. Rowling. Put a disclaimer in the footer and on `/about`.
- **Allowed:** house *names* in text, house colour pairs, generic magical aesthetics
  (parchment, candles, night sky, wizard hats), and original artwork.
- **Not allowed:** official crests or logos, the film-franchise typeface or look-alike fonts
  (such as "Harry P"), film stills, actor images, quotations from the books or films, and
  the Wizarding World wordmark.
- **Private-use exception (CR-003, approved by the owner 2026-12-25).** While the repo and any deployment are
  private, two pieces of art may stay although they are not original designs: the Hat, modelled closely on the
  film and game Hat, and the four crest animals, redrawn by tracing a reference picture (AI-generated, marked
  "Grok") that is itself based on the house logos. Both must be replaced or cleared before going public (RB-3).
  Nothing else is exempt.
- The Extended mode's "Shadow Side" lore (02 §11.7) is written originally. It uses no character
  names and no blood-purity framing.
- The repo stays private for now. Before going public, rename the app (for example
  "The Four Houses — a personality sort") and re-check this list.
