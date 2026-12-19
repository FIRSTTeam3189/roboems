use rand::Rng;

use crate::templates::Template;
use crate::vocabulary::{self, Kind, Word};

#[derive(Debug)]
enum Token<'a> {
    Text(&'a str),
    Slot(Kind, bool),
    Article(bool),
}

enum Piece<'a> {
    Text(&'a str),
    Word(Word, bool),
    Article(bool),
}

pub struct Section {
    pub template_index: usize,
    pub text: String,
}

fn parse(text: &str) -> Result<Vec<Token<'_>>, String> {
    let mut tokens = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let literal = &rest[..start];
        if literal.contains('}') {
            return Err("Unexpected closing brace".into());
        }
        tokens.push(Token::Text(literal));
        rest = &rest[start + 1..];
        let end = rest.find('}').ok_or("Unclosed template slot")?;
        let name = &rest[..end];
        let capitalized = name.starts_with(|c: char| c.is_ascii_uppercase());
        let kind = match name.to_ascii_lowercase().as_str() {
            "article" => {
                tokens.push(Token::Article(capitalized));
                rest = &rest[end + 1..];
                continue;
            }
            "noun" => Kind::Noun,
            "noun:plural" => Kind::PluralNoun,
            "verb:base" => Kind::BaseVerb,
            "verb:past" => Kind::PastVerb,
            "verb:present" => Kind::PresentVerb,
            "verb:past_participle" => Kind::PastParticiple,
            "participle" => Kind::Participle,
            "adjective" => Kind::Adjective,
            "adverb" => Kind::Adverb,
            _ => return Err(format!("Unknown template slot: {name}")),
        };
        tokens.push(Token::Slot(kind, capitalized));
        rest = &rest[end + 1..];
    }
    if rest.contains('}') {
        return Err("Unexpected closing brace".into());
    }
    tokens.push(Token::Text(rest));
    Ok(tokens)
}

fn sentence_count(text: &str) -> usize {
    let mut count = 0;
    let mut in_ending = false;
    for ch in text.chars() {
        if matches!(ch, '.' | '?' | '!') {
            if !in_ending {
                count += 1;
            }
            in_ending = true;
        } else if !ch.is_whitespace() && !matches!(ch, '"' | '\'') {
            in_ending = false;
        }
    }
    count
}

fn validate(text: &str) -> Result<Vec<Token<'_>>, String> {
    let tokens = parse(text)?;
    let sentences = sentence_count(text);
    if !(2..=4).contains(&sentences) {
        return Err(format!("Expected 2-4 sentences, found {sentences}"));
    }
    if !text.trim_end().ends_with(['.', '?', '!']) {
        return Err("Template must end with a complete sentence".into());
    }
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, Token::Article(_)) {
            let next = tokens[index + 1..]
                .iter()
                .find(|token| !matches!(token, Token::Text(text) if text.trim().is_empty()));
            if !matches!(next, Some(Token::Slot(Kind::Noun | Kind::Adjective, _))) {
                return Err("An article must precede a singular noun or adjective slot".into());
            }
        }
    }
    Ok(tokens)
}

fn append_word(output: &mut String, word: &str, capitalized: bool) {
    if capitalized {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            output.extend(first.to_uppercase());
            output.push_str(chars.as_str());
        }
    } else {
        output.push_str(word);
    }
}

