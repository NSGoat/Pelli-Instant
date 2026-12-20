//! The advisor's answer, read and tidied before anyone sees it: the JSON
//! parsed, placeholders and empty compliments dropped, sentences
//! capitalised and closed. An answer in the wrong script or language, or a
//! photo To review or Rejected left without any issue, is asked again once
//! (another seed).

use cull_types::Verdict;
use serde::{Deserialize, Serialize};

/// A comment on a photo (contract `Advice`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Advice {
    /// What makes the frame worth keeping, at most 2.
    pub strengths: Vec<String>,
    /// What a demanding photographer would hold against it, at most 2.
    pub issues: Vec<String>,
}

/// The answer, tidied; `retry` says why it is worth asking again.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cleaned {
    pub advice: Advice,
    pub retry: Option<&'static str>,
}

#[derive(Deserialize)]
struct Raw {
    #[serde(default)]
    strengths: Vec<String>,
    #[serde(default)]
    issues: Vec<String>,
}

/// Said instead of nothing (lowercase, without the final dot).
const PLACEHOLDERS: &[&str] = &[
    "null",
    "none",
    "n/a",
    "na",
    "-",
    "nothing",
    "nothing to report",
    "not visible",
    "non visible",
    "rien",
    "rien à signaler",
    "aucun",
    "aucune",
    "ninguno",
    "ninguna",
    "nada",
    "nessuno",
    "nulla",
    "keine",
    "kein",
    "nichts",
    "nenhum",
    "nenhuma",
    "geen",
    "brak",
    "inga",
    "ingen",
    "intet",
    "ingenting",
    "ikke noe",
    "ei mitään",
    "nic",
    "žádné",
    "žádný",
    "yok",
    "hiçbiri",
    "hiçbir şey",
    "нет",
    "ничего",
    "отсутствует",
    "немає",
    "нічого",
    "无",
    "没有",
    "暂无",
    "無",
    "沒有",
    "暫無",
    "なし",
    "特になし",
    "該当なし",
    "없음",
    "없습니다",
    "해당 없음",
];

/// Empty compliments, in the app's languages: a strength made of one is no
/// strength (rule 4 of the prompt, which the model sometimes forgets).
const VAGUE: &[&str] = &[
    // fr
    "belle photo",
    "belle image",
    "magnifique",
    "superbe",
    "réussie",
    "bien composée",
    "composition équilibrée",
    "harmonieuse",
    "harmonieux",
    "intéressante",
    "bien centrée",
    "bien centré",
    // en
    "beautiful photo",
    "beautiful image",
    "stunning",
    "great shot",
    "nice shot",
    "well composed",
    "balanced composition",
    "harmonious",
    "well centered",
    "well centred",
    // es, it, pt
    "foto preciosa",
    "bonita foto",
    "bien compuesta",
    "composición equilibrada",
    "bella foto",
    "ben composta",
    "composizione equilibrata",
    "foto linda",
    "bem composta",
    "composição equilibrada",
    // de, nl, pl, sv
    "schönes foto",
    "gut komponiert",
    "ausgewogene komposition",
    "mooie foto",
    "goed gecomponeerd",
    "evenwichtige compositie",
    "piękne zdjęcie",
    "dobrze skomponowane",
    "vacker bild",
    "välkomponerad",
    // nb, da, fi, cs, tr
    "vakkert bilde",
    "flott bilde",
    "godt komponert",
    "balansert komposisjon",
    "smukt billede",
    "flot billede",
    "godt komponeret",
    "balanceret komposition",
    "kaunis kuva",
    "hieno kuva",
    "hyvin sommiteltu",
    "tasapainoinen sommittelu",
    "krásná fotka",
    "krásný snímek",
    "dobře komponovan",
    "vyvážená kompozice",
    "güzel fotoğraf",
    "harika bir kare",
    "iyi kompoze",
    "dengeli kompozisyon",
    // ru, uk
    "красивое фото",
    "красивый снимок",
    "отличный кадр",
    "сбалансированная композиция",
    "гармоничн",
    "гарне фото",
    "чудове фото",
    "збалансована композиція",
    "гармонійн",
    // zh, zh-Hant, ja, ko
    "好照片",
    "漂亮的照片",
    "构图平衡",
    "构图均衡",
    "構圖平衡",
    "構圖均衡",
    "和谐",
    "和諧",
    "美しい写真",
    "素晴らしい",
    "バランスの良い構図",
    "아름다운 사진",
    "멋진 사진",
    "균형 잡힌 구도",
];

