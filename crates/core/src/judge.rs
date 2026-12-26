//! Understands what was typed. A right answer refused is the worst defect of a game like this; a wrong one accepted is
//! the second. When it can be two things, it asks.

use std::collections::HashMap;

use crate::bank::{Bank, Question, Tier};
use crate::rule;
use crate::text::{exact_key, fold, key, plain, slips, sound, words};

/// What was found: a place in the ranked list, or one of the right answers nobody remembers.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hit {
    Ranked(usize),
    Tail(usize),
    /// A word of the dictionary that follows the rule of the question.
    Word(String),
    /// Accepted by the player in a dispute.
    Own(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accepted(Hit),
    /// "Did you mean...?": the clock waits.
    Unsure(Vec<Hit>),
    Refused(Reason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Empty,
    /// Exists, but does not answer the question: the text says why.
    Wrong(String),
    /// A word or name that means something else.
    OtherThing,
    NotListed,
}

/// An answer the player made the game accept.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Own {
    pub question: String,
    pub name: String,
    pub tier: Tier,
}

struct Entry {
    hit: Hit,
    key: Vec<char>,
    sound: Vec<char>,
    words: Vec<String>,
}

/// What the judge asks about the rest of the world.
pub trait World {
    /// A word or a name people really use.
    fn is_known(&self, typed: &str) -> bool;
    /// Dictionary forms with these letters.
    fn forms(&self, typed: &str) -> Vec<String>;
}

impl World for Bank {
    fn is_known(&self, typed: &str) -> bool {
        Bank::is_known(self, typed)
    }

    fn forms(&self, typed: &str) -> Vec<String> {
        self.words.find(typed).iter().map(|w| w.0.to_owned()).collect()
    }
}

/// One question ready to be answered.
pub struct Judge {
    exact: bool,
    rule: String,
    why: String,
    foreign: bool,
    gender: bool,
    leads: Vec<String>,
    keys: HashMap<String, Vec<Hit>>,
    folds: HashMap<String, Vec<Hit>>,
    entries: Vec<Entry>,
    nope: HashMap<String, String>,
    tail: Vec<String>,
    own: Vec<Own>,
}

fn put(map: &mut HashMap<String, Vec<Hit>>, k: String, hit: Hit) {
    let list = map.entry(k).or_default();
    if !list.contains(&hit) {
        list.push(hit);
    }
}

impl Judge {
    pub fn new(q: &Question, own: &[Own]) -> Judge {
        let mut j = Judge {
            exact: q.exact,
            rule: q.rule.clone(),
            why: q.why.clone(),
            foreign: q.foreign,
            gender: q.gender,
            leads: q.lead.iter().map(|l| key(l)).collect(),
            keys: HashMap::new(),
            folds: HashMap::new(),
            entries: vec![],
            nope: HashMap::new(),
            tail: q.tail_names().map(str::to_owned).collect(),
            own: own.iter().filter(|o| o.question == q.id).cloned().collect(),
        };
        for (i, a) in q.answers.iter().enumerate() {
            for form in std::iter::once(&a.name).chain(&a.forms) {
                j.learn(form.trim_start_matches('?'), Hit::Ranked(i));
            }
        }
        for i in 0..j.tail.len() {
            j.learn(&j.tail[i].clone(), Hit::Tail(i));
        }
        for i in 0..j.own.len() {
            let name = j.own[i].name.clone();
            if !j.keys.contains_key(&j.key(&name)) {
                j.learn(&name, Hit::Own(i));
            }
        }
        // The name on screen always wins over a nickname that serves two.
        for (i, a) in q.answers.iter().enumerate() {
            let k = j.key(&a.name);
            j.keys.insert(k, vec![Hit::Ranked(i)]);
        }
        for (what, why) in &q.nope {
            let k = j.key(what);
            if !j.keys.contains_key(&k) {
                j.nope.insert(k, why.clone());
            }
        }
        j
    }

    fn key(&self, s: &str) -> String {
        if self.exact { exact_key(s) } else { key(s) }
    }

    fn learn(&mut self, form: &str, hit: Hit) {
        let k = self.key(form);
        if k.is_empty() {
            return;
        }
        put(&mut self.keys, k.clone(), hit.clone());
        if self.exact {
            return;
        }
        // "umarosacomamor": without the spaces, the article cannot be told from the name.
        let whole: String = plain(form).chars().filter(|c| c.is_alphanumeric()).collect();
        if whole != k {
            put(&mut self.folds, fold(&whole, self.gender), hit.clone());
        }
        put(&mut self.folds, fold(form, self.gender), hit.clone());
        for lead in &self.leads {
            if let Some(rest) = k.strip_prefix(lead.as_str()).filter(|r| r.len() > 2) {
                put(&mut self.folds, rest.to_owned(), hit.clone());
            }
        }
        self.entries.push(Entry { hit, sound: sound(form).chars().collect(), key: k.chars().collect(), words: words(form) });
    }

