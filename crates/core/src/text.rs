//! What two spellings have in common. `tools/forge/text.py` has the same rules for the data tools.

/// Lower case with no accents. Letters of other alphabets pass as they are.
pub fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ě' | 'ẽ' => out.push('e'),
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ĩ' | 'ı' => out.push('i'),
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ō' | 'ő' | 'ø' => out.push('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ũ' | 'ű' => out.push('u'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'š' | 'ś' | 'ş' | 'ș' => out.push('s'),
            'ž' | 'ź' | 'ż' => out.push('z'),
            'ý' | 'ÿ' => out.push('y'),
            'ř' => out.push('r'),
            'ğ' => out.push('g'),
            'ł' => out.push('l'),
            'ț' | 'ţ' => out.push('t'),
            'ď' | 'đ' => out.push('d'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            // The sign of "micro" and the Greek letter are the same to who types.
            '\u{b5}' => out.push('\u{3bc}'),
            // Combining accents: what some keyboards and pasted text send.
            '\u{300}'..='\u{36f}' => {}
            c => out.push(c),
        }
    }
    out
}

const ARTICLES: [&str; 6] = ["o", "a", "os", "as", "um", "uma"];

/// Words with no accent, no punctuation and no leading article.
pub fn words(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut now = String::new();
    for c in plain(s).chars() {
        match c {
            '\'' | '’' | '‘' | '`' | '´' | '.' => {}
            '&' => {
                flush(&mut now, &mut out);
                out.push("e".into());
            }
            c if c.is_alphanumeric() => now.push(c),
            _ => flush(&mut now, &mut out),
        }
    }
    flush(&mut now, &mut out);
    while out.len() > 1 && ARTICLES.contains(&out[0].as_str()) {
        out.remove(0);
    }
    out
}

fn flush(now: &mut String, out: &mut Vec<String>) {
    if !now.is_empty() {
        out.push(std::mem::take(now));
    }
}

/// The same for "Pé-de-moleque", "o pé de moleque" and "pedemoleque".
pub fn key(s: &str) -> String {
    words(s).concat()
}

