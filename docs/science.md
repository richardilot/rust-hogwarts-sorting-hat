# The science behind the Sorting Hat

*For fun, not a diagnosis.* The Sorting Hat is **inspired by research**. It is not a validated test, and it is not a
psychological, medical, hiring or selection tool. Houses don't make anyone good or bad. This page explains what the
quiz measures, how the houses are linked to those measures, what the evidence supports and what it does not. The
engineering details are in [`technical/scoring.md`](technical/scoring.md), and the full design is in
[`plan/02-psychometrics.md`](plan/02-psychometrics.md).

## What it measures

The Sorting Hat measures seven traits. All seven use items from the public-domain International Personality Item
Pool (IPIP). Bravery uses an IPIP proxy for a VIA character strength, not the VIA questionnaire itself.

| Trait | Plain meaning | Items | Source inventory |
|---|---|---|---|
| Extraversion (E) | How much you seek out and enjoy company and activity | 6 | IPIP Big-Five markers (Goldberg, 1992) |
| Agreeableness (A) | How cooperative, trusting and considerate you tend to be | 6 | IPIP Big-Five markers |
| Conscientiousness (C) | How organised, reliable and purposeful you tend to be | 6 | IPIP Big-Five markers |
| Emotional Stability (ES) | How calm and steady you tend to feel under pressure | 6 | IPIP Big-Five markers |
| Intellect and Imagination (O) | How curious and open to ideas and art you tend to be | 6 | IPIP Big-Five markers |
| Honesty-Humility (H) | How sincere, modest and fair you tend to be | 5 | IPIP–HEXACO scales (Ashton, Lee & Goldberg, 2007) |
| Bravery (B) | How willing you are to face danger, difficulty or disapproval | 5 | IPIP proxy for the VIA strength of Bravery (Peterson & Seligman, 2004) |

The 40 items are the wording of the published IPIP scales, unchanged. Each is answered on a five-point scale from
"Very inaccurate" to "Very accurate", and each trait score is the average of its items. Six items per Big Five
trait is a short form. The design plan judges that enough for a light profile. The Mini-IPIP short form gets acceptable
reliability with only four items per trait (Donnellan et al., 2006).

## From traits to houses

Each house is linked to a pattern of traits. The links come from published studies, and they are weighted by
judgement, informed by the size of the reported effects. They are not fitted to data from this app.

| House | Traits that pull towards it | Evidence in the design |
|---|---|---|
| Gryffindor | Extraversion, Emotional Stability, Bravery | Extraversion: Crysel et al. (2015, marginal), Jakob et al. (2019), Baran et al. (2025, marginal). **Bravery is a design hypothesis.** |
| Hufflepuff | Agreeableness, Conscientiousness, Honesty-Humility; low Emotional Stability | Agreeableness: all three studies. Honesty-Humility: Baran et al. (2025). Conscientiousness: Jakob et al. (2019). |
| Ravenclaw | Intellect and Imagination; some Conscientiousness | Intellect: Jakob et al. (2019). Need for cognition: Crysel et al. (2015) and Baran et al. (2025). Conscientiousness: a design hypothesis. |
| Slytherin | Low Honesty-Humility and low Agreeableness; some Extraversion and Bravery | Low Honesty-Humility is used as a proxy for the Dark Triad traits (Baran et al., 2025). Low Agreeableness: Dark Triad literature. Bravery: boldness (Baran et al., 2025). |

The Slytherin link is the most uncertain. Its Honesty-Humility weight, −1.0, is the largest in its row, and it rests
on a proxy. A low Honesty-Humility score therefore counts most for Slytherin.

## How the Hat decides

1. **Scores.** Your answers become seven trait scores. Each is compared with a reference group, and the comparison is
   reported as a percentile. The reference group is provisional, so the percentiles are approximate.
2. **Houses.** Each house combines your trait scores with its weights, and the house with the highest total ranks
   first. A small calibration keeps the four houses roughly even across a typical population.
3. **Match.** The four match percentages show how your scores are spread across the houses. They sum to 100. They are
   not the chance that a house is right for you.
4. **Hatstall.** When the top two houses are nearly tied, the Hat says so. Your own preference then decides between
   them, but only between those two. A clear result is never changed by a preference.
5. **Low effort.** If nearly all of your answers are the same, the result is still shown, with a notice that the
   answers may not mean much.

During the quiz the Hat reacts the same way to every answer. It judges only at the reveal.

## The Extended mode, for adults only

