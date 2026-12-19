//! Port of src/lib/format.ts, plus the JS-compatible helpers the other modules need.
//!
//! Intl behaviour reproduced here (verified against node Intl):
//! - en-US: group "," decimal "."; vi-VN: group "." decimal ",".
//! - Rounding is half-expand applied to the shortest round-trip decimal form
//!   of the value (so 0.005 with max 2 gives 0.01, and 2.5 with max 0 gives 3).
//! - Percent multiplies by 100 on the decimal form, then rounds (0.455 gives 46%).

use std::cmp::Ordering;

use crate::i18n::Lang;

/// U+00A0, used between a number and its unit (as in the TS source).
pub const NBSP: char = '\u{a0}';

/// JS `Math.round` for finite numbers: rounds halves toward +Infinity.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// JS `Number.prototype.toString` for finite and non-finite numbers.
pub fn js_number(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if v == 0.0 {
        return "0".into();
    }
    let abs = v.abs();
    if !(1e-6..1e21).contains(&abs) {
        // JS uses exponent form outside [1e-6, 1e21) and always writes the exponent sign.
        let s = format!("{v:e}");
        return match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        };
    }
    format!("{v}")
}

/// Base letter for an accented Latin letter (lower-case input), or None.
pub fn base_letter(c: char) -> Option<char> {
    const TABLE: &[(&str, char)] = &[
        ("àáảãạăằắẳẵặâầấẩẫậäå", 'a'),
        ("èéẻẽẹêềếểễệë", 'e'),
        ("ìíỉĩịîï", 'i'),
        ("òóỏõọôồốổỗộơờớởỡợöø", 'o'),
        ("ùúủũụưừứửữựûü", 'u'),
        ("ỳýỷỹỵÿ", 'y'),
        ("đ", 'd'),
        ("çćĉċč", 'c'),
        ("ñńņň", 'n'),
        ("āăą", 'a'),
        ("ēĕėęě", 'e'),
        ("īĭį", 'i'),
        ("ōŏő", 'o'),
        ("ūŭůűų", 'u'),
        ("śŝşš", 's'),
        ("źżž", 'z'),
        ("ĝğġģ", 'g'),
        ("ĥħ", 'h'),
        ("ĺļľŀł", 'l'),
        ("ŕŗř", 'r'),
        ("ţťŧ", 't'),
    ];
    let lower = c.to_lowercase().next().unwrap_or(c);
    TABLE
        .iter()
        .find(|(set, _)| set.contains(lower))
        .map(|(_, base)| *base)
}

/// Collation class: whitespace < punctuation < digits < letters.
fn collation_class(c: char) -> u8 {
    if c.is_whitespace() {
        0
    } else if c.is_alphabetic() {
        3
    } else if c.is_numeric() {
        2
    } else {
        1
    }
}

/// Script groups in the order of the CLDR root collation, so that letters of
/// another script sort by script before code point (Georgian before Arabic,
/// Arabic before Thai, Han last). Latin and unlisted scripts are approximated.
fn script_rank(c: char) -> u32 {
    match c as u32 {
        0..=0x036F | 0x1E00..=0x1EFF => 0,
        0x0370..=0x03FF | 0x1F00..=0x1FFF => 1,
        0x0400..=0x052F => 3,
        0x10A0..=0x10FF | 0x2D00..=0x2D2F => 5,
        0x0530..=0x058F => 6,
        0x0590..=0x05FF => 7,
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => {
            8
        }
        0x0900..=0x097F => 12,
        0x0E00..=0x0E7F => 22,
        0x0E80..=0x0EFF => 23,
        0x0F00..=0x0FFF => 24,
        0x1000..=0x109F => 25,
        0x1780..=0x17FF => 26,
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF => 27,
        0x3040..=0x309F => 28,
        0x30A0..=0x30FF | 0x31F0..=0x31FF => 29,
        0x3100..=0x312F | 0x31A0..=0x31BF => 30,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0x20000..=0x2FFFF => 31,
        _ => 20,
    }
}

