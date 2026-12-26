//! Questions about the word itself: "three letters A", "ends in L". `tools/forge/text.py` has the same rules.

use crate::text::plain;

fn letters(s: &str) -> String {
    plain(s).chars().filter(char::is_ascii_lowercase).collect()
}

/// Every condition of a rule such as `len:5+ends:ao`.
pub fn passes(rule: &str, word: &str) -> bool {
    rule.split('+').all(|r| one(r, word))
}

fn one(rule: &str, word: &str) -> bool {
    let (name, arg) = rule.split_once(':').unwrap_or((rule, ""));
    let p = letters(word);
    let raw = word.to_lowercase();
    let number = || arg.parse::<usize>().unwrap_or(0);
    let any = |f: &dyn Fn(&str) -> bool| arg.split('/').any(f);
    match name {
        "starts" => any(&|o| p.starts_with(o)),
        "ends" => any(&|o| p.ends_with(o)),
        "notends" => !any(&|o| p.ends_with(o)),
        "maxlen" => p.len() <= number(),
        "minlen" => p.len() >= number(),
        "len" => p.len() == number(),
        "count" => arg.split_once('=').is_some_and(|(l, n)| p.matches(l).count() == n.parse().unwrap_or(0)),
        "has" => p.contains(arg),
        "inner" if arg.len() == 1 => p.len() > 2 && p[1..p.len() - 1].contains(arg),
        "inner" => p.len() > 1 && p[1..].contains(arg),
        "without" => !p.contains(|c| arg.contains(c)),
        "vowels" => "aeiou".chars().filter(|v| p.contains(*v)).count() >= number(),
        "sameends" => p.len() >= 3 && p.as_bytes()[0] == p.as_bytes()[p.len() - 1],
        "accent" => raw.contains(['â', 'ê', 'ô']),
        "raw" => raw.contains(arg),
        "rawends" => any(&|o| raw.ends_with(o)),
        "proparox" => proparoxytone(&raw),
        _ => false,
    }
}

/// Stressed on the third syllable from the end: Portuguese always writes the accent there.
fn proparoxytone(w: &str) -> bool {
    let c: Vec<char> = w.chars().collect();
    let Some(at) = c.iter().rposition(|c| "áéíóúâêô".contains(*c)) else { return false };
    let first = plain(&c[at].to_string());
    let mut rest: String = String::new();
    let tail = plain(&c[at + 1..].iter().collect::<String>());
    let t: Vec<char> = tail.chars().collect();
    let mut i = 0;
    while i < t.len() {
        rest.push(t[i]);
        if (t[i] == 'g' || t[i] == 'q') && t.get(i + 1) == Some(&'u') && matches!(t.get(i + 2), Some('e' | 'i')) {
            i += 1;
        }
        i += 1;
    }
    let is_vowel = |c: char| "aeiou".contains(c);
    let r: Vec<char> = rest.chars().collect();
    // Falling diphthong: the glide stays in the stressed syllable.
    let skip = usize::from(matches!(r.first(), Some('i' | 'u')) && "aeo".contains(&first) && !r.get(1).is_some_and(|c| is_vowel(*c)));
    let groups: Vec<String> = r[skip..].iter().collect::<String>().split(|c| !is_vowel(c)).filter(|g| !g.is_empty()).map(str::to_owned).collect();
    if groups.len() == 1 {
        return false;
    }
    const ONE: [&str; 16] = ["ia", "ie", "io", "ua", "ue", "uo", "oa", "ea", "eo", "ai", "ei", "oi", "au", "eu", "ou", "ao"];
    groups.iter().map(|g| if g.len() == 1 || ONE.contains(&g.as_str()) { 1 } else { 2 }).sum::<usize>() == 2
}

/// The dictionary: one form per line, sorted by its letters without accents. The `+` marks what people really say.
#[derive(Default)]
pub struct Lexicon {
    text: String,
}

