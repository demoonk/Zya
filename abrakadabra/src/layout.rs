//! Physical-key mapping between the QWERTY and ЙЦУКЕН (Windows "Russian") layouts.
//!
//! The mapping is keyed by *physical key*, i.e. "what character does this key
//! produce in layout X" — the way a layout switcher thinks about it.
//!
//!   ЙЦУКЕН: й ц у к е н г ш щ з х ъ   (top row, q..p [ ])
//!           ф ы в а п р о л д ж э     (home row, a..l ;)
//!           ч с м б т ь ю             (bottom row, z..m)

use std::collections::HashMap;

/// Latin physical key -> Cyrillic letter produced by the Russian layout.
const QWERTY_TO_RU: [(char, char); 33] = [
    ('q', 'й'),
    ('w', 'ц'),
    ('e', 'у'),
    ('r', 'к'),
    ('t', 'е'),
    ('y', 'н'),
    ('u', 'г'),
    ('i', 'ш'),
    ('o', 'щ'),
    ('p', 'з'),
    ('a', 'ф'),
    ('s', 'ы'),
    ('d', 'в'),
    ('f', 'а'),
    ('g', 'п'),
    ('h', 'р'),
    ('j', 'о'),
    ('k', 'л'),
    ('l', 'д'),
    ('z', 'я'),
    ('x', 'ч'),
    ('c', 'с'),
    ('v', 'м'),
    ('b', 'и'),
    ('n', 'т'),
    ('m', 'ь'),
    (',', 'б'),
    ('.', 'ю'),
    (';', 'ж'),
    ('\'', 'э'),
    ('`', 'ё'),
    ('[', 'х'),
    (']', 'ъ'),
];

/// The shifted layer of the keys that carry a Cyrillic letter in the Russian
/// layout. `; , . [ ] \`` are `ж б ю х ъ ё` without Shift, and `: < > { } ~`
/// with it — so the capitals `Ж Б Ю Х Ъ Ё` live on those symbols. The generic
/// case-pairing loop above cannot create these pairs: the "latin" side of the
/// key is punctuation, not an ASCII letter.
const SHIFTED_QWERTY_TO_RU: [(char, char); 6] = [
    (':', 'Ж'),
    ('<', 'Б'),
    ('>', 'Ю'),
    ('{', 'Х'),
    ('}', 'Ъ'),
    ('~', 'Ё'),
];

/// The shifted digit row. On the same physical key Shift produces a different
/// symbol in the two layouts: `Shift+4` is `;` in Russian and `$` in English.
/// Only five keys differ — `!` `%` `*` `(` `)` sit on the same symbols in both,
/// and the shifted quote key (`"`/`Э`) is already in `mapping()`.
///
/// These pairs cannot go into `mapping()`: the character `;` also lives on the
/// key that carries `ж`, so mirroring it by character would eat ordinary
/// Russian punctuation. Break uses this table only for a token that has no
/// letters at all.
const DIGIT_ROW: [(char, char); 5] = [
    ('"', '@'), // key 2
    ('№', '#'), // key 3
    (';', '$'), // key 4
    (':', '^'), // key 6
    ('?', '&'), // key 7
];

/// The symbol the same key would have produced in the other layout, or `None`
/// when this character cannot come from the layout the user is typing in.
pub fn digit_row_mirror(c: char, russian: bool) -> Option<char> {
    DIGIT_ROW.iter().find_map(|&(ru, en)| {
        if russian {
            (c == ru).then_some(en)
        } else {
            (c == en).then_some(ru)
        }
    })
}

/// The character the key that types `english_symbol` gives in the Russian
/// layout (`$` -> `;`), or `None` for keys that match in both layouts.
pub fn ru_glyph_of(english_symbol: char) -> Option<char> {
    digit_row_mirror(english_symbol, false)
}

/// Flip every digit-row symbol of a letter-free token to the other layout.
pub fn mirror_symbols(token: &str, boundary: Option<char>, russian: bool) -> Option<(String, Option<char>)> {
    if token.chars().any(|c| c.is_alphabetic()) {
        return None;
    }
    let flipped: String = token
        .chars()
        .map(|c| digit_row_mirror(c, russian).unwrap_or(c))
        .collect();
    let flipped_boundary = boundary.map(|b| digit_row_mirror(b, russian).unwrap_or(b));
    if flipped == token && flipped_boundary == boundary {
        return None;
    }
    Some((flipped, flipped_boundary))
}

fn mapping() -> &'static HashMap<char, char> {
    static MAP: std::sync::OnceLock<HashMap<char, char>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for (latin, cyr) in QWERTY_TO_RU {
            m.insert(latin, cyr);
            m.insert(cyr, latin);
            if latin.is_ascii_alphabetic() {
                m.insert(
                    latin.to_ascii_uppercase(),
                    cyr.to_uppercase().next().unwrap(),
                );
                m.insert(
                    cyr.to_uppercase().next().unwrap(),
                    latin.to_ascii_uppercase(),
                );
            }
        }
        // Shifted punctuation keys: `;`/`:` both carry ж/Ж, `,`/`<` carry
        // б/Б, and so on. Both directions, so a capital Ё/Ж/Б/Ю/Х/Ъ written in
        // the Russian layout maps back to `~ : < > { }` in the English one.
        for (shifted, cyr) in SHIFTED_QWERTY_TO_RU {
            m.insert(shifted, cyr);
            m.insert(cyr, shifted);
        }
        // Shifted quote key: the same physical quote produces " in the English
        // layout and Э in the Russian layout.
        m.insert('"', 'Э');
        m.insert('Э', '"');

        m
    })
}

/// Convert one character as if the same physical key had been pressed in the
/// other layout. Returns `None` for keys that are identical in both layouts.
pub fn map_key(c: char) -> Option<char> {
    mapping().get(&c).copied()
}

pub fn map_word(s: &str) -> String {
    s.chars().map(|c| map_key(c).unwrap_or(c)).collect()
}

pub fn is_cyrillic(c: char) -> bool {
    // «Ё»/«ё» (U+0401/U+0451) sit just outside А..я, so they need their own arm.
    matches!(c, 'А'..='я' | 'Ё' | 'ё')
}

