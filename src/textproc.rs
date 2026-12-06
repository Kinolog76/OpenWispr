//! Text post-processing for OpenWispr transcriptions.
//!
//! Whisper's raw output needs help to read like typed text: it sometimes skips
//! punctuation, keeps filler sounds, and hallucinates YouTube-style credits on
//! silence. This module turns raw segments into clean, well-punctuated text and
//! optionally applies spoken punctuation commands ("запятая", "new line", ...).

use fancy_regex::Regex;
use std::sync::LazyLock;

fn prompt_for_language(language: &str) -> Option<&'static str> {
    match language {
        "ru" => Some(
            "Привет! Это аккуратная диктовка: текст с правильной пунктуацией — запятые, точки, тире, вопросительные и восклицательные знаки.",
        ),
        "uk" => Some(
            "Привіт! Це акуратна диктовка: текст із правильною пунктуацією — коми, крапки, тире, знаки питання та оклику.",
        ),
        "en" => Some(
            "Hello! This is a careful dictation: text with proper punctuation — commas, periods, dashes, question marks and exclamation points.",
        ),
        "de" => Some(
            "Hallo! Dies ist ein sorgfältiges Diktat: Text mit korrekter Zeichensetzung — Kommas, Punkte, Fragezeichen.",
        ),
        "fr" => Some(
            "Bonjour ! Ceci est une dictée soignée : un texte bien ponctué — virgules, points, points d'interrogation.",
        ),
        "es" => Some(
            "¡Hola! Este es un dictado cuidadoso: texto con puntuación correcta — comas, puntos, signos de interrogación.",
        ),
        "it" => Some(
            "Ciao! Questo è un dettato accurato: testo con punteggiatura corretta — virgole, punti, punti interrogativi.",
        ),
        "pl" => Some(
            "Cześć! To staranne dyktando: tekst z poprawną interpunkcją — przecinki, kropki, znaki zapytania.",
        ),
        _ => None,
    }
}

const HALLUCINATIONS: &[&str] = &[
    "субтитры делал",
    "субтитры сделал",
    "субтитры создавал",
    "субтитры подготовил",
    "субтитры подогнал",
    "редактор субтитров",
    "корректор а.",
    "продолжение следует",
    "спасибо за просмотр",
    "подписывайтесь на канал",
    "ставьте лайки",
    "динамическая реклама",
    "фильм снят",
    "игорь негода",
    "dimatorzok",
    "thanks for watching",
    "thank you for watching",
    "please subscribe",
    "like and subscribe",
    "see you in the next video",
    "subtitles by",
    "amara.org",
    "www.youtube.com",
];

static FILLERS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:um+|uh+|erm+|hmm+|mhm+|э-?э+|эм+|м-?м+|ммм+|а-?а+э?)\b[,.]?\s*")
        .expect("valid fillers regex")
});

const SPOKEN_RULES: &[(&str, &str)] = &[
    // Russian
    (r"с\s+новой\s+строки|новая\s+строка", "\n"),
    (r"новый\s+абзац|с\s+нового\s+абзаца", "\n\n"),
    (r"вопросительный\s+знак|знак\s+вопроса", "?"),
    (r"восклицательный\s+знак", "!"),
    (r"точка\s+с\s+запятой", ";"),
    (r"двоеточие", ":"),
    (r"запятая", ","),
    (r"многоточие", "…"),
    (r"точка", "."),
    (r"тире", "—"),
    (r"открыть\s+скобку", "("),
    (r"закрыть\s+скобку", ")"),
    (r"открыть\s+кавычки", "«"),
    (r"закрыть\s+кавычки", "»"),
    // English
    (r"new\s+line", "\n"),
    (r"new\s+paragraph", "\n\n"),
    (r"question\s+mark", "?"),
    (r"exclamation\s+(?:mark|point)", "!"),
    (r"semicolon", ";"),
    (r"colon", ":"),
    (r"comma", ","),
    (r"ellipsis", "…"),
    (r"period|full\s+stop", "."),
    (r"dash", "—"),
    (r"open\s+paren(?:thesis)?", "("),
    (r"close\s+paren(?:thesis)?", ")"),
    (r"open\s+quotes?", "“"),
    (r"close\s+quotes?", "”"),
];

static SPOKEN_RES: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    SPOKEN_RULES
        .iter()
        .map(|(pat, repl)| {
            let full = format!(r"(?i)[,.\s]*\b(?:{pat})\b[,.]?");
            (Regex::new(&full).expect("valid spoken rule regex"), *repl)
        })
        .collect()
});

static SENT_SPLIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<=[.!?…])\s+").expect("valid sentence split regex"));

