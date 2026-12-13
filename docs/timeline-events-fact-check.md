# Timeline events fact check

Reviewed the OpenAI incorporation entry (September 30, 2026), the NVIDIA CEO admission entry and the AI mathematics milestones (December 13, 2026) in [the events seed](../data/timeline/events.seed.json).

## OpenAI incorporation

The December 8, 2015 date is correct for the legal incorporation of OpenAI, Inc., rather than its public announcement.
The Delaware filing stamp on the [certificate of incorporation, Exhibit 1, PDF page 37](https://s.wsj.net/public/resources/documents/musk-suit-openai-altman-march-2024.pdf#page=37) establishes the date and corporation name.
The certificate is reproduced in a court filing hosted by The Wall Street Journal; the filing stamp itself is the evidence used here, not the complaint's allegations.

[Introducing OpenAI](https://openai.com/index/introducing-openai/) is dated December 11, 2015.
OpenAI's [ten-year retrospective](https://openai.com/index/ten-years/) independently identifies December 11 as the public announcement anniversary and distinguishes it from the start of operations in January 2016.
The original source link therefore supported a different milestone from the recorded date.

The event name now explicitly identifies incorporation, `sourceUrl` points to the certificate, and `yearAnnotation` explains the later announcement.
The date and provider remain unchanged; the stable ID, category eligibility and difficulty pool remain game configuration.
Regenerate the combined catalog with `pnpm timeline-merge-to-one` and validate it with `pnpm validate-timeline-data`.

## NVIDIA CEO admits affair, board opens investigation

The November 8, 2026 date is when Jensen Huang's letter to employees and NVIDIA's board statement were released.
The New York Times first reported the underlying story on October 29, 2026; that report is the earlier milestone and is not the recorded date.
Huang's later resignation (November 12) and reinstatement (November 23) are separate events and are not covered by this entry.

Sources:

- [ABC News: NVIDIA announces investigation of CEO amid foreign intelligence target allegations](https://abc7news.com/20024740/), dated November 9, 2026, quoting NVIDIA's November 8 statement and Huang's message, used as `sourceUrl`.
- [CNN: Nvidia CEO Jensen Huang admits affair as company launches investigation into foreign spy accusations](https://www.cnn.com/2026/11/08/business/nvidia-investigation-ceo-jensen-huang), dated November 8, 2026 (not retrievable during review; cited from search results).
- [TechCrunch timeline](https://techcrunch.com/2026/12/01/nvidia-ceo-jensen-huangs-affair-with-alleged-chinese-spy-a-timeline/), published December 1, 2026, used for the sequence of dates.
- Reuters and Bloomberg coverage of the same statement, seen via search summaries only.

Wording choices: the affair is stated as fact because Huang admitted it himself in his letter.
The espionage claims are not asserted: the name says only that the board opened an investigation, and the annotation notes the foreign-intelligence reports are unconfirmed.
The allegations that Alice Huang was a Chinese intelligence asset are omitted; Singapore's ministry said on November 12 that she was not investigated for espionage.
Reports of other affairs were not confirmed by NVIDIA and are left out.

## AI mathematics milestones

Ten events record headline AI mathematics results from 2024 to December 2026.
Each date is the first public announcement; later certification or review dates are kept in `yearAnnotation` or below.
Names say "claims" wherever no independent verification was published by December 13, 2026, and they keep each result's narrow scope, for example forced rather than unforced Navier–Stokes, or Yang–Mills existence without the mass gap.

| Event ID                                 | Date       | Verification status and wording                                                                                                                              | Evidence                                                                                                                                                                                                      |
| ---------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `deepmind-imo-2024-silver`               | 2024-07-25 | Official DeepMind post; 28/42 points after manual Lean translation of the problems                                                                           | [DeepMind](https://deepmind.google/blog/ai-solves-imo-problems-at-silver-medal-level/)                                                                                                                        |
| `openai-imo-2025-gold`                   | 2025-07-19 | Graded by three former medalists, not by the IMO, so "claims"                                                                                                | [Simon Willison](https://simonwillison.net/2025/Jul/19/openai-gold-medal-math-olympiad/), [Axios](https://www.axios.com/2025/07/21/openai-deepmind-math-olympiad-ai)                                          |
| `deepmind-imo-2025-gold`                 | 2025-07-21 | Certified by IMO coordinators                                                                                                                                | [DeepMind](https://deepmind.google/blog/advanced-version-of-gemini-with-deep-think-officially-achieves-gold-medal-standard-at-the-international-mathematical-olympiad/)                                       |
| `alpoge-claude-jacobian-counterexample`  | 2026-07-19 | Gao's preprint dates the refutation to July 19, while one list says July 20; independent Lean and Isabelle checks confirm the map; n = 2 remains open        | [arXiv 2608.00222](https://arxiv.org/abs/2608.00222), [Isabelle AFP](https://isa-afp.org/entries/Jacobian_Counterexample.html)                                                                                |
| `claude-formalizes-fermats-last-theorem` | 2026-09-04 | A formalization of a known theorem, not a new proof; Anthropic quotes reviewer Kevin Buzzard                                                                 | [Anthropic](https://www.anthropic.com/research/formalizing-fermats-last-theorem)                                                                                                                              |
| `openai-navier-stokes-forced-blowup`     | 2026-09-08 | Forced case only (Clay statements C and D); not independently verified; priority disputed with Buckmaster and Alpöge's forced-Euler work                     | [OpenAI](https://openai.com/index/navier-stokes-solution/), [Tufts Daily](https://www.tuftsdaily.com/article/2026/09/mathematicians-still-checking-the-navier-stokes-proof-that-openai-claims-to-have-solved) |
| `openai-722-math-manuscripts`            | 2026-10-06 | Three preprints withdrawn October 7 after a sign error; secondary source because the primary record is a repository commit                                   | [Tech Insider](https://tech-insider.org/openai-withdraws-3-math-papers-722-dump-2026/)                                                                                                                        |
| `openai-yang-mills-existence`            | 2026-10-26 | Existence only, not the mass gap; later committee validation of the Lean code is reported only by secondary outlets                                          | [OpenAI](https://openai.com/index/building-scientific-understanding-with-academic-communities/)                                                                                                               |
| `alpoge-claude-riemann-hypothesis`       | 2026-11-20 | Lean library released November 20; the Lean FRO and Mathlib Initiative certified it on November 21; the Clay process and a human-readable proof are separate | [Lean FRO and Mathlib statement](https://leanprover-community.github.io/blog/posts/riemann-hypothesis/), [Rubinstein's independent check](https://www.math.uwaterloo.ca/~mrubinst/alpoge_claude_grh/)         |
| `openai-smooth-4d-poincare-disproof`     | 2026-12-04 | The Lean target covers only the existence of an exotic 4-sphere; expert verification was pending                                                             | [The Next Web](https://thenextweb.com/news/openai-smooth-4d-poincare-conjecture-disproof)                                                                                                                     |

Not added because no primary source or verification was found during this review: the unforced Navier–Stokes blow-up (Buckmaster and Alpöge), Exponential Time Hypothesis disproofs, VP ≠ VNP, the Sendov and cycle double cover proofs, and the Schanuel and abc conjecture claims from December 11–12, 2026.
