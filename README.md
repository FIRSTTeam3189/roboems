# Roboems

A small Rust CLI that generates child-appropriate robotics, engineering, and
science mad-lib poetry.

```sh
cargo run
cargo run -- --seed 42
cargo run -- --help
```

Each run independently picks three templates, allowing repeats, then chooses
fresh words for every occurrence. Each template has 2-4 sentences, so the output
has 6-12 sentences in three sections separated by blank lines. Poem text goes to
stdout; source attribution goes to stderr. Seeds reproduce output with the same
application and dependency versions.

## Templates and vocabulary

The curated corpus contains **50 distinct templates**, **115 nouns**,
**119 verbs**, **38 adjectives**, and **33 adverbs**. Noun and verb counts
refer to distinct dictionary entries, not their inflected forms.

[Templates](src/templates.rs) are manually annotated adaptations of excerpts from:

- William Blake, *The Tyger* (1794), first two stanzas.
- William Wordsworth, *I Wandered Lonely as a Cloud* (1815 revision), first two stanzas.
- Robert Louis Stevenson, *Bed in Summer*, in *A Child's Garden of Verses*
  (1885), first two stanzas.
- Another 47 short adaptations from *A Child's Garden of Verses*, including
  *My Shadow*, *Rain*, *The Moon*, *Foreign Lands*, *The Lamplighter*, and
  *Looking-Glass River*. Longer poems provide multiple distinct excerpts;
  50 templates does not mean 50 different source poems.

The Stevenson source text is available from
[Project Gutenberg, ebook 19722](https://www.gutenberg.org/ebooks/19722).
New excerpts retain their source's grammatical scaffold, but punctuation,
connecting words, and occasional clauses are adapted to make each template
2-4 complete sentences and keep the fixed text event-appropriate.
Fixed grammar includes auxiliary/copular verbs, pronouns, determiners,
prepositions, conjunctions, particles, quantifiers, and grammatical degree or
negation words. Content verbs, nouns, adjectives, and descriptive adverbs use
slots. A corpus-wide regression check rejects non-grammar words in literal text.

These works are public domain in the United States. Check local public-domain
rules before distributing new sources elsewhere. Fixed grammar words and
punctuation remain; content words are replaced. Rhyme, meter, and semantic
coherence are not guaranteed.

Supported slots:

| Slot | Meaning |
| --- | --- |
| `{noun}` | Singular noun |
| `{noun:plural}` | Plural noun |
| `{verb:base}` | Base verb |
| `{verb:past}` | Past-tense verb |
| `{verb:present}` | Third-person singular present verb |
| `{verb:past_participle}` | Past participle for perfect or passive constructions |
| `{participle}` | Present participle |
| `{adjective}` | Adjective |
| `{adverb}` | Adverb |
| `{article}` | Contextual a/an |

Capitalize the first letter of a slot name, such as `{Noun}`, to capitalize its
replacement. An article must be followed by a singular noun or adjective slot
with only whitespace between them. It uses that word's pronunciation hint,
not its spelling: "an hour", "a university", "an electric robot".

Add words to the curated [vocabulary](src/vocabulary.rs), including explicit
grammatical forms and pronunciation hints. Review both new vocabulary and fixed
template text for event suitability; there is no external dictionary or content
feed. Templates must contain 2-4 complete sentences, ending in `.`, `?`, or `!`.
The validator counts terminal punctuation groups, so avoid abbreviations,
decimals, and ellipses in templates and replacement words. Authors must review
sentence completeness and grammatical slot choices manually.
Regular verbs use their past tense as the past participle; verbs with differing
forms use explicit irregular entries (for example, draw/drew/drawn). Use
`{verb:past_participle}` after "has", "had", or in passive constructions,
not `{verb:past}`.

## Development

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

See [TODO.md](TODO.md) for the implementation checklist and deferred scope.
Tests enforce the minimum distinct word counts and 50 unique templates, render
every template across multiple seeds, and check irregular past participles.
They also check fixed grammar words and prevent simple past-tense slots in
perfect or passive constructions.