/// What the rules forbid to mention (the engine and its numbers). Latin
/// words count whole only ("artifacts" is no "facts").
const ENGINE_WORDS: &[&str] = &[
    "facts",
    "moteur de tri",
    "sorting engine",
    "the engine",
    "le moteur",
    "score",
    "scores",
    "%",
    "分数",
    "分數",
    "スコア",
    "점수",
];

/// English words that give English text away in another language.
const ENGLISH_MARKERS: &[&str] = &[" the ", " and ", " with ", " is ", " are ", " of the ", " in the "];

/// Sentence ends, Chinese and Japanese ones included.
const ENDS: [char; 7] = ['.', '!', '?', '…', '。', '！', '？'];

/// `text` mentions `word`: as a whole word when it starts or ends with a
/// Latin letter or digit (the other scripts, and `%`, anywhere).
fn mentions(text: &str, word: &str) -> bool {
    let bounded_start = word.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
    let bounded_end = word.chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric());
    text.match_indices(word).any(|(i, _)| {
        let glued_before = bounded_start && text[..i].chars().next_back().is_some_and(char::is_alphanumeric);
        let glued_after = bounded_end && text[i + word.len()..].chars().next().is_some_and(char::is_alphanumeric);
        !glued_before && !glued_after
    })
}

fn normalise(s: &str) -> String {
    s.trim().trim_end_matches(['.', '!', '…', '。', '！']).trim().to_lowercase()
}

/// The scripts a language writes in, besides the Latin one (brand names,
/// RAW, JPEG…), which every language may use.
#[derive(Clone, Copy, PartialEq)]
enum Script {
    Latin,
    Cyrillic,
    Han,
    Kana,
    Hangul,
}

fn script(c: char) -> Option<Script> {
    Some(match c as u32 {
        0x0041..=0x024F   // Latin, Latin-1, Latin Extended A/B (é, ł, å…)
        | 0x1E00..=0x1EFF // Latin Extended Additional
        | 0xFF21..=0xFF3A // full-width Latin, in Chinese and Japanese text
        | 0xFF41..=0xFF5A => Script::Latin,
        0x0400..=0x052F => Script::Cyrillic,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x3005..=0x3007 => Script::Han,
        0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => Script::Kana,
        0xAC00..=0xD7AF | 0x1100..=0x11FF | 0x3130..=0x318F => Script::Hangul,
        _ => return None,
    })
}

/// The scripts of an app language, other than the Latin one.
fn native(language: &str) -> &'static [Script] {
    match language {
        "ru" | "uk" => &[Script::Cyrillic],
        "zh" | "zh-Hant" => &[Script::Han],
        "ja" => &[Script::Han, Script::Kana],
        "ko" => &[Script::Hangul],
        _ => &[],
    }
}

/// Modifier letters of no script: Ukrainian's apostrophe (ʼ, U+02BC) and
/// its neighbours (ʹ ʺ ʻ ʽ ʾ ʿ), which any language may write.
fn neutral(c: char) -> bool {
    matches!(c as u32, 0x02B9..=0x02BF)
}

/// A letter of a script `language` does not write in (the model sometimes
/// slips a Chinese character into a French or a Korean sentence).
fn foreign_script(s: &str, language: &str) -> bool {
    s.chars().any(|c| {
        c.is_alphabetic()
            && !neutral(c)
            && match script(c) {
                Some(Script::Latin) => false,
                Some(sc) => !native(language).contains(&sc),
                None => true,
            }
    })
}

