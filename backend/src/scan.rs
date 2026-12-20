//! Memo privacy scanner: finds personal details in memo text.
//! Offsets are character (Unicode scalar) offsets, so Cyrillic and Kazakh text is safe.

use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: &'static str,
    pub start: usize,
    pub end: usize,
}

struct Rule {
    kind: &'static str,
    re: Regex,
    check: Option<fn(&str) -> bool>,
}

pub fn luhn_valid(digits: &str) -> bool {
    let (mut sum, mut alt) = (0u32, false);
    for c in digits.chars().rev() {
        let Some(mut d) = c.to_digit(10) else {
            return false;
        };
        if alt {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
        alt = !alt;
    }
    !digits.is_empty() && sum % 10 == 0
}

fn is_card(s: &str) -> bool {
    let d: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    (13..=19).contains(&d.len()) && luhn_valid(&d)
}

fn rules() -> &'static [Rule] {
    static R: OnceLock<Vec<Rule>> = OnceLock::new();
    R.get_or_init(|| {
        let rule = |kind, pattern: &str| Rule { kind, re:Regex::new(pattern).unwrap(), check:None };
        vec![
            rule("INVISIBLE", r"[\p{Cf}\x00-\x08\x0b-\x1f\x7f-\x9f]+"),
            rule("EMAIL", r"[\p{L}\p{N}_.%+\-]+@[\p{L}\p{N}\-]+(?:\.[\p{L}\p{N}\-]+)+"),
            rule("CRYPTO_ADDRESS", r"(?-u:\b)(?i:(?:u1|utest1|tu1|tutest1|zu1|zutest1|zs1|ztestsapling1|tex1|textest1)[a-z0-9]{36,})(?-u:\b)|(?-u:\b)t[123m][1-9A-HJ-NP-Za-km-z]{33}(?-u:\b)"),
            // Local account shape only. Synthetic accounts need not pass an IBAN checksum.
            rule("FINANCIAL", r"(?i)(?-u:\b)kz[0-9]{2}(?:[ \x{a0}-]?[a-z0-9]{4}){4}(?-u:\b)"),
            rule("DATE_OF_BIRTH", r"(?i)\b(?:[0-3]?[0-9][./][01]?[0-9][./](?:19|20)[0-9]{2}|[0-3]?[0-9] (?:January|February|March|April|May|June|July|August|September|October|November|December) (?:19|20)[0-9]{2})\b"),
            rule("ID_NUMBER", r"(?-u:\b)(?:[0-9]{12}|[0-9]{6}[- ][0-9]{6})(?-u:\b)"),
            // Match local phones first. Never Luhn-check just a prefix of a longer run.
            rule("PHONE", r"(?:\+7|(?-u:\b)[78])[ \p{Zs}.-]?\(?[0-9]{3}\)?[ \p{Zs}.-]?[0-9]{3}[ \p{Zs}.-]?[0-9]{2}[ \p{Zs}.-]?[0-9]{2}(?-u:\b)"),
            Rule { check:Some(is_card), ..rule("FINANCIAL",r"(?-u:\b)[0-9](?:[ \x{a0}\x{202f}-]?[0-9]){12,}(?-u:\b)") },
            rule("NUMBER", r"[0-9](?:[ \p{Zs}-]?[0-9]){12,}"),
            rule("PHONE", r"(?-u:\b)[0-9]{3}\.[0-9]{3}\.[0-9]{4}(?-u:\b)"),
            rule("PHONE", r"\+?[0-9](?:[ \p{Zs}()-]{0,3}[0-9]){9,14}(?-u:\b)"),

        ]
    })
}