Adults who choose the Extended sorting answer 27 more items: the Short Dark Triad (SD3), from Jones and Paulhus
(2014). It measures three everyday traits, Machiavellianism, Narcissism and Psychopathy, as they vary across the
general population. These are **everyday, subclinical traits, not a diagnosis**. A later critical review recommends
caution in reading the scale's scores (Latham & Stephenson, 2025), and two of its three parts overlap strongly.

- The Extended result adds a panel that describes these traits. It does not change the house. In the calibration
  simulation, about 87 % of visitors get the same house in both modes.
- The **Shadow Side** is a story layer, supplied by the project owner for the houses. It is labelled as lore, not
  measurement. It never changes the house. Only the Slytherin links have any basis in the research, and the others
  are guesses.
- Under-18s never see the Extended mode. The birth month and year are used to decide the mode, and never stored.

The SD3 is available for research use with attribution, not as public-domain material. A public release waits for
permission (see the release blockers in the [README](../README.md#release-blockers)).

## What the evidence shows, and what it does not

- The effects in the source studies are **small to moderate**, and some of them depend on fans wanting a house.
- The norms are provisional. Percentiles are approximate until the norms are computed from a published dataset.
- The weights are judgement calls informed by effect sizes. They are not regression coefficients.
- The Bravery to Gryffindor link is a hypothesis.
- Self-report is open to social desirability bias. The trait mapping is hidden during the quiz for that reason.
- An animated Hat is on screen during the quiz. It reacts the same way to every answer, but its effect on answers has
  not been tested.
- **This project has not run its own reliability or validity study.** Its scores have not been checked against any
  outcome, such as a real behaviour or a real choice. The figures for reliability and validity would come from the
  published sources of the items.

## Fairness and privacy

- The Standard quiz is the only mode for anyone under 18. The Extended mode is opt-in and for adults only.
- The age question asks for a birth month and year only, not a full date of birth.
- No answer, birth date or result is stored on a server. A result code holds the answers, and it is in the address.

## References

- Ashton, M. C., Lee, K., & Goldberg, L. R. (2007). The IPIP–HEXACO scales. *Personality and Individual Differences, 42*, 1515–1526.
- Baran, L., Flakus, M., & Stefanek, F. (2025). Harry Potter and personality assessment: The utility of the Sorting Hat Quiz in personality traits' assessment. *PLoS One, 20*(11), e0336123. https://doi.org/10.1371/journal.pone.0336123
- Crysel, L. C., Cook, C. L., Schember, T. O., & Webster, G. D. (2015). Harry Potter and the measures of personality: Extraverted Gryffindors, agreeable Hufflepuffs, clever Ravenclaws, and manipulative Slytherins. *Personality and Individual Differences, 83*, 174–179.
- Donnellan, M. B., Oswald, F. L., Baird, B. M., & Lucas, R. E. (2006). The Mini-IPIP scales. *Psychological Assessment, 18*(2), 192–203.
- Goldberg, L. R. (1992). The development of markers for the Big-Five factor structure. *Psychological Assessment, 4*, 26–42.
- Jakob, L., Garcia-Garzon, E., Jarke, H., & Dablander, F. (2019). The science behind the magic? The relation of the Harry Potter "Sorting Hat Quiz" to personality and human values. *Collabra: Psychology, 5*(1), 31. https://doi.org/10.1525/collabra.240
- Jones, D. N., & Paulhus, D. L. (2014). Introducing the Short Dark Triad (SD3): A brief measure of dark personality traits. *Assessment, 21*(1), 28–41.
- Knitter, L. A., Hoffmann, J., Eid, M., & Koch, T. (2025). Measuring the dark triad: A meta-analytical SEM study of two prominent short scales. *Frontiers in Psychology, 15*, 1469970. https://doi.org/10.3389/fpsyg.2024.1469970
- Latham, L., & Stephenson, Z. (2025). A critical review of the Short Dark Triad (SD3). *Personality Science, 6*, 27000710251388327. https://doi.org/10.1177/27000710251388327
- Lee, K., & Ashton, M. C. (2005). Psychopathy, Machiavellianism, and narcissism in the Five-Factor Model and the HEXACO model of personality structure. *Personality and Individual Differences, 38*, 1571–1582.
- Peterson, C., & Seligman, M. E. P. (2004). *Character strengths and virtues*. Oxford University Press.
- Goldberg, L. R., et al. (2006). The International Personality Item Pool and the future of public-domain personality measures. *Journal of Research in Personality, 40*, 84–96.

The full list, with the notes on which sources were checked only by their abstracts, is in
[`plan/02-psychometrics.md`](plan/02-psychometrics.md#10-references).
