use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Noun,
    PluralNoun,
    BaseVerb,
    PastVerb,
    PresentVerb,
    PastParticiple,
    Participle,
    Adjective,
    Adverb,
}

#[derive(Clone, Copy, Debug)]
pub struct Word {
    pub text: &'static str,
    pub takes_an: bool,
}

struct Noun {
    singular: &'static str,
    plural: &'static str,
    takes_an: bool,
}

struct Verb {
    base: &'static str,
    past: &'static str,
    present: &'static str,
    participle: &'static str,
    past_participle: &'static str,
}

const fn noun(singular: &'static str, plural: &'static str, takes_an: bool) -> Noun {
    Noun {
        singular,
        plural,
        takes_an,
    }
}

const fn verb(
    base: &'static str,
    past: &'static str,
    present: &'static str,
    participle: &'static str,
) -> Verb {
    Verb {
        base,
        past,
        present,
        participle,
        past_participle: past,
    }
}

const fn irregular_verb(
    base: &'static str,
    past: &'static str,
    present: &'static str,
    participle: &'static str,
    past_participle: &'static str,
) -> Verb {
    Verb {
        base,
        past,
        present,
        participle,
        past_participle,
    }
}

const fn word(text: &'static str, takes_an: bool) -> Word {
    Word { text, takes_an }
}

const NOUNS: &[Noun] = &[
    noun("robot", "robots", false),
    noun("sensor", "sensors", false),
    noun("circuit", "circuits", false),
    noun("gear", "gears", false),
    noun("photon", "photons", false),
    noun("molecule", "molecules", false),
    noun("engine", "engines", true),
    noun("electron", "electrons", true),
    noun("university", "universities", false),
    noun("hour", "hours", true),
    noun("actuator", "actuators", true),
    noun("algorithm", "algorithms", true),
    noun("amplifier", "amplifiers", true),
    noun("antenna", "antennae", true),
    noun("array", "arrays", true),
    noun("asteroid", "asteroids", true),
    noun("atom", "atoms", true),
    noun("axis", "axes", true),
    noun("battery", "batteries", false),
    noun("bearing", "bearings", false),
    noun("belt", "belts", false),
    noun("bolt", "bolts", false),
    noun("bracket", "brackets", false),
    noun("bridge", "bridges", false),
    noun("cable", "cables", false),
    noun("camera", "cameras", false),
    noun("capacitor", "capacitors", false),
    noun("cell", "cells", false),
    noun("chassis", "chassis", false),
    noun("chip", "chips", false),
    noun("clamp", "clamps", false),
    noun("coil", "coils", false),
    noun("comet", "comets", false),
    noun("component", "components", false),
    noun("computer", "computers", false),
    noun("connector", "connectors", false),
    noun("controller", "controllers", false),
    noun("crystal", "crystals", false),
    noun("dataframe", "dataframes", false),
    noun("dataset", "datasets", false),
    noun("diagram", "diagrams", false),
    noun("diode", "diodes", false),
    noun("display", "displays", false),
    noun("drone", "drones", false),
    noun("encoder", "encoders", true),
    noun("engineer", "engineers", true),
    noun("experiment", "experiments", true),
    noun("filter", "filters", false),
    noun("flywheel", "flywheels", false),
    noun("frame", "frames", false),
    noun("fulcrum", "fulcrums", false),
    noun("galaxy", "galaxies", false),
    noun("gauge", "gauges", false),
    noun("generator", "generators", false),
    noun("gripper", "grippers", false),
    noun("gyroscope", "gyroscopes", false),
    noun("hinge", "hinges", false),
    noun("hypothesis", "hypotheses", true),
    noun("impeller", "impellers", true),
    noun("indicator", "indicators", true),
    noun("insulator", "insulators", true),
    noun("invention", "inventions", true),
    noun("ion", "ions", true),
    noun("joint", "joints", false),
    noun("joystick", "joysticks", false),
    noun("laboratory", "laboratories", false),
    noun("laser", "lasers", false),
    noun("lens", "lenses", false),
    noun("lever", "levers", false),
    noun("linkage", "linkages", false),
    noun("magnet", "magnets", false),
    noun("matrix", "matrices", false),
    noun("mechanism", "mechanisms", false),
    noun("microcontroller", "microcontrollers", false),
    noun("microscope", "microscopes", false),
    noun("model", "models", false),
    noun("module", "modules", false),
    noun("motor", "motors", false),
    noun("neutron", "neutrons", false),
    noun("nozzle", "nozzles", false),
    noun("observatory", "observatories", true),
    noun("orbit", "orbits", true),
    noun("oscillator", "oscillators", true),
    noun("particle", "particles", false),
    noun("pendulum", "pendulums", false),
    noun("planet", "planets", false),
    noun("platform", "platforms", false),
    noun("processor", "processors", false),
    noun("program", "programs", false),
    noun("project", "projects", false),
    noun("propeller", "propellers", false),
    noun("proton", "protons", false),
    noun("prototype", "prototypes", false),
    noun("pulley", "pulleys", false),
    noun("pump", "pumps", false),
    noun("relay", "relays", false),
    noun("resistor", "resistors", false),
    noun("rover", "rovers", false),
    noun("satellite", "satellites", false),
    noun("scientist", "scientists", false),
    noun("servo", "servos", false),
    noun("simulation", "simulations", false),
    noun("socket", "sockets", false),
    noun("spring", "springs", false),
    noun("sprocket", "sprockets", false),
    noun("telescope", "telescopes", false),
    noun("terminal", "terminals", false),
    noun("transistor", "transistors", false),
    noun("turbine", "turbines", false),
    noun("valve", "valves", false),
    noun("vector", "vectors", false),
    noun("voltmeter", "voltmeters", false),
    noun("washer", "washers", false),
    noun("wheel", "wheels", false),
    noun("wire", "wires", false),
];