static RE_SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t]+").unwrap());
static RE_NEWLINE_SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" ?\n ?").unwrap());
static RE_SPACE_BEFORE_PUNCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+([,.!?…;:%)»])").unwrap());
static RE_SPACE_AFTER_OPEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([«(])\s+").unwrap());
static RE_SPACE_AFTER_PUNCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([,.!?…;:])(?=[^\s\d,.!?…;:)»\n])").unwrap());
static RE_DUP_PUNCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([,.!?;:])(?:\s*[,.])+").unwrap());
static RE_CAP_AFTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([.!?…]\s+|\n)(\w)").unwrap());

const END_PUNCT: &str = ".!?…:;,—-\n";

/// Build the initial prompt: punctuation style nudge + custom vocabulary.
pub fn initial_prompt(language: Option<&str>, custom_words: &str) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(lang) = language.filter(|l| !l.is_empty())
        && let Some(base) = prompt_for_language(lang)
    {
        parts.push(base.to_string());
    }

    let words: Vec<&str> = custom_words
        .split(',')
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .collect();
    if !words.is_empty() {
        parts.push(format!("{}.", words.join(", ")));
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

fn split_regex<'a>(rx: &Regex, text: &'a str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut last = 0;
    let mut pos = 0;
    while pos <= text.len() {
        match rx.find_from_pos(text, pos) {
            Ok(Some(m)) => {
                parts.push(&text[last..m.start()]);
                last = m.end();
                pos = if m.end() > pos {
                    m.end()
                } else {
                    match text[pos..].chars().next() {
                        Some(c) => pos + c.len_utf8(),
                        None => break,
                    }
                };
            }
            _ => break,
        }
    }
    parts.push(&text[last..]);
    parts
}

fn drop_hallucinations(text: &str) -> String {
    let mut kept = Vec::new();
    for sentence in split_regex(&SENT_SPLIT_RE, text) {
        let low = sentence.to_lowercase();
        if HALLUCINATIONS.iter().any(|h| low.contains(h)) {
            continue;
        }
        kept.push(sentence);
    }
    kept.join(" ")
}

fn apply_spoken_punctuation(text: &str) -> String {
    let mut out = text.to_string();
    for (rx, repl) in SPOKEN_RES.iter() {
        out = rx.replace_all(&out, *repl).into_owned();
    }
    out
}

fn normalize(text: &str) -> String {
    let s = RE_SPACES.replace_all(text, " ");
    let s = RE_NEWLINE_SPACES.replace_all(&s, "\n");
    let s = RE_SPACE_BEFORE_PUNCT.replace_all(&s, "$1");
    let s = RE_SPACE_AFTER_OPEN.replace_all(&s, "$1");
    let s = RE_SPACE_AFTER_PUNCT.replace_all(&s, "$1 ");
    let s = RE_DUP_PUNCT.replace_all(&s, "$1");
    s.trim().to_string()
}

fn capitalize_sentences(text: &str) -> String {
    let replaced = RE_CAP_AFTER.replace_all(text, |caps: &fancy_regex::Captures<'_, str>| {
        let prefix = caps.get(1).map_or("", |m| m.as_str());
        let ch = caps.get(2).map_or("", |m| m.as_str());
        format!("{prefix}{}", ch.to_uppercase())
    });

    let mut chars = replaced.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// Full post-processing pipeline for one transcription.
pub fn clean(text: &str, spoken_punctuation: bool, ensure_period: bool) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut out = drop_hallucinations(text);
    out = FILLERS_RE.replace_all(&out, "").into_owned();
    if spoken_punctuation {
        out = apply_spoken_punctuation(&out);
    }
    out = normalize(&out);
    out = capitalize_sentences(&out);
    if ensure_period
        && out.chars().count() > 2
        && out.chars().last().is_some_and(|c| !END_PUNCT.contains(c))
    {
        out.push('.');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_initial_prompt() {
        assert!(initial_prompt(None, "").is_none());
        let p = initial_prompt(Some("ru"), " Kubernetes , OpenWispr ").unwrap();
        assert!(p.contains("аккуратная диктовка"));
        assert!(p.ends_with("Kubernetes, OpenWispr."));
    }

    #[test]
    fn drops_hallucinations_and_fillers() {
        let raw = "эм привет мир. Спасибо за просмотр и подписывайтесь на канал!";
        let cleaned = clean(raw, false, true);
        assert_eq!(cleaned, "Привет мир.");
    }

    #[test]
    fn applies_russian_spoken_punctuation() {
        let raw = "привет, запятая, как дела, вопросительный знак новая строка отлично точка";
        let cleaned = clean(raw, true, true);
        assert_eq!(cleaned, "Привет, как дела?\nОтлично.");
    }

    #[test]
    fn capitalizes_and_adds_period() {
        let raw = "первое предложение. второе предложение";
        assert_eq!(
            clean(raw, false, true),
            "Первое предложение. Второе предложение."
        );
    }
}