    pub fn tier(&self, q: &Question, hit: &Hit) -> Tier {
        match hit {
            Hit::Ranked(i) => q.answers[*i].tier,
            Hit::Tail(_) | Hit::Word(_) => q.tail_tier(),
            Hit::Own(i) => self.own[*i].tier,
        }
    }

    pub fn name<'a>(&'a self, q: &'a Question, hit: &'a Hit) -> &'a str {
        match hit {
            Hit::Ranked(i) => &q.answers[*i].name,
            Hit::Tail(i) => &self.tail[*i],
            Hit::Word(w) => w,
            Hit::Own(i) => &self.own[*i].name,
        }
    }

    pub fn judge(&self, typed: &str, world: &impl World) -> Verdict {
        let k = self.key(typed);
        if k.is_empty() {
            return Verdict::Refused(Reason::Empty);
        }
        if let Some(v) = self.look(&self.keys, &k) {
            return v;
        }
        if let Some(why) = self.nope.get(&k) {
            return Verdict::Refused(Reason::Wrong(why.clone()));
        }
        if self.exact {
            let forms = world.forms(typed);
            if !self.rule.is_empty() {
                if let Some(word) = forms.iter().find(|w| rule::passes(&self.rule, w)) {
                    return Verdict::Accepted(Hit::Word(word.clone()));
                }
                if !forms.is_empty() {
                    return Verdict::Refused(Reason::Wrong(self.why.clone()));
                }
            }
            return Verdict::Refused(if forms.is_empty() { Reason::NotListed } else { Reason::OtherThing });
        }
        let known = |s: &str| world.is_known(s);
        let folded = fold(typed, self.gender);
        if let Some(v) = self.look(&self.folds, &folded) {
            return v;
        }
        for lead in &self.leads {
            if let Some(rest) = k.strip_prefix(lead.as_str()).filter(|r| r.len() > 1)
                && let Some(v) = self.look(&self.keys, rest).or_else(|| self.look(&self.folds, &fold(rest, self.gender)))
            {
                return v;
            }
        }
        for (what, why) in &self.nope {
            if fold(what, self.gender) == folded {
                return Verdict::Refused(Reason::Wrong(why.clone()));
            }
        }
        self.close(typed, &k, known)
    }

    fn look(&self, map: &HashMap<String, Vec<Hit>>, k: &str) -> Option<Verdict> {
        let list = map.get(k)?;
        Some(if list.len() == 1 { Verdict::Accepted(list[0].clone()) } else { Verdict::Unsure(list.iter().take(3).cloned().collect()) })
    }

    /// Typing slips. Half steps: 1 is "sounds the same, written another way", 2 is one finger out of place.
    fn close(&self, typed: &str, k: &str, known: impl Fn(&str) -> bool) -> Verdict {
        let refused = |known: bool| Verdict::Refused(if known { Reason::OtherThing } else { Reason::NotListed });
        let is_known = known(typed);
        let chars: Vec<char> = k.chars().collect();
        let heard: Vec<char> = sound(typed).chars().collect();
        let most = match (chars.len(), self.foreign) {
            (0..=3, _) => 0,
            (4..=5, false) | (4, true) => 1,
            (5..=8, true) => 2,
            (6..=9, false) => 1,
            (10..=15, false) => 2,
            (9..=13, true) => 3,
            (_, false) => 3,
            (_, true) => 4,
        };
        if most == 0 {
            return refused(is_known);
        }
        let mine = words(typed);
        let mut found: HashMap<Hit, usize> = HashMap::new();
        let mut swapped: Option<(usize, Hit)> = None;
        for e in &self.entries {
            let near = slips(&chars, &e.key, most);
            // The same slip hurts less when the sound is the same.
            let cost = if heard == e.sound { 1.min(near * 2) } else { (near * 2).min(slips(&heard, &e.sound, most) * 2 + 1) };
            // Short names have to be nearly right, however long the other side is.
            let allowed = 2 * most.min(match e.key.len() {
                0..=3 => 0,
                4..=5 => 1,
                _ => most,
            });
            if cost == 0 || cost > allowed {
                continue;
            }
            if swaps_word(&mine, &e.words, &known) {
                if swapped.as_ref().is_none_or(|s| cost < s.0) {
                    swapped = Some((cost, e.hit.clone()));
                }
                continue;
            }
            let old = found.entry(e.hit.clone()).or_insert(cost);
            *old = (*old).min(cost);
        }
        // One finger away, but the slip made another real word: only the player knows.
        if let Some((cost, hit)) = swapped.filter(|s| s.0 <= 2 && found.values().all(|c| *c >= s.0)) {
            let mut near: Vec<Hit> = found.into_iter().filter(|f| f.1 == cost).map(|f| f.0).collect();
            near.sort();
            near.retain(|h| *h != hit);
            near.truncate(2);
            near.insert(0, hit);
            return Verdict::Unsure(near);
        }
        let Some(&best) = found.values().min() else { return refused(is_known) };
        // A word that exists is not a slip for another one, unless they only differ in how the same sound is written.
        if is_known && mine.len() == 1 {
            return refused(true);
        }
        let mut near: Vec<(usize, Hit)> = found.into_iter().filter(|(_, c)| *c <= best + 1).map(|(h, c)| (c, h)).collect();
        near.sort();
        let first: Vec<Hit> = near.into_iter().map(|n| n.1).take(3).collect();
        if first.len() == 1 { Verdict::Accepted(first[0].clone()) } else { Verdict::Unsure(first) }
    }
}