pub fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Cyrillic,
    Latin,
}

pub fn script_of(s: &str) -> Option<Script> {
    let (mut cyr, mut lat) = (false, false);
    for c in s.chars() {
        if is_cyrillic(c) {
            cyr = true;
        } else if is_latin(c) {
            lat = true;
        }
    }
    match (cyr, lat) {
        (true, false) => Some(Script::Cyrillic),
        (false, true) => Some(Script::Latin),
        _ => None,
    }
}

/// Keys that produce a letter in one layout and punctuation in the other
/// (`, . ; ' [ ] \`` and their shifted `: < > { } ~` vs `б ю ж э х ъ ё`). The
/// switcher keeps them in the word buffer until the real boundary arrives.
pub fn is_ambiguous(c: char) -> bool {
    match_key_letter(c)
}

/// Characters that close the pending word buffer, just like a space.
/// These are the punctuation/word-end keys the user asked for: `? & / ^`.
/// `б`/`ю` only close the buffer when they cannot be a letter of the word.
pub fn is_boundary_trigger(c: char) -> bool {
    matches!(c, '?' | '&' | '/' | '^')
}

/// What one press of the manual switch (Break) should do to the last token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualMove {
    /// The text that is in the document now.
    pub from: String,
    /// The text to write in its place.
    pub to: String,
    /// The separator that closed the token, re-injected after the rewrite.
    pub boundary: Option<char>,
    /// Whether the keyboard should be in the Russian layout afterwards.
    pub russian_after: bool,
    /// The cycle record the next press reads. `None` would end the cycle.
    pub undo: Option<ManualCycle>,
    pub why: &'static str,
}

/// Which press of the three-press Break cycle just happened. The cycle runs
/// smart mirror -> plain mirror -> give the text back -> smart mirror -> ...
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleStep {
    /// The screen shows the smart mirror; the next press makes the plain mirror.
    Smart,
    /// The screen shows the original text; the next press makes the smart mirror.
    Original,
    /// The screen shows the plain mirror; the next press gives the text back.
    Full,
}

/// The record the Break cycle reads: the text the user typed (`original`), what
/// the smart press produced (`smart`), the boundary and the layout of each
/// state, and the step that just happened. The full mirror is not stored — it
/// is `map_word(original)`, computed on the press that needs it.
///
/// The record only bridges *consecutive* Break presses: the moment the user
/// types another key, the tracking code drops it, so a later token that merely
/// repeats the old text gets a fresh press instead of a stale cycle step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualCycle {
    /// The text the "give it back" press restores (the user's own input).
    pub original: String,
    /// What the smart press produced.
    pub smart: String,
    /// The separator that closes the token; the same one every press re-injects.
    pub boundary: Option<char>,
    /// Layout before the first press.
    pub russian_before: bool,
    /// Layout the smart press sets.
    pub russian_smart: bool,
    /// The press that just happened; the next one is the following step.
    pub step: CycleStep,
}

