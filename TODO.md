# Roboems implementation plan

## Requirements

- Each manually annotated template contains 2-4 complete sentences.
- Generate exactly three independently selected template occurrences, with repeats allowed.
- Randomize every occurrence independently and join the sections with blank lines.
- Preserve fixed grammar words, punctuation, and line breaks.
- Replace nouns, verbs, adjectives, and adverbs with matching grammatical forms.
- Resolve indefinite articles from the pronunciation of the following generated word.
- Use curated, child-appropriate robotics, engineering, and science vocabulary.
- Keep source attribution for public-domain poem excerpts.
- Report invalid templates, missing vocabulary, and invalid CLI arguments explicitly.

## Implementation

- [x] Define typed slots, vocabulary entries, and template validation.
- [x] Add at least three annotated public-domain excerpts of 2-4 sentences.
- [x] Add curated vocabulary with noun/verb forms and a/an pronunciation hints.
- [x] Generate three sections with independent template and word selection.
- [x] Preserve formatting and resolve contextual articles and capitalization.
- [x] Provide a CLI with an optional reproducible seed and help.
- [x] Document usage, sources, and how to extend templates and vocabulary.
- [x] Test sentence bounds, output shape, repeat selection, article edge cases,
      grammatical forms, reproducibility, and invalid input.
- [x] Run formatting, tests, linting, and end-to-end CLI checks.

Initial MVP validation: all 10 tests passed; `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` passed.

## Corpus expansion

- [x] Expand to 50 distinct public-domain poem templates of 2-4 sentences.
- [x] Expand to at least 100 distinct noun entries (115 included).
- [x] Expand to at least 100 distinct verb entries (119 included).
- [x] Expand to at least 25 adjectives (38) and 25 adverbs (33).
- [x] Preserve explicit inflections and pronunciation-based article hints.
- [x] Add a past-participle slot for irregular perfect and passive constructions.
- [x] Document source collection and short-excerpt adaptations.
- [x] Verify corpus minimums, uniqueness, and every template's generated output.
- [x] Run all tests, formatting, strict Clippy, and a seeded CLI check.
- [x] Audit all fixed template words and replace remaining content words with slots.
- [x] Correct passive forms and add grammar-word and participle regression tests.

Expansion validation: all 17 tests passed, including all 50 templates rendered
across 10 seeds each. `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, and `cargo run -- --seed 42` passed.

## Deferred

- Automatic poem annotation or external dictionary ingestion.
- Rhyme, meter, and semantic coherence guarantees.
- GUI, web interface, and event-specific deployment.