/// "Porto Seguro" and "Porto Alegre", "pão de milho" and "pão de minuto": one real word in place of another is another
/// thing, not a slip.
fn swaps_word(typed: &[String], right: &[String], known: &impl Fn(&str) -> bool) -> bool {
    if typed.len() != right.len() || typed.len() < 2 {
        return false;
    }
    typed.iter().zip(right).any(|(a, b)| a != b && a.len() > 2 && fold(a, false) != fold(b, false) && known(a) && plain(a) != plain(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fruit() -> Question {
        serde_json::from_str(
            r#"{"id":"t","theme":"x","text":"Diga uma fruta","what":"","level":1,"reverse":true,"lead":["suco de"],
            "nope":[["Alface","é verdura"]],
            "answers":[["Banana",10,"","",""],["Maçã",10,"","",""],["Pera",30,"","",""],["Limão",30,"","",""],["Mandioca",60,"aipim; macaxeira","",""],
            ["Maracujá",60,"","",""],["Banana-prata",85,"","",""],["Jabuticaba",85,"jaboticaba","",""],["Cajá",100,"taperebá","",""],["Caju",100,"","",""]],
            "tail":{"points":85,"names":"Araticum; Bacupari"}}"#,
        )
        .unwrap()
    }

    struct Small;

    impl World for Small {
        fn is_known(&self, s: &str) -> bool {
            ["perna", "banco", "alface", "prato", "caja", "caju"].contains(&key(s).as_str())
        }

        fn forms(&self, s: &str) -> Vec<String> {
            ["banana", "casa", "avó", "avô"].into_iter().filter(|w| exact_key(w) == exact_key(s)).map(str::to_owned).collect()
        }
    }

    fn name(typed: &str) -> String {
        let q = fruit();
        let j = Judge::new(&q, &[Own { question: "t".into(), name: "Umbu".into(), tier: Tier::Deep }]);
        match j.judge(typed, &Small) {
            Verdict::Accepted(h) => j.name(&q, &h).to_owned(),
            Verdict::Unsure(list) => list.iter().map(|h| j.name(&q, h)).collect::<Vec<_>>().join("|"),
            Verdict::Refused(r) => format!("{r:?}"),
        }
    }

    #[test]
    fn takes_what_is_right() {
        for (typed, right) in [
            ("banana", "Banana"), ("BANANAS ", "Banana"), ("a maca", "Maçã"), ("limoes", "Limão"), ("macaxeira", "Mandioca"), ("aipins", "Mandioca"),
            ("suco de maracuja", "Maracujá"), ("jabutikaba", "Jabuticaba"), ("maracuja", "Maracujá"), ("bananna", "Banana"), ("banana prata", "Banana-prata"),
            ("umbu", "Umbu"), ("bacupari", "Bacupari"), ("araticun", "Araticum"), ("limaõ", "Limão"),
        ] {
            assert_eq!(name(typed), right, "{typed}");
        }
    }

    #[test]
    fn refuses_with_a_reason() {
        assert_eq!(name("perna"), "OtherThing");
        assert_eq!(name("alfaces"), "Wrong(\"é verdura\")");
        assert_eq!(name("xpto"), "NotListed");
        assert_eq!(name("  "), "Empty");
        assert_eq!(name("banana roxa"), "NotListed");
    }

    #[test]
    fn asks_when_it_can_be_two() {
        assert_eq!(name("cajo"), "Caju|Cajá");
    }

    #[test]
    fn spelling_questions_follow_the_dictionary() {
        let q: Question = serde_json::from_str(r#"{"id":"w","theme":"x","text":"","what":"","level":1,"reverse":false,"exact":true,"rule":"accent:^","why":"não leva circunflexo","answers":[["você",10,"","",""]],"tail":{"points":60,"names":""}}"#).unwrap();
        let j = Judge::new(&q, &[]);
        assert_eq!(j.judge("voce", &Small), Verdict::Accepted(Hit::Ranked(0)));
        assert_eq!(j.judge("avo", &Small), Verdict::Accepted(Hit::Word("avô".into())));
        assert_eq!(j.judge("casa", &Small), Verdict::Refused(Reason::Wrong("não leva circunflexo".into())));
        assert_eq!(j.judge("vose", &Small), Verdict::Refused(Reason::NotListed));
    }
}