/// Approximation of `a.localeCompare(b, 'en')`.
///
/// Primary: base letters (diacritics folded), case-insensitive, whitespace and
/// punctuation before digits before letters. Secondary: unaccented first.
/// Tertiary: lower case first. Exact ICU tailoring is not reproduced; the
/// order matches the reference output for the catalog and fish names.
pub fn locale_compare(a: &str, b: &str) -> Ordering {
    fn keys(s: &str) -> (Vec<(u8, u32)>, Vec<bool>, Vec<bool>) {
        let mut primary = Vec::new();
        let mut accent = Vec::new();
        let mut upper = Vec::new();
        for c in s.chars() {
            let lower = c.to_lowercase().next().unwrap_or(c);
            let base = base_letter(c);
            let folded = base.unwrap_or(lower);
            let class = collation_class(folded);
            let key = if class == 3 {
                (script_rank(folded) << 21) | folded as u32
            } else {
                folded as u32
            };
            primary.push((class, key));
            accent.push(base.is_some());
            upper.push(c != lower);
        }
        (primary, accent, upper)
    }
    let (pa, aa, ua) = keys(a);
    let (pb, ab, ub) = keys(b);
    pa.cmp(&pb)
        .then_with(|| aa.cmp(&ab))
        .then_with(|| ua.cmp(&ub))
        .then_with(|| a.cmp(b))
}

fn locale_tag(lang: Lang) -> (char, char) {
    // (group separator, decimal separator)
    match lang {
        Lang::En => (',', '.'),
        Lang::Vi => ('.', ','),
    }
}

/// Shortest round-trip decimal digits of a finite, non-negative value, with the
/// decimal point after `point` digits (point may be <= 0 or > digits.len()).
fn decimal_parts(abs: f64, exp_shift: i32) -> (Vec<u8>, i32) {
    let sci = format!("{abs:e}");
    let (mantissa, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let digits: Vec<u8> = mantissa.bytes().filter(u8::is_ascii_digit).collect();
    (digits, exp + 1 + exp_shift)
}

/// Adds one unit in the last place to a digit vector. Returns true when a new leading digit was needed.
fn increment(digits: &mut Vec<u8>) -> bool {
    for d in digits.iter_mut().rev() {
        if *d == b'9' {
            *d = b'0';
        } else {
            *d += 1;
            return false;
        }
    }
    digits.insert(0, b'1');
    true
}

fn format_decimal(
    value: f64,
    lang: Lang,
    min_frac: usize,
    max_frac: usize,
    exp_shift: i32,
) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value > 0.0 {
            "∞".into()
        } else {
            "-∞".into()
        };
    }
    let (group, decimal) = locale_tag(lang);
    let (mut digits, mut point) = decimal_parts(value.abs(), exp_shift);
    if point < 0 {
        let pad = usize::try_from(-point).unwrap_or(0);
        let mut padded = vec![b'0'; pad];
        padded.append(&mut digits);
        digits = padded;
        point = 0;
    }
    let point = usize::try_from(point).unwrap_or(0);
    if digits.len() < point {
        digits.resize(point, b'0');
    }
    let mut int_len = point;
    let mut frac: Vec<u8> = digits[point..].to_vec();
    let mut int_digits: Vec<u8> = digits[..point].to_vec();
    if frac.len() > max_frac {
        let round_up = frac[max_frac] >= b'5';
        frac.truncate(max_frac);
        if round_up {
            let mut combined = int_digits.clone();
            combined.extend_from_slice(&frac);
            if increment(&mut combined) {
                int_len += 1;
            }
            int_digits = combined[..int_len].to_vec();
            frac = combined[int_len..].to_vec();
        }
    }
    while frac.len() > min_frac && frac.last() == Some(&b'0') {
        frac.pop();
    }
    while frac.len() < min_frac {
        frac.push(b'0');
    }
    // Strip leading zeros from the integer part, keep one digit.
    let first_nonzero = int_digits
        .iter()
        .position(|d| *d != b'0')
        .unwrap_or(int_digits.len());
    let int_digits = if first_nonzero == int_digits.len() {
        b"0".to_vec()
    } else {
        int_digits[first_nonzero..].to_vec()
    };

    let mut out = String::new();
    if value < 0.0 {
        out.push('-');
    }
    let n = int_digits.len();
    for (i, d) in int_digits.iter().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            out.push(group);
        }
        out.push(char::from(*d));
    }
    if !frac.is_empty() {
        out.push(decimal);
        out.extend(frac.iter().map(|d| char::from(*d)));
    }
    out
}

/// Number with between `min` and `max` fraction digits (Intl en-US or vi-VN style).
pub fn fmt_number_with(value: f64, lang: Lang, max: usize, min: usize) -> String {
    format_decimal(value, lang, min, max, 0)
}

/// Number with up to 3 fraction digits.
pub fn fmt_number(value: f64, lang: Lang) -> String {
    fmt_number_with(value, lang, 3, 0)
}

/// Value and unit separated by a no-break space, e.g. "20,42 g".
pub fn fmt_unit_with(value: f64, unit: &str, lang: Lang, max: usize, min: usize) -> String {
    format!("{}{NBSP}{unit}", fmt_number_with(value, lang, max, min))
}