const VERBS: &[Verb] = &[
    verb("rotate", "rotated", "rotates", "rotating"),
    verb("explore", "explored", "explores", "exploring"),
    verb("calculate", "calculated", "calculates", "calculating"),
    verb("assemble", "assembled", "assembles", "assembling"),
    verb("measure", "measured", "measures", "measuring"),
    verb("build", "built", "builds", "building"),
    verb("accelerate", "accelerated", "accelerates", "accelerating"),
    verb("activate", "activated", "activates", "activating"),
    verb("adapt", "adapted", "adapts", "adapting"),
    verb("adjust", "adjusted", "adjusts", "adjusting"),
    verb("align", "aligned", "aligns", "aligning"),
    verb("amplify", "amplified", "amplifies", "amplifying"),
    verb("analyze", "analyzed", "analyzes", "analyzing"),
    verb("anchor", "anchored", "anchors", "anchoring"),
    verb("animate", "animated", "animates", "animating"),
    verb("apply", "applied", "applies", "applying"),
    verb("arrange", "arranged", "arranges", "arranging"),
    verb("attach", "attached", "attaches", "attaching"),
    verb("automate", "automated", "automates", "automating"),
    verb("balance", "balanced", "balances", "balancing"),
    verb("bend", "bent", "bends", "bending"),
    verb("calibrate", "calibrated", "calibrates", "calibrating"),
    verb("charge", "charged", "charges", "charging"),
    verb("check", "checked", "checks", "checking"),
    verb("clamp", "clamped", "clamps", "clamping"),
    verb("classify", "classified", "classifies", "classifying"),
    verb("code", "coded", "codes", "coding"),
    verb(
        "collaborate",
        "collaborated",
        "collaborates",
        "collaborating",
    ),
    verb("collect", "collected", "collects", "collecting"),
    verb("compare", "compared", "compares", "comparing"),
    verb("compile", "compiled", "compiles", "compiling"),
    verb("compute", "computed", "computes", "computing"),
    verb("configure", "configured", "configures", "configuring"),
    verb("connect", "connected", "connects", "connecting"),
    verb("construct", "constructed", "constructs", "constructing"),
    verb("control", "controlled", "controls", "controlling"),
    verb("convert", "converted", "converts", "converting"),
    verb("coordinate", "coordinated", "coordinates", "coordinating"),
    verb("count", "counted", "counts", "counting"),
    verb("create", "created", "creates", "creating"),
    verb("debug", "debugged", "debugs", "debugging"),
    verb("decode", "decoded", "decodes", "decoding"),
    verb("design", "designed", "designs", "designing"),
    verb("detect", "detected", "detects", "detecting"),
    verb("develop", "developed", "develops", "developing"),
    verb("discover", "discovered", "discovers", "discovering"),
    verb("display", "displayed", "displays", "displaying"),
    irregular_verb("draw", "drew", "draws", "drawing", "drawn"),
    irregular_verb("drive", "drove", "drives", "driving", "driven"),
    verb("encode", "encoded", "encodes", "encoding"),
    verb("engineer", "engineered", "engineers", "engineering"),
    verb("estimate", "estimated", "estimates", "estimating"),
    verb("evaluate", "evaluated", "evaluates", "evaluating"),
    verb("experiment", "experimented", "experiments", "experimenting"),
    verb("explain", "explained", "explains", "explaining"),
    verb("extend", "extended", "extends", "extending"),
    verb("fasten", "fastened", "fastens", "fastening"),
    verb("filter", "filtered", "filters", "filtering"),
    verb("fit", "fitted", "fits", "fitting"),
    verb("focus", "focused", "focuses", "focusing"),
    verb("generate", "generated", "generates", "generating"),
    verb("grip", "gripped", "grips", "gripping"),
    verb("guide", "guided", "guides", "guiding"),
    verb("identify", "identified", "identifies", "identifying"),
    verb("illustrate", "illustrated", "illustrates", "illustrating"),
    verb("imagine", "imagined", "imagines", "imagining"),
    verb("improve", "improved", "improves", "improving"),
    verb("inspect", "inspected", "inspects", "inspecting"),
    verb("install", "installed", "installs", "installing"),
    verb("integrate", "integrated", "integrates", "integrating"),
    verb("invent", "invented", "invents", "inventing"),
    verb("iterate", "iterated", "iterates", "iterating"),
    verb("join", "joined", "joins", "joining"),
    verb("learn", "learned", "learns", "learning"),
    verb("lift", "lifted", "lifts", "lifting"),
    verb("link", "linked", "links", "linking"),
    verb("map", "mapped", "maps", "mapping"),
    verb("model", "modeled", "models", "modeling"),
    verb("monitor", "monitored", "monitors", "monitoring"),
    verb("move", "moved", "moves", "moving"),
    verb("navigate", "navigated", "navigates", "navigating"),
    verb("observe", "observed", "observes", "observing"),
    verb("optimize", "optimized", "optimizes", "optimizing"),
    verb("oscillate", "oscillated", "oscillates", "oscillating"),
    verb("plan", "planned", "plans", "planning"),
    verb("plot", "plotted", "plots", "plotting"),
    verb("position", "positioned", "positions", "positioning"),
    verb("predict", "predicted", "predicts", "predicting"),
    verb("print", "printed", "prints", "printing"),
    verb("process", "processed", "processes", "processing"),
    verb("program", "programmed", "programs", "programming"),
    verb("prototype", "prototyped", "prototypes", "prototyping"),
    verb("record", "recorded", "records", "recording"),
    verb("recycle", "recycled", "recycles", "recycling"),
    verb("refine", "refined", "refines", "refining"),
    verb("repair", "repaired", "repairs", "repairing"),
    verb("research", "researched", "researches", "researching"),
    verb("revise", "revised", "revises", "revising"),
    verb("roll", "rolled", "rolls", "rolling"),
    verb("sample", "sampled", "samples", "sampling"),
    verb("scan", "scanned", "scans", "scanning"),
    verb("simulate", "simulated", "simulates", "simulating"),
    verb("solve", "solved", "solves", "solving"),
    verb("sort", "sorted", "sorts", "sorting"),
    verb("spin", "spun", "spins", "spinning"),
    verb("stabilize", "stabilized", "stabilizes", "stabilizing"),
    verb("steer", "steered", "steers", "steering"),
    verb("study", "studied", "studies", "studying"),
    verb(
        "synchronize",
        "synchronized",
        "synchronizes",
        "synchronizing",
    ),
    verb("test", "tested", "tests", "testing"),
    verb("tighten", "tightened", "tightens", "tightening"),
    verb("track", "tracked", "tracks", "tracking"),
    verb("transform", "transformed", "transforms", "transforming"),
    verb("transmit", "transmitted", "transmits", "transmitting"),
    verb("validate", "validated", "validates", "validating"),
    verb("verify", "verified", "verifies", "verifying"),
    verb("visualize", "visualized", "visualizes", "visualizing"),
    verb("weigh", "weighed", "weighs", "weighing"),
    irregular_verb("write", "wrote", "writes", "writing", "written"),
];