/// Remove matched bytes from subsequent rules while preserving original offsets.
/// This prevents a greedy numeric rule from swallowing the phone beside an ID.
pub fn scan(text: &str) -> Vec<Finding> {
    let mut remaining = text.to_owned();
    let mut hits = Vec::new();
    for rule in rules() {
        let spans: Vec<_> = rule
            .re
            .find_iter(&remaining)
            .filter(|m| rule.check.is_none_or(|check| check(m.as_str())))
            .map(|m| m.range())
            .collect();
        for span in spans {
            hits.push((span.start, span.end, rule.kind));
            remaining.replace_range(span.clone(), &"|".repeat(span.len()));
        }
    }
    hits.sort_unstable();
    // Convert byte offsets once, including non-BMP text such as emoji.
    let mut cursor = 0;
    let mut position = 0;
    hits.into_iter()
        .map(|(a, b, kind)| {
            let start = position + text[cursor..a].chars().count();
            let end = start + text[a..b].chars().count();
            position = end;
            cursor = b;
            Finding { kind, start, end }
        })
        .collect()
}

/// Use a neutral replacement that doesn't advertise what was removed.
pub fn redact(text: &str, findings: &[Finding]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut cursor = 0;
    for f in findings {
        if f.start < cursor || f.end > chars.len() || f.start >= f.end {
            continue;
        }
        out.extend(&chars[cursor..f.start]);
        if f.kind != "INVISIBLE" {
            out.push_str("[…]");
        }
        cursor = f.end;
    }
    out.extend(&chars[cursor..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const ADDR: &str =
        "ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w";
    fn kinds(t: &str) -> Vec<&'static str> {
        scan(t).iter().map(|f| f.kind).collect()
    }

    #[test]
    fn kazakhstan_phone_formats() {
        for p in [
            "+7 701 123 45 67",
            "8 (701) 123-45-67",
            "+77011234567",
            "8 701 1234567",
            "+7 (701) 123 45 67",
        ] {
            assert_eq!(kinds(&format!("call {p} now")), vec!["PHONE"], "{p}");
        }
    }
    #[test]
    fn emails() {
        assert_eq!(kinds("write to dana.k+zec@mail.ru please"), vec!["EMAIL"]);
    }
    #[test]
    fn card_needs_valid_luhn() {
        assert_eq!(kinds("card 4111 1111 1111 1111 ok"), vec!["FINANCIAL"]);
        assert!(!kinds("card 4111 1111 1111 1112 ok").contains(&"FINANCIAL"));
    }
    #[test]
    fn luhn_function() {
        assert!(luhn_valid("4111111111111111"));
        assert!(!luhn_valid("4111111111111112"));
        assert!(!luhn_valid(""));
    }
    #[test]
    fn card_is_not_also_a_phone() {
        assert_eq!(scan("4111 1111 1111 1111").len(), 1);
    }
    #[test]
    fn iin_is_exactly_twelve_digits() {
        assert_eq!(kinds("ИИН 860603100448."), vec!["ID_NUMBER"]);
        assert!(!kinds("ИИН 86060310044.").contains(&"ID_NUMBER"));
    }
    #[test]
    fn zcash_address_in_memo_is_flagged() {
        assert_eq!(
            kinds(&format!("send change to {ADDR}")),
            vec!["CRYPTO_ADDRESS"]
        );
    }
    #[test]
    fn harmless_text_is_left_alone() {
        for t in [
            "Invoice 2026-114 paid, thanks!",
            "Coffee money :) see you at 15:30 on Friday",
            "Donation for the club, 25 ZEC total this month.",
            "Order 4821 shipped",
            "Спасибо за обед!",
            "Депозит за поездку, все платят до 12 числа.",
            "2026-114 шот төленді, рақмет!",
            "",
        ] {
            assert!(scan(t).is_empty(), "false positive in: {t}");
        }
    }
    #[test]
    fn offsets_are_character_offsets_for_cyrillic() {
        let t = "Привет! Звони +7 701 123 45 67";
        let f = &scan(t)[0];
        assert_eq!(f.start, 14);
        let slice: String = t.chars().skip(f.start).take(f.end - f.start).collect();
        assert_eq!(slice, "+7 701 123 45 67");
    }
    #[test]
    fn redaction_removes_everything_found() {
        let t = "Рақмет! Хабарласу: +7 701 123 45 67, dana@mail.ru, ЖСН 860603100448";
        let r = redact(t, &scan(t));
        assert!(scan(&r).is_empty(), "left over: {r}");
        assert_eq!(r.matches("[…]").count(), 3);
        assert!(r.starts_with("Рақмет! Хабарласу: "));
    }
}