fn render(pieces: &[Piece<'_>]) -> Result<String, String> {
    let mut output = String::new();
    for (index, piece) in pieces.iter().enumerate() {
        match piece {
            Piece::Text(text) => output.push_str(text),
            Piece::Word(word, capitalized) => append_word(&mut output, word.text, *capitalized),
            Piece::Article(capitalized) => {
                let next = pieces[index + 1..]
                    .iter()
                    .find(|piece| !matches!(piece, Piece::Text(text) if text.trim().is_empty()));
                let Some(Piece::Word(word, _)) = next else {
                    return Err("No word available to resolve indefinite article".into());
                };
                append_word(
                    &mut output,
                    if word.takes_an { "an" } else { "a" },
                    *capitalized,
                );
            }
        }
    }
    Ok(output.trim_end().to_owned())
}

pub fn generate(templates: &[Template], rng: &mut impl Rng) -> Result<Vec<Section>, String> {
    if templates.is_empty() {
        return Err("No poem templates available".into());
    }
    let parsed = templates
        .iter()
        .map(|template| {
            validate(template.text).map_err(|error| format!("{}: {error}", template.title))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut sections = Vec::with_capacity(3);
    for _ in 0..3 {
        let template_index = rng.random_range(0..templates.len());
        let pieces = parsed[template_index]
            .iter()
            .map(|token| match token {
                Token::Text(text) => Ok(Piece::Text(text)),
                Token::Slot(kind, capitalized) => {
                    vocabulary::choose(*kind, rng).map(|word| Piece::Word(word, *capitalized))
                }
                Token::Article(capitalized) => Ok(Piece::Article(*capitalized)),
            })
            .collect::<Result<Vec<_>, String>>()?;
        sections.push(Section {
            template_index,
            text: render(&pieces)?,
        });
    }
    Ok(sections)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::templates::TEMPLATES;

    #[test]
    fn template_literals_contain_only_fixed_grammar_words() {
        let allowed: HashSet<_> = "\
            the and or but nor for so yet as if that which who what when whenever \
            where why how until till than while from to of in on at by with upon \
            through into among along beside beneath before after behind beyond below like \
            around about round up down out off over back o'er \
            i me my mine myself we us our you your he him his she her they them their \
            it its thy thine this these those there here o 's \
            be been being am is are was were have has had do does did \
            can cannot could will would shall should may might must dare \
            all every either both each other next one two five ten thousand thousands \
            millions half several many more such no none everything \
            very not never still also then again ever just at first last sometimes"
            .split_whitespace()
            .collect();
        let mut unexpected = Vec::new();
        for template in TEMPLATES {
            for token in parse(template.text).unwrap() {
                if let Token::Text(text) = token {
                    for literal in text.split(|ch: char| !ch.is_ascii_alphabetic() && ch != '\'') {
                        let literal = literal.to_ascii_lowercase();
                        if !literal.is_empty() && !allowed.contains(literal.as_str()) {
                            unexpected.push(format!("{}: {literal}", template.title));
                        }
                    }
                }
            }
        }
        assert!(unexpected.is_empty(), "Fixed content words: {unexpected:?}");
    }

    #[test]
    fn meadow_passive_and_copular_perfect_phrases_use_past_participles() {
        let meadow = TEMPLATES
            .iter()
            .find(|template| template.title == "The Cow (the meadow)")
            .unwrap();
        let tokens = parse(meadow.text).unwrap();
        let by_clause = tokens.windows(3).find(|tokens| {
            matches!(&tokens[0], Token::Text(text) if text.trim_end().ends_with("And"))
                && matches!(&tokens[2], Token::Text(text) if text.trim_start().starts_with("by all"))
        }).unwrap();
        assert!(matches!(by_clause[1], Token::Slot(Kind::PastParticiple, _)));
        for template in TEMPLATES {
            let tokens = parse(template.text).unwrap();
            for pair in tokens.windows(2) {
                if let [Token::Text(text), Token::Slot(Kind::PastVerb, _)] = pair {
                    let previous = text
                        .split_whitespace()
                        .last()
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    assert!(
                        ![
                            "has", "have", "had", "being", "been", "am", "is", "are", "was", "were"
                        ]
                        .contains(&previous.as_str()),
                        "{}: simple past after {previous}",
                        template.title
                    );
                }
            }
        }
    }

    #[test]
    fn all_fifty_distinct_templates_render_with_two_to_four_sentences() {
        assert!(TEMPLATES.len() >= 50, "Only {} templates", TEMPLATES.len());
        let titles: HashSet<_> = TEMPLATES.iter().map(|template| template.title).collect();
        let texts: HashSet<_> = TEMPLATES.iter().map(|template| template.text).collect();
        assert_eq!(titles.len(), TEMPLATES.len(), "Duplicate template titles");
        assert_eq!(
            texts.len(),
            TEMPLATES.len(),
            "Duplicate template structures"
        );
        for template in TEMPLATES {
            assert!(!template.author.is_empty(), "{}", template.title);
            assert!(template.published <= 1885, "{}", template.title);
            let tokens = validate(template.text)
                .unwrap_or_else(|error| panic!("{}: {error}", template.title));
            assert!(
                tokens
                    .iter()
                    .any(|token| matches!(token, Token::Slot(_, _))),
                "{}",
                template.title
            );
            for seed in 0..10 {
                let sections = generate(
                    std::slice::from_ref(template),
                    &mut StdRng::seed_from_u64(seed),
                )
                .unwrap();
                for section in sections {
                    assert!(
                        (2..=4).contains(&sentence_count(&section.text)),
                        "{}",
                        template.title
                    );
                    assert!(!section.text.contains(['{', '}']), "{}", template.title);
                    assert_eq!(sentence_count(&section.text), sentence_count(template.text));
                }
            }
        }
    }

    #[test]
    fn passive_slots_render_participles_instead_of_simple_past() {
        let template = Template {
            title: "Grammar test",
            author: "Test",
            published: 0,
            text: "It has {verb:past_participle}. They are being {verb:past_participle}.",
        };
        for seed in 0..100 {
            for section in generate(
                std::slice::from_ref(&template),
                &mut StdRng::seed_from_u64(seed),
            )
            .unwrap()
            {
                assert!(
                    !section
                        .text
                        .split_whitespace()
                        .any(|word| matches!(word, "drew." | "drove." | "wrote."))
                );
            }
        }
    }

    #[test]
    fn output_has_three_sections_and_six_to_twelve_sentences() {
        for seed in 0..100 {
            let sections = generate(TEMPLATES, &mut StdRng::seed_from_u64(seed)).unwrap();
            assert_eq!(sections.len(), 3);
            let total: usize = sections
                .iter()
                .map(|section| sentence_count(&section.text))
                .sum();
            assert!((6..=12).contains(&total));
            for section in sections {
                assert!(!section.text.contains(['{', '}']));
                assert_eq!(
                    sentence_count(&section.text),
                    sentence_count(TEMPLATES[section.template_index].text)
                );
                assert_eq!(
                    section.text.matches('\n').count(),
                    TEMPLATES[section.template_index]
                        .text
                        .trim_end()
                        .matches('\n')
                        .count()
                );
            }
        }
    }

    #[test]
    fn repeated_templates_are_randomized_independently_and_seed_is_reproducible() {
        let templates = &TEMPLATES[1..2];
        let run = || generate(templates, &mut StdRng::seed_from_u64(42)).unwrap();
        let first = run();
        let second = run();
        assert!(first.iter().all(|section| section.template_index == 0));
        assert_ne!(first[0].text, first[1].text);
        assert_eq!(
            first.iter().map(|s| &s.text).collect::<Vec<_>>(),
            second.iter().map(|s| &s.text).collect::<Vec<_>>()
        );
    }

    #[test]
    fn articles_use_sound_and_the_immediately_following_adjective() {
        for (text, takes_an, expected) in [
            ("hour", true, "An hour"),
            ("university", false, "A university"),
            ("electric", true, "An electric robot"),
            ("useful", false, "A useful robot"),
        ] {
            let mut pieces = vec![
                Piece::Article(true),
                Piece::Text(" "),
                Piece::Word(Word { text, takes_an }, false),
            ];
            if matches!(text, "electric" | "useful") {
                pieces.extend([
                    Piece::Text(" "),
                    Piece::Word(
                        Word {
                            text: "robot",
                            takes_an: false,
                        },
                        false,
                    ),
                ]);
            }
            assert_eq!(render(&pieces).unwrap(), expected);
        }
    }

    #[test]
    fn rejects_invalid_templates_and_empty_collection() {
        for text in [
            "One sentence.",
            "One. Two. Three. Four. Five.",
            "One. Two. Unfinished",
            "{unknown}. Two.",
            "{noun. Two.",
            "One}. Two.",
            "{article} {noun:plural}. Two.",
            "One. Two {article}.",
        ] {
            assert!(validate(text).is_err(), "{text}");
        }
        assert!(generate(&[], &mut StdRng::seed_from_u64(0)).is_err());
        assert!(validate("One! Two? Three. Four.").is_ok());
    }

    #[test]
    fn slot_types_and_capitalization_are_preserved() {
        let tokens = parse("{Noun} {noun:plural} {verb:base} {verb:past} {verb:present} {participle} {adjective} {adverb}").unwrap();
        let kinds: Vec<_> = tokens
            .iter()
            .filter_map(|token| {
                if let Token::Slot(kind, capitalized) = token {
                    Some((*kind, *capitalized))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                (Kind::Noun, true),
                (Kind::PluralNoun, false),
                (Kind::BaseVerb, false),
                (Kind::PastVerb, false),
                (Kind::PresentVerb, false),
                (Kind::Participle, false),
                (Kind::Adjective, false),
                (Kind::Adverb, false)
            ]
        );
        assert_eq!(
            render(&[
                Piece::Word(
                    Word {
                        text: "robot",
                        takes_an: false
                    },
                    true
                ),
                Piece::Text(",\nThe "),
                Piece::Word(
                    Word {
                        text: "sensors",
                        takes_an: false
                    },
                    false
                ),
                Piece::Text(".")
            ])
            .unwrap(),
            "Robot,\nThe sensors."
        );
    }
}