/// The last letter of a Cyrillic token sits on a punctuation key: `,`->`б`,
/// `.`->`ю`, `;`->`ж`. Returns the stem and the signs it stands for, shortest
/// run first, so "фактбю" is tried as "фактб." before "факт,.".
pub fn punctuation_tail(token: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = token.chars().collect();
    let punct = |c: char| -> Option<char> {
        match c {
            'ю' => Some('.'),
            'Ю' => Some('.'),
            'б' => Some(','),
            'Б' => Some(','),
            'ж' => Some(';'),
            'Ж' => Some(':'),
            _ => None,
        }
    };
    if !chars.iter().any(|c| is_cyrillic(*c)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for k in 1..=3 {
        if chars.len() <= k {
            break;
        }
        let tail: Vec<char> = chars[chars.len() - k..].to_vec();
        if tail.iter().any(|&c| punct(c).is_none()) {
            break;
        }
        let stem: String = chars[..chars.len() - k].iter().collect();
        if !stem.chars().any(|c| c.is_alphanumeric()) {
            continue;
        }
        if stem
            .chars()
            .any(|c| !c.is_alphanumeric() && c != '-' && c != '\'' && c != '.' && c != ',')
        {
            continue;
        }
        let signs: String = tail.iter().map(|&c| punct(c).unwrap()).collect();
        out.push((stem, signs));
    }
    out
}

/// Mirror only the letters of a token. A sign that is already punctuation stays
/// a sign: "vtyztncz:" is "меняется:", not "меняетсяЖ".
///
/// L-46: the rule is about the space after the sign. `,` `.` `;` `:` carry
/// `б` `ю` `ж` `Ж` on the Russian keys, so a sign glued to a letter on its right
/// was that letter all along: "ghjljk;b" is "продолжи", not "продол;и". A sign
/// with a space, a digit or nothing after it is real punctuation.
pub fn mirror_token(token: &str) -> String {
    let chars: Vec<char> = token.chars().collect();
    // A mixed token ("Hello,мир") has no unambiguous layout, so its signs stay.
    let single_script = script_of(token).is_some();
    // L-50: a run of sign keys is read as a whole. The old rule looked at the
    // single character on the right, so in ";;e" the first `;` saw another `;`
    // and stayed a sign, and ";e;;e" ("жужжу" typed with the layout still
    // English) mirrored to "жу;жу". Now the whole run becomes letters when the
    // first character after it is a Latin letter: ";;e" -> "жже", ";e;;e" ->
    // "жужжу". A run at the end of the token, or one followed by a digit or a
    // space, is real punctuation, as before.
    let sign = |c: char| matches!(c, ',' | '.' | ';' | ':');
    let mut out = String::with_capacity(token.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_alphabetic() {
            out.push(map_key(c).unwrap_or(c));
            i += 1;
            continue;
        }
        // Only the keys that really carry a letter in Russian: `, . ; :`.
        // Brackets and quotes stay signs.
        if sign(c) && single_script {
            let mut j = i;
            while j < chars.len() && sign(chars[j]) {
                j += 1;
            }
            let letters = chars.get(j).is_some_and(|n| is_latin(*n));
            for &k in &chars[i..j] {
                out.push(if letters { map_key(k).unwrap_or(k) } else { k });
            }
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Break is a three-press cycle on the same token. The first press mirrors it
/// the smart way; the second gives the text back verbatim; the third mirrors the
/// whole input the dumb way — every character through the layout, signs and all
/// (`,` -> `б`, `.` -> `ю`, `;` -> `ж`). The fourth press starts the cycle again
/// with the smart mirror. Mirroring it again is the dangerous part: a token the
/// automatic layer has already half-corrected ("факт,." -> "фактб;") loses or
/// gains a character on every pass, so the "give it back" press takes the text
/// from the record, not from the engine.
///
/// L-45: `auto` is the last token the automatic layer rewrote, as
/// (text the user actually typed, text after the fix, boundary, layout before).
/// When Break is pressed on such a token, the text the "give it back" press
/// hands out is the original input, not the corrected form the automatic layer
/// produced.
pub fn plan_manual_move(
    word: &str,
    closed: Option<(String, Option<char>)>,
    manual: &Option<ManualCycle>,
    auto: &Option<(String, String, Option<char>, bool)>,
    russian: bool,
    smart: bool,
    believable: &dyn Fn(&str) -> bool,
    ending_is_letter: &dyn Fn(&str) -> bool,
) -> Option<ManualMove> {
    let (token, boundary) = if !word.is_empty() {
        (word.to_string(), None)
    } else if let Some((t, b)) = closed {
        (t, b)
    } else {
        return None;
    };

    // L-55: a single character is mirrored the plain way and the smart Break
    // cycle is switched off for it. One symbol has no "only the last key was
    // wrong" reading and no typed text to give back, so every press simply
    // mirrors the character again — it always changes. The selection gesture
    // mirrors a selected single character the same way, so a one-letter
    // selection and a one-letter token behave identically.
    if token.chars().count() == 1 && token.chars().any(|c| c.is_alphabetic()) {
        let mirrored = mirror_token(&token);
        if mirrored != token {
            let russian_after = mirrored.chars().any(is_cyrillic);
            return Some(ManualMove {
                // No cycle record: smart Break is off for a single character.
                undo: None,
                from: token,
                to: mirrored,
                boundary,
                russian_after,
                why: "вручную: зеркало одного символа",
            });
        }
        return None;
    }

    // "Умная отмена" on: the presses cycle smart -> plain mirror -> original
    // -> ..., reading the recorded text back verbatim. With it off the token
    // is mirrored again, which is its own inverse in the classic scheme.
    if smart {
        if let Some(c) = manual.clone() {
            if let Some(mv) = cycle_move(c, &token, boundary) {
                return Some(mv);
            }
        }
    }

    // Two readings of the same token. The classic one: the whole token was
    // typed with the layout still in the other language. The smart one: only the
    // last key was wrong — `,` `.` `;` were pressed while the layout was Russian
    // and came out as `б` `ю` `ж`.
    let mirrored = mirror_token(&token);
    let mirror_ok = mirrored != token && believable(&mirrored);
    // What the "give it back" press has to hand out. Normally the token as it
    // stands; when the automatic layer changed it a moment ago, the user's own
    // input — but only if that input was a real word. "Китаю" -> "Кита." is a
    // mistake worth undoing; "фактбю" -> "факт,." was a correct fix, and giving
    // back the typed garbage would only re-import the typo. The same holds for
    // "моделированиию" -> "моделировании.": the eaten `ю` is the dot key, not an
    // ending, so the second press stays the classic mirror. If the automatic fix
    // was itself just a mirror, the original and the mirror are the same text,
    // and the classic toggle is the better answer.
    let (before, russian_before) = match auto {
        Some((original, corrected, b, was_russian))
            if *corrected == token && *b == boundary && *original != token
                && *original != mirrored
                && believable(original)
                && ending_is_letter(original) =>
        {
            (original.clone(), *was_russian)
        }
        _ => (token.clone(), russian),
    };

    // L-49: the digit row. `Shift+4` types `;` in the Russian layout and `$` in
    // the English one, and the same is true for `?`/`&`, `"`/`@`, `:`/`^`,
    // `№`/`#`. A token without letters has nothing else to mirror, so Break
    // flips those symbols to the other layout. Ordinary sentence punctuation
    // always sits in a token that has letters, and is left alone.
    if let Some((flipped, flipped_boundary)) = mirror_symbols(&token, boundary, russian) {
        return Some(ManualMove {
            // The undo record carries the boundary as it will be on screen after
            // the flip, so the next press can match the token it recorded.
            undo: Some(ManualCycle {
                original: before.clone(),
                smart: flipped.clone(),
                boundary: flipped_boundary,
                russian_before,
                russian_smart: !russian,
                step: CycleStep::Smart,
            }),
            from: token,
            to: flipped,
            boundary: flipped_boundary,
            russian_after: !russian,
            why: "вручную: знаки цифрового ряда",
        });
    }

    if smart && !mirror_ok && !ending_is_letter(&token) {
        // Longest run first: in "фактбю" the tail is `,.` (the user pressed the
        // comma and the dot), not just the last `ю`. Trying the shortest run first
        // would leave the `б` in the word and produce "фактб.".
        for (stem, signs) in punctuation_tail(&token).into_iter().rev() {
            if believable(&stem) {
                let to = format!("{stem}{signs}");
                return Some(ManualMove {
                    undo: Some(ManualCycle {
                        original: before.clone(),
                        smart: to.clone(),
                        boundary,
                        russian_before,
                        russian_smart: true,
                        step: CycleStep::Smart,
                    }),
                    from: token,
                    to,
                    boundary,
                    russian_after: true,
                    why: "вручную: буквы на месте знаков препинания",
                });
            }
        }
    }

    if mirrored != token {
        let russian_after = mirrored.chars().any(is_cyrillic);
        return Some(ManualMove {
            undo: Some(ManualCycle {
                original: before.clone(),
                smart: mirrored.clone(),
                boundary,
                russian_before,
                russian_smart: russian_after,
                step: CycleStep::Smart,
            }),
            from: token,
            to: mirrored,
            boundary,
            russian_after,
            why: "вручную: смена раскладки последнего слова",
        });
    }

    // L-51: the smart mirror found nothing to change, but the dumb one would
    // (":" -> "Ж", "$" -> ";" and the like). Arm the cycle anyway: the first
    // press leaves the text exactly as it is (the smart state is the input
    // itself), the second converts the whole token character by character and
    // the third gives the input back. Without this the cycle would never start
    // on a token the smart press cannot touch.
    if smart {
        let full = map_word(&token);
        if full != token {
            return Some(ManualMove {
                from: token.clone(),
                to: token.clone(),
                boundary,
                russian_after: russian,
                undo: Some(ManualCycle {
                    original: token.clone(),
                    smart: token,
                    boundary,
                    russian_before: russian,
                    russian_smart: russian,
                    step: CycleStep::Smart,
                }),
                why: "вручную: подготовка цикла Break",
            });
        }
    }
    None
}

/// One step of the three-press Break cycle, or `None` when the token on screen
/// is not the one the record describes (the user typed on, moved, or the cycle
/// does not apply). The plain mirror is `map_word(original)` — every character
/// through the layout, signs included: `,` -> `б`, `.` -> `ю`, `;` -> `ж`.
/// The order is smart -> plain -> original: the second press shows what the
/// dumb mirror makes of the typed text, the third hands the typed text back.
fn cycle_move(c: ManualCycle, token: &str, boundary: Option<char>) -> Option<ManualMove> {
    if boundary != c.boundary {
        return None;
    }
    let full = map_word(&c.original);
    match c.step {
        // The screen shows the smart mirror: apply the plain mirror to the
        // typed text.
        CycleStep::Smart if token == c.smart && full != c.smart && full != c.original => {
            Some(ManualMove {
                from: c.smart.clone(),
                to: full.clone(),
                boundary: c.boundary,
                russian_after: full.chars().any(is_cyrillic),
                undo: Some(ManualCycle {
                    step: CycleStep::Full,
                    ..c
                }),
                why: "вручную: второй Break — обычное зеркало ввода",
            })
        }
        // The plain mirror is the same text as the smart one (or as the typed
        // text), so there is nothing new to show: give the typed text back
        // instead of spending a dead press.
        CycleStep::Smart if token == c.smart => Some(ManualMove {
            from: c.smart.clone(),
            to: c.original.clone(),
            boundary: c.boundary,
            russian_after: c.russian_before,
            undo: Some(ManualCycle {
                step: CycleStep::Original,
                ..c
            }),
            why: "вручную: второй Break — возврат последнего слова",
        }),
        // The screen shows the plain mirror: give the typed text back.
        CycleStep::Full if token == full => Some(ManualMove {
            from: full,
            to: c.original.clone(),
            boundary: c.boundary,
            russian_after: c.russian_before,
            undo: Some(ManualCycle {
                step: CycleStep::Original,
                ..c
            }),
            why: "вручную: третий Break — возврат последнего слова",
        }),
        // The screen shows the original: smart mirror again, the cycle starts
        // over.
        CycleStep::Original if token == c.original && c.smart != c.original => Some(ManualMove {
            from: c.original.clone(),
            to: c.smart.clone(),
            boundary: c.boundary,
            russian_after: c.russian_smart,
            undo: Some(ManualCycle {
                step: CycleStep::Smart,
                ..c
            }),
            why: "вручную: умное зеркало по кругу",
        }),
        // The smart mirror is the typed text itself (the L-51 arming press), so
        // the smart state does not exist: go straight to the plain mirror
        // instead of spending a dead press.
        CycleStep::Original if token == c.original && full != c.original => Some(ManualMove {
            from: c.original.clone(),
            to: full.clone(),
            boundary: c.boundary,
            russian_after: full.chars().any(is_cyrillic),
            undo: Some(ManualCycle {
                step: CycleStep::Full,
                ..c
            }),
            why: "вручную: обычное зеркало по кругу",
        }),
        _ => None,
    }
}

/// `б` and `ю` live on the `,` and `.` keys: after a Latin word they close it.
pub fn is_latin_boundary_letter(c: char) -> bool {
    matches!(c, 'б' | 'ю' | 'Б' | 'Ю')
}

fn match_key_letter(c: char) -> bool {
    map_key(c).is_some_and(|m| m.is_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A miniature dictionary for the Break tests: enough to tell a real stem
    /// from a mirror of gibberish.
    fn believable(s: &str) -> bool {
        let letters: String = s
            .chars()
            .filter(|c| c.is_alphabetic())
            .map(|c| c.to_lowercase().next().unwrap_or(c))
            .collect();
        const WORDS: [&str; 11] = [
            "привет", "мир", "факт", "да", "по", "iface", "коронавируса", "колю", "gps", "it",
            "китаю",
        ];
        WORDS.contains(&letters.as_str())
    }

    /// L-45 stand-in for the frequency check: here `ю` closes a real ending only
    /// for the words this miniature dictionary carries.
    fn ending_is_letter(s: &str) -> bool {
        believable(s) && s.ends_with('ю')
    }

    #[test]
    fn hello_is_ruddsh() {
        assert_eq!(map_word("hello"), "руддщ");
        assert_eq!(map_word("руддщ"), "hello");
        assert_eq!(map_word("More"), "Ьщку");
    }

    #[test]
    fn yo_key_is_the_backtick() {
        assert_eq!(map_key('`'), Some('ё'));
        assert_eq!(map_key('ё'), Some('`'));
        assert!(
            is_cyrillic('ё'),
            "ё={} я={} ё-range={}",
            is_cyrillic('ё'),
            is_cyrillic('я'),
            'Ё' <= 'ё' && 'ё' <= 'ё'
        );
    }

    /// L-07: the shifted layer of `, . ; [ ] \`` carries the capitals Б Ю Ж Х
    /// Ё Ъ, so `~ : < > { }` must map in both directions.
    #[test]
    fn shifted_keys_map_to_their_capitals_both_ways() {
        for (latin, cyr) in [
            ('~', 'Ё'),
            (':', 'Ж'),
            ('<', 'Б'),
            ('>', 'Ю'),
            ('{', 'Х'),
            ('}', 'Ъ'),
        ] {
            assert_eq!(map_key(latin), Some(cyr), "{latin} should map to {cyr}");
            assert_eq!(map_key(cyr), Some(latin), "{cyr} should map back to {latin}");
            assert!(is_ambiguous(latin), "{latin} is an ambiguous key");
        }
        // The unshifted keys keep their lowercase letters.
        for (latin, cyr) in [('`', 'ё'), (',', 'б'), ('.', 'ю'), (';', 'ж'), ('[', 'х'), (']', 'ъ')] {
            assert_eq!(map_key(latin), Some(cyr), "{latin} -> {cyr}");
            assert_eq!(map_key(cyr), Some(latin), "{cyr} -> {latin}");
        }
    }

    #[test]
    fn capitalized_words_on_punctuation_keys_round_trip() {
        for (latin, cyr) in [
            ("~krf", "Ёлка"),
            (":er", "Жук"),
            ("<tlf", "Беда"),
            (">kf", "Юла"),
            ("{kt,", "Хлеб"),
            ("}tplf", "Ъезда"),
        ] {
            assert_eq!(map_word(latin), cyr, "{latin}");
            assert_eq!(map_word(cyr), latin, "{cyr}");
        }
        // A whole phrase made of keys that are punctuation in the other layout.
        assert_eq!(map_word(":er ~krf"), "Жук Ёлка");
        assert_eq!(map_word("Жук Ёлка"), ":er ~krf");
    }

    /// L-46: a sign with a letter glued to its right was the Russian key under it.
    #[test]
    fn a_sign_inside_a_latin_word_mirrors_as_a_letter() {
        assert_eq!(mirror_token("ghjljk;b"), "продолжи");
        assert_eq!(mirror_token("lf;t"), "даже");
        // A sign closed by the boundary keeps its face.
        assert_eq!(mirror_token("vtyztncz:"), "меняется:");
        assert_eq!(mirror_token("ghjljk;"), "продол;");
        // Mixed scripts have no single layout to read the sign from.
        assert_eq!(mirror_token("Hello.мир"), "Руддщ.vbh");
        // In a Russian word a comma between letters is a comma.
        assert_eq!(mirror_token("факт,но"), "afrn,yj");
        // A digit after the sign means a number, not a letter.
        assert_eq!(mirror_token("10.5"), "10.5");
    }

    /// L-50: a run of sign keys is read as a whole. The old rule looked at the
    // single character on the right, so in ";e;;e" the middle `;` saw another
    // `;` and stayed a sign, and "жужжу" typed with the layout still English
    // mirrored to "жу;жу". Now the whole run becomes letters when the first
    // character after it is a Latin letter.
    #[test]
    fn a_run_of_sign_keys_is_read_as_a_whole() {
        assert_eq!(mirror_token(";e;;e"), "жужжу");
        assert_eq!(mirror_token("e;;e"), "ужжу");
        assert_eq!(mirror_token(";;e"), "жжу");
        assert_eq!(mirror_token("ghjljk;;b"), "продолжжи");
        // A run at the end of the token is real punctuation, as before.
        assert_eq!(mirror_token("abc;;"), "фис;;");
        assert_eq!(mirror_token("abc;;1"), "фис;;1");
        // A run of different signs between letters mirrors key by key.
        assert_eq!(mirror_token("lf;t,v"), "дажебм");
    }

    /// L-50 through Break: the token ";e;;e" ("жужжу" typed with the layout
    // still English) must come out as the whole word, and the second press
    /// gives the typed text back.
    #[test]
    fn break_mirrors_a_sign_run_to_the_other_layout() {
        let first = plan_manual_move(
            ";e;;e",
            None,
            &None,
            &None,
            false,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("Break mirrors the sign run");
        assert_eq!(first.to, "жужжу");
        assert!(first.russian_after, "the layout goes Russian with it");
        let second = plan_manual_move(
            "жужжу",
            None,
            &first.undo,
            &None,
            first.russian_after,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the second press gives the text back");
        assert_eq!(second.to, ";e;;e");
        assert!(!second.russian_after);
    }

    /// The three-press cycle. The first press mirrors the token the smart way
    /// (the trailing comma stays a comma); the second applies the plain mirror
    /// to the typed text — every character through the layout, the comma and
    /// all (`,` -> `б`); the third gives the typed text back exactly as it was
    /// typed; the fourth starts the cycle again with the smart mirror.
    #[test]
    fn break_cycles_smart_full_original() {
        let typed = "ghbdtn,";
        // First press: smart mirror keeps the trailing comma a comma.
        let first = plan_manual_move(
            typed, None, &None, &None, false, true, &believable, &ending_is_letter,
        )
        .expect("the first press mirrors");
        assert_eq!(first.to, "привет,");
        assert!(first.russian_after);
        // Second press: the plain mirror of the typed text — the comma becomes
        // `б` like any other key.
        let second = plan_manual_move(
            "привет,", None, &first.undo, &None, first.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the second press mirrors everything");
        assert_eq!(second.to, "приветб");
        assert!(second.russian_after);
        // Third press: the typed text comes back, exactly as it was typed.
        let third = plan_manual_move(
            "приветб", None, &second.undo, &None, second.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the third press gives it back");
        assert_eq!(third.to, typed);
        assert!(!third.russian_after);
        // Fourth press: the smart mirror again, the cycle starts over.
        let fourth = plan_manual_move(
            typed, None, &third.undo, &None, third.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the fourth press is the smart mirror again");
        assert_eq!(fourth.to, "привет,");
        // And the fifth is the plain mirror once more.
        let fifth = plan_manual_move(
            "привет,", None, &fourth.undo, &None, fourth.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the cycle repeats");
        assert_eq!(fifth.to, "приветб");
    }

    /// For a plain word the plain mirror is the same as the smart mirror
    /// (there are no signs to differ on), so the second press has nothing new
    /// to show and gives the typed text back instead of spending a dead press.
    /// The cycle still turns: the third press is the smart mirror again.
    #[test]
    fn the_full_mirror_of_a_plain_word_matches_the_smart_one() {
        let typed = "привет";
        let first = plan_manual_move(
            typed, None, &None, &None, true, true, &believable, &ending_is_letter,
        )
        .expect("the first press mirrors");
        assert_eq!(first.to, "ghbdtn");
        let second = plan_manual_move(
            "ghbdtn", None, &first.undo, &None, first.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the second press gives it back");
        assert_eq!(second.to, typed);
        // The plain mirror of "привет" is "ghbdtn" too, so the third press
        // shows the mirror again rather than a new spelling.
        let third = plan_manual_move(
            typed, None, &second.undo, &None, second.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the third press mirrors");
        assert_eq!(third.to, "ghbdtn");
        assert_eq!(third.from, typed);
    }

    /// L-51: a token the smart mirror cannot touch still opens the cycle: the
    /// first press leaves it exactly as it is (the smart state is the input
    /// itself), the second converts every character through the layout
    /// ("10.5" -> "10ю5"), the third gives the input back, and the fourth
    /// converts again instead of spending a dead press on the missing smart
    /// state.
    #[test]
    fn the_cycle_starts_even_when_the_smart_mirror_has_nothing_to_do() {
        let first = plan_manual_move(
            "10.5", None, &None, &None, true, true, &believable, &ending_is_letter,
        )
        .expect("the cycle arms");
        assert_eq!(first.from, "10.5");
        assert_eq!(first.to, "10.5", "the arming press changes nothing");
        let second = plan_manual_move(
            "10.5", None, &first.undo, &None, true, true, &believable, &ending_is_letter,
        )
        .expect("the second press converts");
        assert_eq!(second.to, "10ю5", "every character through the layout");
        assert!(second.russian_after);
        let third = plan_manual_move(
            "10ю5", None, &second.undo, &None, second.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the third press gives the input back");
        assert_eq!(third.to, "10.5");
        assert!(third.russian_after);
        let fourth = plan_manual_move(
            "10.5", None, &third.undo, &None, third.russian_after, true, &believable, &ending_is_letter,
        )
        .expect("the fourth press converts again");
        assert_eq!(fourth.to, "10ю5");
    }

    #[test]
    fn script_detection() {
        assert_eq!(script_of("руддщ"), Some(Script::Cyrillic));
        assert_eq!(script_of("hello"), Some(Script::Latin));
        assert_eq!(script_of("привет123"), Some(Script::Cyrillic));
        assert_eq!(script_of("abcдеф"), None);
    }

    #[test]
    fn asked_boundary_chars_close_the_buffer() {
        for c in ['?', '&', '/', '^'] {
            assert!(is_boundary_trigger(c), "{c} must close the buffer");
        }
        for c in ['б', 'ю', 'Б', 'Ю'] {
            assert!(is_latin_boundary_letter(c), "{c} closes a Latin word");
            assert!(!is_boundary_trigger(c), "{c} still may be a letter");
        }
        assert!(!is_boundary_trigger('a'));
        assert!(!is_boundary_trigger('к'));
        assert!(!is_boundary_trigger('-'));
    }

    #[test]
    fn break_presses_are_a_toggle_not_a_chain_of_conversions() {
        // "привет " is in the document and the keyboard is Russian. One press
        // mirrors the token, the second gives back the exact original text.
        let first = plan_manual_move(
            "",
            Some(("привет".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("Break has a token to switch");
        assert_eq!(first.from, "привет");
        assert_eq!(first.to, "ghbdtn");
        assert_eq!(first.boundary, Some(' '));
        assert!(!first.russian_after);

        let second = plan_manual_move(
            "",
            Some((first.to.clone(), Some(' '))),
            &first.undo,
            &None, 
            false,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the second Break is an undo");
        assert_eq!(second.to, "привет", "the undo must be the original text");
        assert!(second.russian_after, "the layout goes back too");
        // The cycle is not spent: the record stays for the third press, the full
        // mirror of the original input.
        assert_eq!(second.undo.as_ref().map(|c| c.step), Some(CycleStep::Original));
    }

    /// L-49: `Shift+4` is `;` in the Russian layout and `$` in the English one,
    /// so Break on a token that has no letters flips the whole digit row:
    /// `;`→`$`, `?`→`&`, `"`→`@`, `:`→`^`, `№`→`#`.
    #[test]
    fn break_flips_the_digit_row_symbols() {
        for (typed, wanted) in [(';', "$"), ('?', "&"), ('"', "@"), (':', "^"), ('№', "#")] {
            let mv = plan_manual_move(
                &typed.to_string(),
                None,
                &None,
                &None,
                true,
                true,
                &believable,
                &ending_is_letter,
            )
            .unwrap_or_else(|| panic!("Break must flip {typed:?}"));
            assert_eq!(mv.to, wanted, "{typed:?} typed in Russian");
            assert!(!mv.russian_after, "the layout goes English with it");
        }
        // The other direction: the symbols that do not exist in the Russian
        // layout at all.
        let mv = plan_manual_move(
            "$100",
            None,
            &None,
            &None,
            false,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("Break flips the dollar sign back");
        assert_eq!(mv.to, ";100");
        assert!(mv.russian_after);
    }

    #[test]
    fn a_boundary_symbol_flips_with_the_token() {
        // "100?" closes the buffer, so `?` is the boundary rather than the token.
        let mv = plan_manual_move(
            "",
            Some(("100".to_string(), Some('?'))),
            &None,
            &None,
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the boundary symbol belongs to the same key");
        assert_eq!(mv.from, "100");
        assert_eq!(mv.to, "100");
        assert_eq!(mv.boundary, Some('&'));
    }

    #[test]
    fn the_digit_row_flip_cycles_through_the_plain_mirror() {
        let first = plan_manual_move("100;", None, &None, &None, true, true, &believable, &ending_is_letter)
            .expect("first press");
        assert_eq!(first.to, "100$");
        // Second press: the plain mirror of the typed text (`;` -> `ж`).
        let second = plan_manual_move(
            "100$",
            None,
            &first.undo,
            &None,
            first.russian_after,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("second press is the plain mirror");
        assert_eq!(second.to, "100ж");
        assert!(second.russian_after);
        // Third press: the typed text comes back.
        let third = plan_manual_move(
            "100ж",
            None,
            &second.undo,
            &None,
            second.russian_after,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("third press gives it back");
        assert_eq!(third.to, "100;");
        assert!(third.russian_after);
        // With "умная отмена" off the classic toggle still works.
        let plain = plan_manual_move(
            "100$",
            None,
            &None,
            &None,
            false,
            false,
            &believable,
            &ending_is_letter,
        )
        .expect("the plain mirror is its own inverse");
        assert_eq!(plain.to, "100;");
    }

    #[test]
    fn sentence_punctuation_is_never_flipped() {
        // "привет;" has letters, so Break mirrors the letters and keeps the
        // semicolon: the digit-row rule does not touch a token that is a word.
        let mv = plan_manual_move("привет;", None, &None, &None, true, true, &believable, &ending_is_letter)
            .expect("the letters are mirrored");
        assert_eq!(mv.to, "ghbdtn;");
        // A sign glued inside a Latin word is still the letter under it.
        assert_eq!(mirror_token("lf;t"), "даже");
    }

    #[test]
    fn the_keys_that_match_in_both_layouts_are_left_alone() {
        for c in ['!', '%', '*', '(', ')'] {
            assert!(digit_row_mirror(c, true).is_none(), "{c} sits on the same key");
            assert!(digit_row_mirror(c, false).is_none(), "{c} sits on the same key");
        }
        assert_eq!(mirror_token("100!"), "100!");
    }

    #[test]
    fn the_undo_writes_the_recorded_text_not_another_mirror() {
        // The automatic layer had already changed "фактбю" into "факт,."; Break
        // mirrored that into "afrtбю". The second Break applies the plain
        // mirror to the recorded original, and the third puts back "факт,."
        // exactly as it was — the record, not a fresh pass over the mapping.
        let manual = Some(ManualCycle {
            original: "факт,.".to_string(),
            smart: "afrtбю".to_string(),
            boundary: None,
            russian_before: true,
            russian_smart: false,
            step: CycleStep::Smart,
        });
        let plain = plan_manual_move(
            "",
            Some(("afrtбю".to_string(), None)),
            &manual,
            &None,
            false,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the second press is the plain mirror");
        assert_eq!(plain.to, "afrnбю", "every character through the layout");
        assert!(plain.russian_after, "the plain mirror carries Cyrillic б/ю");
        let back = plan_manual_move(
            "",
            Some((plain.to.clone(), None)),
            &plain.undo,
            &None,
            plain.russian_after,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the third press is the undo");
        assert_eq!(back.to, "факт,.");
        assert!(back.russian_after);
    }

    /// L-45: the automatic layer turned the typed "Китаю" into "Кита.". The first
    /// Break mirrors the token that is on screen; the second one has to give back
    /// what the user actually typed, not the corrected text.
    #[test]
    fn the_undo_restores_the_input_eaten_by_the_auto_layer() {
        let auto = Some(("Китаю".to_string(), "Кита.".to_string(), Some(' '), true));
        let first = plan_manual_move(
            "",
            Some(("Кита.".to_string(), Some(' '))),
            &None,
            &auto,
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("Break has a token to switch");
        assert_eq!(first.from, "Кита.");
        assert_eq!(first.to, "Rbnf.");
        assert!(!first.russian_after, "the mirror is Latin");

        let second = plan_manual_move(
            "",
            Some((first.to.clone(), Some(' '))),
            &first.undo,
            &auto,
            first.russian_after,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the second press is an undo");
        assert_eq!(second.to, "Китаю", "the undo is the original input");
        assert!(second.russian_after, "the layout goes back with the word");
        // The cycle continues: the record is kept for the third press.
        assert_eq!(second.undo.as_ref().map(|c| c.step), Some(CycleStep::Original));
    }

    #[test]
    fn the_undo_only_applies_to_the_token_it_was_recorded_for() {
        let manual = Some(ManualCycle {
            original: "привет".to_string(),
            smart: "ghbdtn".to_string(),
            boundary: None,
            russian_before: true,
            russian_smart: false,
            step: CycleStep::Smart,
        });
        // The user carried on typing: Break now works on the new token.
        let mv = plan_manual_move("yjkyf", None, &manual,
 &None,  false, true, &believable,
 &ending_is_letter).expect("a new token");
        assert_eq!(mv.from, "yjkyf");
        assert_eq!(mv.to, "нолна");
        assert!(mv.russian_after);
    }

    #[test]
    fn a_token_with_no_other_reading_is_left_alone() {
        assert!(
            plan_manual_move(
                "",
                Some(("12345".to_string(), None)),
                &None,
                &None, 
                false,
                true,
                &believable, &ending_is_letter
            )
            .is_none(),
            "digits have no other layout"
        );
    }

    /// L-55: a single character is always mirrored the plain way, and the smart
    /// Break cycle is switched off for it — every press mirrors it again, so it
    /// always changes. Two or more characters keep the full smart cycle.
    /// Digit-row symbols are a separate rule and still flip.
    #[test]
    fn a_single_letter_is_always_mirrored_without_a_cycle() {
        // Latin -> Cyrillic and back, one press each, and no cycle record.
        for (token, wanted) in [
            ("a", "ф"),
            ("f", "а"),
            ("r", "к"),
            ("b", "и"),
            ("j", "о"),
        ] {
            let mv = plan_manual_move(
                token, None, &None, &None, true, true, &believable, &ending_is_letter,
            )
            .expect("a single letter is mirrored");
            assert_eq!(mv.from, token);
            assert_eq!(mv.to, wanted, "{token:?} mirrors to {wanted:?}");
            assert!(mv.undo.is_none(), "smart Break is off for one symbol");
            // The next press mirrors it straight back: no cycle, just the mirror.
            let back = plan_manual_move(
                wanted, None, &None, &None, true, true, &believable, &ending_is_letter,
            )
            .expect("the mirror mirrors back");
            assert_eq!(back.to, token);
            assert!(back.undo.is_none());
        }
        // Two characters still go through the full smart cycle.
        let two = plan_manual_move(
            "ab", None, &None, &None, true, true, &believable, &ending_is_letter,
        )
        .expect("two characters still mirror");
        assert_eq!(two.to, "фи");
        assert!(two.undo.is_some(), "multi-character tokens keep the cycle");
    }

    /// Smart Break: "коронавирусаю" is not a word, "коронавируса" is, so only the
    /// last key — the `.` eaten by `ю` — has to be put back.
    #[test]
    fn the_smart_break_restores_eaten_punctuation() {
        let mv = plan_manual_move(
            "",
            Some(("коронавирусаю".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("Break has a token to switch");
        assert_eq!(mv.from, "коронавирусаю");
        assert_eq!(mv.to, "коронавируса.");
        assert_eq!(mv.boundary, Some(' '));
        assert!(mv.russian_after, "the word stays Russian, the layout does not flip");

        // The second press applies the plain mirror to the typed text: every
        // key through the layout, `ю` included.
        let plain = plan_manual_move(
            "",
            Some((mv.to.clone(), Some(' '))),
            &mv.undo,
            &None,
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the second press is the plain mirror");
        assert_eq!(plain.to, "rjhjyfdbhecf.", "the plain mirror, not the smart one");
        assert!(!plain.russian_after);
        // The third press gives the typed text back verbatim.
        let back = plan_manual_move(
            "",
            Some((plain.to.clone(), Some(' '))),
            &plain.undo,
            &None,
            plain.russian_after,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the third press is the undo");
        assert_eq!(back.to, "коронавирусаю", "the undo is verbatim, not another mirror");
        assert!(back.russian_after);
    }

    /// A real Russian word ending in `ю` is never cut down to a stem plus a dot:
    /// "колю" has no mirror worth mirroring to, and "кол" is not what was typed.
    #[test]
    fn a_word_that_is_a_word_is_not_cut_at_the_punctuation_key() {
        let mv = plan_manual_move(
            "",
            Some(("колю".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("Break still mirrors the whole word");
        assert_eq!(mv.to, "rjk.", "the classic mirror of «колю», not «кол.»");
        assert_eq!(mv.from, "колю");
    }

    /// A short word keeps its comma: "да," came out as "Даб", and the mirror of
    /// the whole token ("Lf,") is not a word, so only the last key is wrong.
    #[test]
    fn a_short_word_reclaims_its_comma() {
        let mv = plan_manual_move(
            "",
            Some(("Даб".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the comma key can be read back");
        assert_eq!(mv.to, "Да,", "the capital stays, the eaten comma comes back");
    }

    /// A Latin token with the punctuation letter glued to it is repaired by the
    /// key, not by mirroring the whole word into Russian gibberish.
    #[test]
    fn a_latin_token_reclaims_its_dot() {
        let mv = plan_manual_move(
            "",
            Some(("ifaceб".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("iface is a word, so the trailing letter is the dot");
        assert_eq!(mv.to, "iface,");
    }

    /// The same key pressed several times: "по..." typed with the layout in the
    /// wrong place comes out as "поююю".
    #[test]
    fn a_run_of_punctuation_keys_is_read_as_several_signs() {
        let mv = plan_manual_move(
            "",
            Some(("поююю".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the run of ю is a run of dots");
        assert_eq!(mv.to, "по...");
    }

    /// "фактбю" is "факт,." typed while the layout was Russian. The longest run of
    /// punctuation keys is the right reading: the shortest one would leave a stray
    /// "б" at the end of the word.
    #[test]
    fn a_comma_and_a_dot_are_read_together() {
        let mv = plan_manual_move("фактбю", None, &None,
 &None,  true, true, &believable,
 &ending_is_letter)
            .expect("the tail is punctuation");
        assert_eq!(mv.to, "факт,.");
    }

    /// When the mirror really is a word, the classic reading wins.
    #[test]
    fn a_real_mirror_still_wins_over_the_punctuation_reading() {
        let mv = plan_manual_move(
            "",
            Some(("ПЗЫб".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("GPS is the only reading that makes sense");
        assert_eq!(mv.to, "GPS,");
    }

    /// «Умная отмена» off: the eaten punctuation key is not read, the whole token
    /// is mirrored, exactly as in the classic version.
    #[test]
    fn the_punctuation_reading_is_off_when_smart_undo_is_off() {
        let smart = plan_manual_move(
            "",
            Some(("коронавирусаю".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            true,
            &believable,
            &ending_is_letter,
        )
        .expect("the smart reading has a tail to cut");
        assert_eq!(smart.to, "коронавируса.");

        let classic = plan_manual_move(
            "",
            Some(("коронавирусаю".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            false,
            &believable,
            &ending_is_letter,
        )
        .expect("the classic Break mirrors the whole token");
        assert_eq!(classic.to, "rjhjyfdbhecf.");
    }

    /// With the smart reading off the second press mirrors the token back: the
    /// recorded undo is not used, so nothing is written from it.
    #[test]
    fn the_classic_break_mirrors_back_and_not_from_the_record() {
        let first = plan_manual_move(
            "",
            Some(("привет".to_string(), Some(' '))),
            &None,
            &None, 
            true,
            false,
            &believable,
            &ending_is_letter,
        )
        .expect("the classic Break mirrors");
        assert_eq!(first.to, "ghbdtn");

        // A record left by an earlier smart press must not resurrect the old text
        // while the smart mode is off: the mirror of "ghbdtn" is "привет" anyway,
        // and the cycle is not read with smart undo off.
        let stale = Some(ManualCycle {
            original: "факт,.".to_string(),
            smart: "afrtбю".to_string(),
            boundary: None,
            russian_before: true,
            russian_smart: false,
            step: CycleStep::Smart,
        });
        let second = plan_manual_move(
            "",
            Some((first.to.clone(), Some(' '))),
            &stale,
            &None, 
            false,
            false,
            &believable,
            &ending_is_letter,
        )
        .expect("the second classic press mirrors back");
        assert_eq!(second.to, "привет");
        assert_eq!(second.from, "ghbdtn");
    }
}