/// Only what is inside the word counts: for questions about spelling.
pub fn exact_key(s: &str) -> String {
    plain(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

fn singular(w: &str) -> String {
    let n = w.len();
    if n < 3 || !w.is_ascii() {
        return w.to_owned();
    }
    let cut = |k: usize, add: &str| format!("{}{add}", &w[..n - k]);
    if w.ends_with("oes") || w.ends_with("aes") || w.ends_with("aos") {
        cut(3, "ao")
    } else if w.ends_with("ais") || w.ends_with("eis") || w.ends_with("ois") || w.ends_with("uis") {
        cut(2, "l")
    } else if w.ends_with("ns") {
        cut(2, "m")
    } else if w.ends_with("res") || w.ends_with("zes") {
        cut(2, "")
    } else if w.ends_with('s') && !w.ends_with("ss") {
        cut(1, "")
    } else {
        w.to_owned()
    }
}

/// Plurals and singulars meet here. With `gender`, so do "enfermeira" and "enfermeiro".
pub fn fold(s: &str, gender: bool) -> String {
    let mut out = String::new();
    for w in words(s) {
        let mut one = singular(&w);
        if gender && one.len() > 3 {
            if one.ends_with("ora") {
                one.pop();
            } else if one.ends_with('a') {
                one.pop();
                one.push('o');
            }
        }
        // "fisalis" and "fisali", "tenis" and "teni": the final s of the singular falls on both sides.
        out.push_str(&one);
    }
    out
}

/// Spellings that sound the same in Brazil: "xuxu" and "chuchu", "geito" and "jeito".
pub fn sound(s: &str) -> String {
    let c: Vec<char> = key(&s.to_lowercase().replace('ç', "ss")).chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied().unwrap_or(' ');
        let (sounds, used) = match (c[i], next) {
            ('c', 'h') | ('s', 'h') => ('x', 2),
            ('l', 'h') => ('L', 2),
            ('n', 'h') => ('N', 2),
            ('p', 'h') => ('f', 2),
            ('t', 'h') => ('t', 2),
            ('s', 'c') if matches!(c.get(i + 2), Some('e' | 'i')) => ('s', 2),
            ('x', 'c') if matches!(c.get(i + 2), Some('e' | 'i')) => ('s', 2),
            ('q', 'u') if matches!(c.get(i + 2), Some('e' | 'i')) => ('k', 2),
            ('g', 'u') if matches!(c.get(i + 2), Some('e' | 'i')) => ('g', 2),
            ('c', 'e' | 'i' | 'y') => ('s', 1),
            ('g', 'e' | 'i' | 'y') => ('j', 1),
            ('c' | 'q', _) => ('k', 1),
            ('z', _) => ('s', 1),
            ('y', _) => ('i', 1),
            ('w', _) => ('v', 1),
            ('h', _) => (' ', 1),
            ('n', 'p' | 'b') => ('m', 1),
            (other, _) => (other, 1),
        };
        if sounds != ' ' && out.last() != Some(&sounds) {
            out.push(sounds);
        }
        i += used;
    }
    // The final vowel is weak: "abacati", "macaco" and "macacu".
    if out.len() > 3 {
        match out.last() {
            Some('i') => *out.last_mut().unwrap() = 'e',
            Some('u') => *out.last_mut().unwrap() = 'o',
            _ => {}
        }
    }
    out.into_iter().collect()
}

/// Slips of the finger between two words: letters changed, missing, added or swapped. Stops caring past `most`.
pub fn slips(a: &[char], b: &[char], most: usize) -> usize {
    if a.len().abs_diff(b.len()) > most {
        return most + 1;
    }
    let mut before: Vec<usize> = vec![];
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut row = vec![i; b.len() + 1];
        let mut least = i;
        for j in 1..=b.len() {
            let change = usize::from(a[i - 1] != b[j - 1]);
            let mut n = (last[j] + 1).min(row[j - 1] + 1).min(last[j - 1] + change);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                n = n.min(before[j - 2] + 1);
            }
            row[j] = n;
            least = least.min(n);
        }
        if least > most {
            return most + 1;
        }
        before = std::mem::replace(&mut last, row);
    }
    last[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_does_not_get_in_the_way() {
        assert_eq!(key("O Pé-de-Moleque"), key("pe de moleque"));
        assert_eq!(key("  PÃO   de queijo!"), "paodequeijo");
        assert_eq!(key("a"), "a");
        assert_eq!(key("pa\u{303}o"), "pao");
        assert_eq!(key("Romeu & Julieta"), key("romeu e julieta"));
        assert_eq!(key("Copo d'água"), "copodagua");
    }

    #[test]
    fn plural_and_gender() {
        for (many, one) in [("limões", "limão"), ("pães", "pão"), ("jornais", "jornal"), ("bombons", "bombom"), ("flores", "flor"), ("nozes", "noz"), ("bananas", "banana"), ("pés de moleque", "pé de moleque")] {
            assert_eq!(fold(many, false), fold(one, false), "{many}");
        }
        assert_eq!(fold("professora", true), fold("professor", true));
        assert_eq!(fold("enfermeiras", true), fold("enfermeiro", true));
        assert_ne!(fold("enfermeiras", false), fold("enfermeiro", false));
    }

    #[test]
    fn same_sound() {
        for (a, b) in [("xuxu", "chuchu"), ("geito", "jeito"), ("pinssa", "pinça"), ("abacachi", "abacaxi"), ("kiwi", "quivi"), ("jaboticaba", "jaboticaba"), ("onibus", "honibus"), ("asucar", "açúcar")] {
            assert_eq!(sound(a), sound(b), "{a} {b}");
        }
        assert_ne!(sound("pera"), sound("perna"));
    }

    #[test]
    fn counts_slips() {
        let n = |a: &str, b: &str| slips(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>(), 3);
        assert_eq!((n("banana", "banana"), n("bannaa", "banana"), n("banna", "banana"), n("bamana", "banana")), (0, 1, 1, 1));
        assert_eq!(n("banana", "melancia"), 4);
    }
}