/// Characters only Simplified Chinese writes, and their Traditional forms:
/// one of them gives the other script away.
const SIMPLIFIED_ONLY: &str = "这们为个说时发对会过还没样让见从机实关点头动线图构体颜边现脸张处带调";
const TRADITIONAL_ONLY: &str = "這們為個說時發對會過還沒樣讓見從機實關點頭動線圖構體顏邊現臉張處帶調";

/// The other Chinese script, in a Chinese answer.
fn other_chinese(s: &str, language: &str) -> bool {
    let other = match language {
        "zh" => TRADITIONAL_ONLY,
        "zh-Hant" => SIMPLIFIED_ONLY,
        _ => return false,
    };
    s.chars().any(|c| other.contains(c))
}

/// Chinese and Japanese end a sentence with a full stop of their own.
fn full_stop(language: &str) -> char {
    match language {
        "zh" | "zh-Hant" | "ja" => '。',
        _ => '.',
    }
}

/// One sentence, tidied; `None` when it says nothing worth showing.
fn tidy(item: &str, strength: bool, language: &str) -> Option<String> {
    let mut s: String = item.split_whitespace().collect::<Vec<_>>().join(" ");
    s = s.trim_start_matches(['-', '•', '*', ' ']).trim().to_string();
    let lower = normalise(&s);
    // A Chinese or Japanese character says as much as a few letters.
    let dense = lower.chars().any(|c| matches!(script(c), Some(Script::Han | Script::Kana)));
    if lower.chars().count() < if dense { 3 } else { 4 } || PLACEHOLDERS.contains(&lower.as_str()) {
        return None;
    }
    if ENGINE_WORDS.iter().any(|w| mentions(&lower, w)) {
        return None;
    }
    if strength && VAGUE.iter().any(|w| lower.contains(w)) {
        return None;
    }
    let mut chars = s.chars();
    let first = chars.next()?;
    s = match (first, language) {
        // Turkish keeps the dot of i in capitals.
        ('i', "tr") => std::iter::once('İ').chain(chars).collect(),
        _ => first.to_uppercase().chain(chars).collect(),
    };
    if !s.ends_with(ENDS) {
        s.push(full_stop(language));
    }
    Some(s)
}

fn tidy_list(items: Vec<String>, strength: bool, language: &str, foreign: &mut bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if foreign_script(&item, language) {
            *foreign = true;
            continue;
        }
        if let Some(s) = tidy(&item, strength, language) {
            if !out.iter().any(|o| o.to_lowercase() == s.to_lowercase()) {
                out.push(s);
            }
        }
        if out.len() == 2 {
            break;
        }
    }
    out
}