/// Value and unit with up to 3 fraction digits.
pub fn fmt_unit(value: f64, unit: &str, lang: Lang) -> String {
    fmt_unit_with(value, unit, lang, 3, 0)
}

/// Percent with no decimals: 0.455 gives "46%".
pub fn fmt_percent(fraction: f64, lang: Lang) -> String {
    format!("{}%", format_decimal(fraction, lang, 0, 0, 2))
}

const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Date from an ISO "YYYY-MM-DD" string. vi: "15 tháng 11 năm 2026"; en: "November 15, 2026".
/// Input that does not parse is returned unchanged.
pub fn fmt_date(iso: &str, lang: Lang) -> String {
    let parts: Vec<Option<u32>> = iso.split('-').map(|p| p.parse::<u32>().ok()).collect();
    let (Some(Some(y)), Some(Some(m)), Some(Some(d))) = (parts.first(), parts.get(1), parts.get(2))
    else {
        return iso.to_string();
    };
    match lang {
        Lang::Vi => format!("{d} tháng {m} năm {y}"),
        Lang::En => match MONTHS_EN.get((*m as usize).wrapping_sub(1)) {
            Some(month) => format!("{month} {d}, {y}"),
            None => iso.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_compare_groups_scripts_in_collation_order() {
        let mut names = vec![
            "\u{0633}\u{0627}\u{0645}",
            "\u{10E1}\u{10DD}\u{10D8}",
            "\u{0E0A}",
            "Zebra",
            "apple",
        ];
        names.sort_by(|a, b| locale_compare(a, b));
        assert_eq!(
            names,
            vec![
                "apple",
                "Zebra",
                "\u{10E1}\u{10DD}\u{10D8}",
                "\u{0633}\u{0627}\u{0645}",
                "\u{0E0A}"
            ]
        );
        assert_eq!(locale_compare("cote", "c\u{f4}te"), Ordering::Less);
    }

    #[test]
    fn vi_grouping_and_decimal_comma() {
        assert_eq!(fmt_number(1750.0, Lang::Vi), "1.750");
        assert_eq!(fmt_number(20.42, Lang::Vi), "20,42");
        assert_eq!(fmt_number_with(1234567.125, Lang::Vi, 2, 0), "1.234.567,13");
        assert_eq!(fmt_number_with(1000.0, Lang::Vi, 2, 2), "1.000,00");
        assert_eq!(fmt_number_with(0.005, Lang::Vi, 2, 0), "0,01");
    }

    #[test]
    fn en_grouping_and_decimal_point() {
        assert_eq!(fmt_number(1750.0, Lang::En), "1,750");
        assert_eq!(fmt_number_with(2.5, Lang::En, 0, 0), "3");
        assert_eq!(fmt_number_with(0.0, Lang::En, 2, 2), "0.00");
    }

    #[test]
    fn unit_uses_no_break_space() {
        assert_eq!(fmt_unit(20.42, "g", Lang::En), "20.42\u{a0}g");
        assert_eq!(fmt_unit(20.42, "g", Lang::Vi), "20,42\u{a0}g");
    }

    #[test]
    fn percent_rounds_half_up_on_decimal_form() {
        assert_eq!(fmt_percent(0.455, Lang::En), "46%");
        assert_eq!(fmt_percent(0.455, Lang::Vi), "46%");
        assert_eq!(fmt_percent(0.0, Lang::En), "0%");
    }

    #[test]
    fn dates_match_reference_text() {
        assert_eq!(fmt_date("2026-11-15", Lang::Vi), "15 tháng 11 năm 2026");
        assert_eq!(fmt_date("2026-11-15", Lang::En), "November 15, 2026");
        assert_eq!(fmt_date("not-a-date", Lang::En), "not-a-date");
    }

    #[test]
    fn js_round_rounds_halves_up() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(44.968 * 10.0) / 10.0, 45.0);
    }

    #[test]
    fn js_number_formatting() {
        assert_eq!(js_number(100.0), "100");
        assert_eq!(js_number(0.5), "0.5");
        assert_eq!(js_number(1e21), "1e+21");
        assert_eq!(js_number(1.5e-7), "1.5e-7");
    }

    #[test]
    fn collation_matches_reference_order() {
        let mut v = vec!["đ", "Đ", "atlantic salmon", "Ab", "aB", "ab", "a b", "Ā"];
        v.sort_by(|a, b| locale_compare(a, b));
        assert_eq!(
            v,
            vec!["Ā", "a b", "ab", "aB", "Ab", "atlantic salmon", "đ", "Đ"]
        );
    }
}