const ADJECTIVES: &[Word] = &[
    word("precise", false),
    word("curious", false),
    word("mechanical", false),
    word("electric", true),
    word("automated", true),
    word("innovative", true),
    word("useful", false),
    word("efficient", true),
    word("accurate", true),
    word("adaptable", true),
    word("agile", true),
    word("analog", true),
    word("autonomous", true),
    word("balanced", false),
    word("collaborative", false),
    word("compact", false),
    word("creative", false),
    word("digital", false),
    word("durable", false),
    word("dynamic", false),
    word("experimental", true),
    word("flexible", false),
    word("focused", false),
    word("ingenious", true),
    word("logical", false),
    word("magnetic", false),
    word("modular", false),
    word("optical", true),
    word("programmable", false),
    word("reliable", false),
    word("resilient", false),
    word("robotic", false),
    word("scientific", false),
    word("solar", false),
    word("stable", false),
    word("sustainable", false),
    word("technical", false),
    word("versatile", false),
];

const ADVERBS: &[Word] = &[
    word("carefully", false),
    word("smoothly", false),
    word("accurately", true),
    word("patiently", false),
    word("adaptively", true),
    word("automatically", true),
    word("boldly", false),
    word("calmly", false),
    word("clearly", false),
    word("collaboratively", false),
    word("consistently", false),
    word("creatively", false),
    word("curiously", false),
    word("digitally", false),
    word("diligently", false),
    word("efficiently", true),
    word("energetically", true),
    word("experimentally", true),
    word("flexibly", false),
    word("incrementally", true),
    word("independently", true),
    word("logically", false),
    word("methodically", false),
    word("precisely", false),
    word("quickly", false),
    word("quietly", false),
    word("reliably", false),
    word("safely", false),
    word("scientifically", false),
    word("steadily", false),
    word("successfully", false),
    word("systematically", false),
    word("thoughtfully", false),
];