/// Read the model's answer for a photo of verdict `verdict`, written in
/// `language` (an app language code).
pub(crate) fn clean(text: &str, verdict: Verdict, language: &str) -> Result<Cleaned, String> {
    let raw: Raw =
        serde_json::from_str(text.trim()).map_err(|e| format!("the answer is not the expected JSON: {e}"))?;
    let mut foreign = false;
    let advice = Advice {
        strengths: tidy_list(raw.strengths, true, language, &mut foreign),
        issues: tidy_list(raw.issues, false, language, &mut foreign),
    };
    let items = || advice.strengths.iter().chain(&advice.issues);
    // In a language of another script, an answer all in Latin letters is in
    // another language.
    let scripts = native(language);
    let unwritten = !scripts.is_empty()
        && items().next().is_some()
        && !items().any(|t| t.chars().any(|c| script(c).is_some_and(|s| scripts.contains(&s))));
    let mixed = items().any(|t| other_chinese(t, language));
    let all = format!(
        " {} ",
        advice.strengths.iter().chain(&advice.issues).cloned().collect::<Vec<_>>().join(" ").to_lowercase()
    );
    let english = language != "en" && ENGLISH_MARKERS.iter().filter(|w| all.contains(*w)).count() >= 2;
    let retry = if foreign {
        Some("another script")
    } else if mixed {
        Some("the other Chinese script")
    } else if unwritten {
        Some("not written in the app's language")
    } else if english {
        Some("written in English")
    } else if verdict != Verdict::Keep && advice.issues.is_empty() {
        Some("no issue on a photo to review or rejected")
    } else {
        None
    };
    Ok(Cleaned { advice, retry })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_are_tidied_and_empty_ones_dropped() {
        let text = r#"{"strengths":["la petite fille sourit au centre","Belle photo, composition équilibrée.","null"],
                       "issues":["  le ciel est brûlé en haut   à droite ","rien à signaler","le score est bas"]}"#;
        let c = clean(text, Verdict::Keep, "fr").unwrap();
        assert_eq!(c.advice.strengths, ["La petite fille sourit au centre."]);
        assert_eq!(c.advice.issues, ["Le ciel est brûlé en haut à droite."]);
        assert_eq!(c.retry, None);
    }

    #[test]
    fn a_rejected_photo_without_issue_or_a_foreign_script_is_asked_again() {
        let c = clean(r#"{"strengths":["Le regard du père."],"issues":[]}"#, Verdict::Reject, "fr").unwrap();
        assert!(c.retry.is_some());
        let c = clean(r#"{"strengths":["Le visage imp击 est net."],"issues":["Trop sombre."]}"#, Verdict::Keep, "fr")
            .unwrap();
        assert_eq!(c.retry, Some("another script"));
        assert!(c.advice.strengths.is_empty());
        let c = clean(
            r#"{"strengths":["The light on the face is soft and the background is clean."],"issues":[]}"#,
            Verdict::Keep,
            "fr",
        )
        .unwrap();
        assert_eq!(c.retry, Some("written in English"));
        let c = clean(r#"{"strengths":["Łódź, światło jest miękkie."],"issues":[]}"#, Verdict::Keep, "pl").unwrap();
        assert_eq!(c.retry, None);
    }

    #[test]
    fn every_script_is_read_in_its_language() {
        let keep = |text: &str, language: &str| clean(text, Verdict::Keep, language).unwrap();
        // Chinese, Japanese: their own full stop, short sentences kept.
        let c = keep(r#"{"strengths":["新娘在左侧微笑，光线柔和"],"issues":["背景杂乱","无"]}"#, "zh");
        assert_eq!(
            (c.advice.strengths[0].as_str(), c.advice.issues[0].as_str()),
            ("新娘在左侧微笑，光线柔和。", "背景杂乱。")
        );
        assert_eq!((c.advice.issues.len(), c.retry), (1, None));
        let c = keep(r#"{"strengths":["新娘在左側微笑，光線柔和。"],"issues":[]}"#, "zh-Hant");
        assert_eq!(c.retry, None);
        let c = keep(r#"{"strengths":["左の花嫁の笑顔が自然で、RAWの階調も豊か"],"issues":["なし"]}"#, "ja");
        assert_eq!(
            (c.advice.strengths[0].as_str(), c.advice.issues.len(), c.retry),
            ("左の花嫁の笑顔が自然で、RAWの階調も豊か。", 0, None)
        );
        let c = keep(r#"{"strengths":["왼쪽 신부의 미소가 자연스럽습니다"],"issues":[]}"#, "ko");
        assert_eq!((c.advice.strengths[0].as_str(), c.retry), ("왼쪽 신부의 미소가 자연스럽습니다.", None));
        for (text, language) in [
            (r#"{"strengths":["улыбка невесты слева, мягкий свет"],"issues":[]}"#, "ru"),
            (r#"{"strengths":["усмішка нареченої ліворуч, м’яке світло"],"issues":[]}"#, "uk"),
            // The Ukrainian apostrophe, a modifier letter (U+02BC).
            (r#"{"strengths":["Мʼяке світло падає на обличчя…"],"issues":["Пʼять облич у тіні."]}"#, "uk"),
            (r#"{"strengths":["brudens smil til venstre, mykt lys"],"issues":[]}"#, "nb"),
            (r#"{"strengths":["nevěstin úsměv vlevo, měkké světlo"],"issues":[]}"#, "cs"),
        ] {
            assert_eq!(keep(text, language).retry, None, "{language}");
        }
        let c = keep(r#"{"strengths":["Мʼяке світло падає на обличчя…"],"issues":[]}"#, "uk");
        assert_eq!(c.advice.strengths, ["Мʼяке світло падає на обличчя…"]);
        // Turkish keeps the dot of i in capitals.
        let c = keep(
            r#"{"strengths":["ışık yumuşak ve gelin solda gülümsüyor"],"issues":["iki kişinin gözü kapalı"]}"#,
            "tr",
        );
        assert_eq!(c.advice.issues, ["İki kişinin gözü kapalı."]);
        assert_eq!(c.advice.strengths, ["Işık yumuşak ve gelin solda gülümsüyor."]);

        // Another script, the other Chinese script, or no native letter at all.
        assert_eq!(
            keep(r#"{"strengths":["신부의 미소가 自然스럽습니다."],"issues":[]}"#, "ko").retry,
            Some("another script")
        );
        assert_eq!(
            keep(r#"{"strengths":["Улыбка невесты, 光线柔和."],"issues":[]}"#, "ru").retry,
            Some("another script")
        );
        assert_eq!(keep(r#"{"strengths":["Улыбка невесты слева."],"issues":[]}"#, "fr").retry, Some("another script"));
        assert_eq!(keep(r#"{"strengths":["신부의 미소."],"issues":[]}"#, "ja").retry, Some("another script"));
        assert_eq!(
            keep(r#"{"strengths":["新娘在左边微笑。"],"issues":[]}"#, "zh-Hant").retry,
            Some("the other Chinese script")
        );
        assert_eq!(
            keep(r#"{"strengths":["新娘在左邊微笑。"],"issues":[]}"#, "zh").retry,
            Some("the other Chinese script")
        );
        assert_eq!(
            keep(r#"{"strengths":["La mariée sourit à gauche."],"issues":[]}"#, "ja").retry,
            Some("not written in the app's language")
        );
        // Photo words borrowed in katakana or hangul are the language's own.
        let c = keep(r#"{"strengths":[],"issues":["右上のハイライトが飛び、シャープネスも足りません"]}"#, "ja");
        assert_eq!((c.advice.issues.len(), c.retry), (1, None));
        let c = keep(r#"{"strengths":[],"issues":["오른쪽 위 하이라이트가 날아갔습니다"]}"#, "ko");
        assert_eq!((c.advice.issues.len(), c.retry), (1, None));
        // An empty answer is no wrong language.
        assert_eq!(keep(r#"{"strengths":[],"issues":[]}"#, "zh").retry, None);
    }

    #[test]
    fn engine_words_count_whole() {
        let c = clean(
            r#"{"strengths":["The sky is clean, without compression artifacts."],
                "issues":["Les artefacts du bruit se voient dans les ombres.","The facts say it is soft.","Its scores are low."]}"#,
            Verdict::Keep,
            "en",
        )
        .unwrap();
        assert_eq!(c.advice.strengths, ["The sky is clean, without compression artifacts."]);
        assert_eq!(c.advice.issues, ["Les artefacts du bruit se voient dans les ombres."]);
        assert!(mentions("le score est bas", "score") && mentions("90% net", "%"));
        assert!(!mentions("underscored", "score") && !mentions("the engineer", "the engine"));
        assert!(mentions("分数很低", "分数"));
    }

    #[test]
    fn at_most_two_and_no_duplicate() {
        let c = clean(r#"{"strengths":["Un.","un.","Deux points.","Trois points."],"issues":[]}"#, Verdict::Keep, "fr");
        // "Un." is too short to say anything.
        assert_eq!(c.unwrap().advice.strengths, ["Deux points.", "Trois points."]);
        assert!(clean("not json", Verdict::Keep, "fr").is_err());
    }
}