impl Lexicon {
    pub fn new(text: String) -> Self {
        Self { text }
    }

    /// The file only writes what changes from one line to the next: a digit in base 36 says how many letters repeat.
    pub fn unpack(packed: &str) -> Self {
        let mut text = String::with_capacity(packed.len() * 4);
        let (mut start, mut end) = (0, 0);
        for line in packed.lines() {
            let Some(same) = line.chars().next().and_then(|c| c.to_digit(36)) else { continue };
            let keep = text[start..end].char_indices().nth(same as usize).map_or(end, |(n, _)| start + n);
            if !text.is_empty() {
                text.push('\n');
            }
            let begin = text.len();
            text.extend_from_within(start..keep);
            text.push_str(&line[1..]);
            (start, end) = (begin, text.len());
        }
        Self { text }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Forms written with these letters, whatever the accents, and whether each one is in common use.
    pub fn find(&self, typed: &str) -> Vec<(&str, bool)> {
        let want = key(typed);
        let mut out = vec![];
        if want.is_empty() || self.text.is_empty() {
            return out;
        }
        let bytes = self.text.as_bytes();
        let start_of = |mut at: usize| {
            while at > 0 && bytes[at - 1] != b'\n' {
                at -= 1;
            }
            at
        };
        let line = |at: usize| {
            let end = bytes[at..].iter().position(|b| *b == b'\n').map_or(bytes.len(), |n| at + n);
            (&self.text[at..end], end + 1)
        };
        let (mut low, mut high) = (0, bytes.len());
        while low < high {
            let at = start_of(low + (high - low) / 2);
            let (word, next) = line(at);
            if key(word) < want { low = next } else { high = at }
        }
        while low < bytes.len() {
            let (word, next) = line(low);
            if key(word) != want {
                break;
            }
            out.push((word.trim_end_matches('+'), word.ends_with('+')));
            low = next;
        }
        out
    }
}

fn key(s: &str) -> String {
    plain(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        for (rule, yes, no) in [
            ("count:a=3", "banana", "abacate e tal"), ("count:a=3", "maçãzal", "casa"), ("len:5+ends:ao", "limão", "pão"), ("inner:x", "caixa", "xícara"),
            ("inner:qu", "esquilo", "quilo"), ("accent:^", "você", "café"), ("raw:ç", "poço", "poco"), ("rawends:ário/ória", "armário", "rio"), ("sameends", "osso", "ovo é"),
            ("vowels:4", "aconteceu", "casa"), ("without:ao+len:4", "tipi", "tatu"),
        ] {
            assert!(passes(rule, yes), "{rule} {yes}");
            assert!(!passes(rule, no), "{rule} {no}");
        }
        for w in ["médico", "árvore", "matemática", "lâmpada", "náufrago", "próximo", "estávamos"] {
            assert!(passes("proparox", w), "{w}");
        }
        for w in ["história", "café", "água", "fácil", "casa", "herói", "armário"] {
            assert!(!passes("proparox", w), "{w}");
        }
    }

    #[test]
    fn dictionary_unpacks() {
        let l = Lexicon::unpack("0aba\n1vô+\n2ó+\n2os\n0bolo+\n0pé-de-meia\n0zebu");
        assert_eq!(l.text, "aba\navô+\navó+\navos\nbolo+\npé-de-meia\nzebu");
    }

    #[test]
    fn dictionary() {
        let l = Lexicon::new("aba\navô+\navó+\navos\nbolo+\npé-de-meia\nzebu".into());
        assert_eq!(l.find("Avo"), [("avô", true), ("avó", true)]);
        assert_eq!(l.find("zebu"), [("zebu", false)]);
        assert_eq!(l.find("aba"), [("aba", false)]);
        assert_eq!(l.find("pedemeia"), [("pé-de-meia", false)]);
        assert!(l.find("abacate").is_empty() && l.find("zzz").is_empty() && l.find("").is_empty());
    }
}