pub fn choose(kind: Kind, rng: &mut impl Rng) -> Result<Word, String> {
    let length = match kind {
        Kind::Noun | Kind::PluralNoun => NOUNS.len(),
        Kind::BaseVerb
        | Kind::PastVerb
        | Kind::PresentVerb
        | Kind::PastParticiple
        | Kind::Participle => VERBS.len(),
        Kind::Adjective => ADJECTIVES.len(),
        Kind::Adverb => ADVERBS.len(),
    };
    if length == 0 {
        return Err(format!("No vocabulary available for {kind:?}"));
    }

    let index = rng.random_range(0..length);
    Ok(match kind {
        Kind::Noun | Kind::PluralNoun => {
            let noun = &NOUNS[index];
            Word {
                text: if kind == Kind::Noun {
                    noun.singular
                } else {
                    noun.plural
                },
                takes_an: noun.takes_an,
            }
        }
        Kind::BaseVerb
        | Kind::PastVerb
        | Kind::PresentVerb
        | Kind::PastParticiple
        | Kind::Participle => {
            let verb = &VERBS[index];
            Word {
                text: match kind {
                    Kind::BaseVerb => verb.base,
                    Kind::PastVerb => verb.past,
                    Kind::PresentVerb => verb.present,
                    Kind::PastParticiple => verb.past_participle,
                    Kind::Participle => verb.participle,
                    _ => unreachable!(),
                },
                takes_an: false,
            }
        }
        Kind::Adjective => ADJECTIVES[index],
        Kind::Adverb => ADVERBS[index],
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn corpus_meets_minimum_distinct_word_counts() {
        for (label, words, minimum) in [
            (
                "nouns",
                NOUNS.iter().map(|noun| noun.singular).collect::<Vec<_>>(),
                100,
            ),
            ("verbs", VERBS.iter().map(|verb| verb.base).collect(), 100),
            (
                "adjectives",
                ADJECTIVES.iter().map(|word| word.text).collect(),
                25,
            ),
            (
                "adverbs",
                ADVERBS.iter().map(|word| word.text).collect(),
                25,
            ),
        ] {
            let distinct: HashSet<_> = words.iter().collect();
            assert!(
                distinct.len() >= minimum,
                "{label}: only {} distinct words",
                distinct.len()
            );
            assert_eq!(distinct.len(), words.len(), "Duplicate {label}");
        }
    }

    #[test]
    fn every_form_is_a_single_lowercase_word_without_sentence_punctuation() {
        let forms = NOUNS
            .iter()
            .flat_map(|noun| [noun.singular, noun.plural])
            .chain(VERBS.iter().flat_map(|verb| {
                [
                    verb.base,
                    verb.past,
                    verb.present,
                    verb.participle,
                    verb.past_participle,
                ]
            }))
            .chain(ADJECTIVES.iter().chain(ADVERBS).map(|word| word.text));
        for form in forms {
            assert!(!form.is_empty());
            assert!(form.bytes().all(|byte| byte.is_ascii_lowercase()), "{form}");
        }
    }

    #[test]
    fn perfect_and_passive_forms_handle_irregular_verbs() {
        use rand::{SeedableRng, rngs::StdRng};

        let mut seen = HashSet::new();
        for seed in 0..1000 {
            let rng = StdRng::seed_from_u64(seed);
            let base = choose(Kind::BaseVerb, &mut rng.clone()).unwrap();
            let participle = choose(Kind::PastParticiple, &mut rng.clone()).unwrap();
            if let Some(expected) = match base.text {
                "draw" => Some("drawn"),
                "drive" => Some("driven"),
                "write" => Some("written"),
                _ => None,
            } {
                assert_eq!(participle.text, expected);
                seen.insert(base.text);
            }
        }
        assert_eq!(seen.len(), 3);
    }
}
