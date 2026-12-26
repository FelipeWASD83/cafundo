//! Checks the data of the game: `check [data|typing|players FOLDER|blind FILE|calendar] [pack or question...]`.
//! With no command it runs `data` and `typing`. It ends with an error when something is wrong.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use cafundo_core::bank::{Bank, GENERAL, Pack, Question, Tier};
use cafundo_core::day::{Calendar, Day};
use cafundo_core::judge::{Hit, Judge, Verdict, World};
use cafundo_core::pick::{GUARDED_DAYS, Luck};
use cafundo_core::save::LAMPS;
use cafundo_core::score::{self, ROUNDS};
use cafundo_core::text::{exact_key, key, plain, slips};

/// A question of the daily game never comes back before this.
const LEAST_GAP: usize = 40;

/// `--gap=N` is only for trying the game while there are few questions.
fn least_gap() -> usize {
    std::env::args().find_map(|a| a.strip_prefix("--gap=").and_then(|n| n.parse().ok())).unwrap_or(LEAST_GAP)
}

/// Days written ahead: ten years.
const DAYS: usize = 3653;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data = std::env::var_os("CAFUNDO_DATA").map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"), PathBuf::from);
    let bank = match Bank::load(&data) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read the data: {e}");
            std::process::exit(2);
        }
    };
    let command = args.first().map_or("", String::as_str);
    let rest = args.get(1..).unwrap_or_default();
    let ok = match command {
        "data" => check_data(&bank, &data, rest),
        "typing" => typing(&bank, rest),
        "players" => players(&bank, Path::new(rest.first().expect("folder with what people said")), &rest[1..]),
        "blind" => blind(&bank, Path::new(rest.first().expect("file with the answers"))),
        "calendar" => calendar(&bank, &data),
        _ => check_data(&bank, &data, &args) & typing(&bank, &args),
    };
    std::process::exit(if ok { 0 } else { 1 });
}

fn chosen<'a>(bank: &'a Bank, which: &[String]) -> Vec<(&'a str, &'a Question)> {
    bank.packs
        .iter()
        .flat_map(|p| p.questions.iter().map(move |q| (p.info.id.as_str(), q)))
        .filter(|(p, q)| which.is_empty() || which.iter().any(|w| w == p || *w == q.id))
        .collect()
}

fn my_key(q: &Question, s: &str) -> String {
    if q.exact { exact_key(s) } else { key(s) }
}

fn check_data(bank: &Bank, data: &Path, which: &[String]) -> bool {
    let mut bad: Vec<String> = vec![];
    let mut ids: HashMap<&str, &str> = HashMap::new();
    let mut texts: HashMap<String, &str> = HashMap::new();
    for (pack, q) in chosen(bank, &[]) {
        if let Some(other) = ids.insert(&q.id, pack) {
            bad.push(format!("{}: same id in {other} and {pack}", q.id));
        }
        if let Some(other) = texts.insert(key(&q.text), &q.id) {
            bad.push(format!("{}: same question as {other}", q.id));
        }
    }
    let (mut answers, mut forms, mut tail) = (0, 0, 0);
    let mut reverse: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (pack, q) in chosen(bank, which) {
        let mut say = |t: String| bad.push(format!("{}: {t}", q.id));
        answers += q.answers.len();
        tail += q.tail_names().count();
        let r = reverse.entry(pack).or_default();
        r.0 += 1;
        r.1 += usize::from(q.reverse);
        if q.text.trim().is_empty() || q.what.trim().is_empty() {
            say("no text or no rule of what counts".into());
        }
        if q.answers.len() < 20 {
            say(format!("only {} answers", q.answers.len()));
        }
        if q.sources.is_empty() || q.sources.iter().any(|s| s.name.is_empty() || s.date.is_empty() || s.license.is_empty()) {
            say("list with no source, date or licence".into());
        }
        if !(1..=3).contains(&q.level) || q.tied == 0 || q.tied > q.answers.len() {
            say("level or tie out of range".into());
        }
        for t in Tier::STEPS {
            if !q.answers.iter().any(|a| a.tier == t) {
                say(format!("nothing worth {}", t.points()));
            }
        }
        if q.answers.iter().filter(|a| a.tier == Tier::Trap).count() > 1 {
            say("more than one trap".into());
        }
        if q.exact && q.rule.is_empty() && q.id != "verbo-ir" {
            say("question about spelling with no rule".into());
        }
        // The place must agree with the step; the last two mix, because 100 is about pride and not only about rarity.
        let mut last = 0;
        for a in q.answers.iter().filter(|a| a.tier != Tier::Trap) {
            let step = a.tier.index().min(3);
            if step < last {
                say(format!("“{}” is worth {} and comes after rarer ones", a.name, a.tier.points()));
            }
            last = last.max(step);
        }
        let mut owner: HashMap<String, (usize, bool)> = HashMap::new();
        for (n, a) in q.answers.iter().enumerate() {
            if a.tier == Tier::Bottom && a.source == "?" {
                say(format!("“{}” is worth 100 and nobody looked for a source", a.name));
            }
            let k = my_key(q, &a.name);
            if k.is_empty() {
                say(format!("“{}” cannot be typed", a.name));
            }
            if let Some((o, _)) = owner.insert(k, (n, true)) {
                say(format!("“{}” is in the list twice ({} and {})", a.name, q.answers[o].tier.points(), a.tier.points()));
            }
            if a.tier == Tier::Bottom && a.source.is_empty() {
                say(format!("“{}” is worth 100 and has no source", a.name));
            }
        }
        for (n, a) in q.answers.iter().enumerate() {
            for f in &a.forms {
                forms += 1;
                let shared = f.starts_with('?');
                match owner.get(&my_key(q, f)) {
                    Some((o, true)) if *o != n => say(format!("“{f}” of “{}” is the name of another answer", a.name)),
                    Some((o, false)) if *o != n && !shared => say(format!("“{f}” serves “{}” and “{}” without asking", a.name, q.answers[*o].name)),
                    Some(_) => {}
                    None => {
                        owner.insert(my_key(q, f), (n, false));
                    }
                }
            }
        }
    }
    // A question of a pack must not be a question of the general game wearing another text.
    let names: Vec<(&str, &str, HashSet<String>)> = chosen(bank, &[]).iter().map(|(p, q)| (*p, q.id.as_str(), q.answers.iter().take(60).map(|a| key(&a.name)).collect())).collect();
    for (n, a) in names.iter().enumerate() {
        for b in &names[n + 1..] {
            if a.0 != b.0 || a.0 == GENERAL {
                let both = a.2.intersection(&b.2).count();
                if both * 10 > a.2.len().min(b.2.len()) * 8 {
                    bad.push(format!("{} and {} have nearly the same answers ({both})", a.1, b.1));
                }
            }
        }
    }
    if which.is_empty() {
        bad.extend(check_calendar(bank, data));
        if bank.words.is_empty() {
            bad.push("no dictionary".into());
        }
    }
    for (p, (n, r)) in &reverse {
        println!("{p}: {n} questions, {r} also inside out");
        if which.is_empty() && *r < ROUNDS * 2 {
            bad.push(format!("{p}: only {r} questions for inside out"));
        }
    }
    println!("{answers} answers, {forms} other spellings, {tail} in the tails");
    report("data", &bad)
}

fn report(name: &str, bad: &[String]) -> bool {
    for b in bad.iter().take(200) {
        println!("  {b}");
    }
    println!("{name}: {}", if bad.is_empty() { "ok".to_owned() } else { format!("{} problems", bad.len()) });
    bad.is_empty()
}

fn read_calendar(data: &Path) -> Option<Calendar> {
    serde_json::from_str(&std::fs::read_to_string(data.join("calendario.json")).ok()?).ok()
}

fn check_calendar(bank: &Bank, data: &Path) -> Vec<String> {
    let Some(c) = read_calendar(data) else { return vec!["no calendar".into()] };
    let mut bad = vec![];
    let mut last: HashMap<&str, usize> = HashMap::new();
    for (n, day) in c.days.iter().enumerate() {
        let date = Day(c.start.0 + n as i32);
        if day.len() != ROUNDS {
            bad.push(format!("{date}: {} questions", day.len()));
        }
        let found: Vec<&Question> = day.iter().filter_map(|id| bank.pack(GENERAL).and_then(|p| p.questions.iter().find(|q| q.id == *id))).collect();
        if found.len() != day.len() {
            bad.push(format!("{date}: question that does not exist"));
        }
        let themes: HashSet<&str> = found.iter().map(|q| q.theme.as_str()).collect();
        if themes.len() < 5 {
            bad.push(format!("{date}: only {} themes", themes.len()));
        }
        for q in &found {
            if let Some(before) = last.insert(&q.id, n).filter(|b| n - b < least_gap()) {
                bad.push(format!("{date}: {} came back after {} days", q.id, n - before));
            }
        }
    }
    println!("calendar: {} days from {}", c.days.len(), c.start);
    bad
}

/// Days are only added at the end: the ones already written stay as they are.
fn calendar(bank: &Bank, data: &Path) -> bool {
    let Some(pack) = bank.pack(GENERAL) else { return false };
    let mut c = read_calendar(data).unwrap_or(Calendar { start: Day::new(2026, 12, 1), days: vec![] });
    let kept = if std::env::args().any(|a| a == "--again") { 0 } else { c.days.len() };
    c.days.truncate(kept);
    let mut luck = Luck(20_261_201);
    // Playing the general game must leave something: the guarded days hold a part of the questions.
    println!("{} questions, {} of them guarded at any time", pack.questions.len(), GUARDED_DAYS as usize * ROUNDS);
    let mut last: HashMap<&str, usize> = HashMap::new();
    for (n, day) in c.days.iter().enumerate() {
        for id in day {
            if let Some(q) = pack.questions.iter().find(|q| q.id == *id) {
                last.insert(&q.id, n);
            }
        }
    }
    let mut shuffled: Vec<&Question> = pack.questions.iter().collect();
    while c.days.len() < DAYS {
        let n = c.days.len();
        luck.shuffle(&mut shuffled);
        // The ones out for longest first, a little mixed so that the rounds never repeat the order.
        shuffled.sort_by_key(|q| last.get(q.id.as_str()).map_or(0, |l| l / 6 + 1));
        let mut day: Vec<&Question> = vec![];
        for strict in [true, false] {
            for q in &shuffled {
                let rested = last.get(q.id.as_str()).is_none_or(|l| n - l >= least_gap());
                let theme = day.iter().any(|d| d.theme == q.theme);
                let level = day.iter().filter(|d| d.level == q.level).count();
                if day.len() < ROUNDS && rested && !day.iter().any(|d| d.id == q.id) && !(theme && strict) && !(level >= 4 && strict) {
                    day.push(q);
                }
            }
        }
        if day.len() < ROUNDS {
            println!("not enough questions for a gap of {} days", least_gap());
            return false;
        }
        day.sort_by_key(|q| q.level);
        luck.shuffle(&mut day[1..]);
        for q in &day {
            last.insert(&q.id, n);
        }
        c.days.push(day.iter().map(|q| q.id.clone()).collect());
    }
    let rows: Vec<String> = c.days.iter().map(|d| serde_json::to_string(d).expect("plain text")).collect();
    let text = format!("{{\"start\": \"{}\", \"days\": [\n{}\n]}}\n", c.start, rows.join(",\n"));
    let done = std::fs::write(data.join("calendario.json"), text).is_ok();
    println!("{} days written", c.days.len() - kept);
    done
}

// ---------------------------------------------------------------- typing

const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];

fn neighbour(c: char, luck: &mut Luck) -> char {
    for r in ROWS {
        if let Some(i) = r.find(c) {
            let j = if i == 0 || (i + 1 < r.len() && luck.below(2) == 0) { i + 1 } else { i - 1 };
            return r.as_bytes()[j] as char;
        }
    }
    c
}

/// The same answer as people type it: these must always be taken.
fn careless(name: &str) -> Vec<String> {
    let bare = plain(name);
    let mut out = vec![name.to_lowercase(), name.to_uppercase(), bare.clone(), format!(" {bare} "), format!("{bare}."), bare.replace('-', " "), bare.replace(['-', ' ', '\''], "")];
    out.push(format!("{} {bare}", if bare.ends_with('a') { "a" } else { "o" }));
    out.retain(|t| !key(t).is_empty());
    out.dedup();
    out
}

fn apart(a: &str, b: &str) -> usize {
    slips(&key(a).chars().collect::<Vec<_>>(), &key(b).chars().collect::<Vec<_>>(), 4)
}

/// One finger out of place.
fn slip(bare: &str, luck: &mut Luck) -> String {
    let mut c: Vec<char> = bare.chars().collect();
    let at = 1 + luck.below(c.len().saturating_sub(2));
    match luck.below(4) {
        0 => {
            c.remove(at);
        }
        1 => c.insert(at, c[at]),
        2 if at + 1 < c.len() => c.swap(at, at + 1),
        _ => c[at] = neighbour(c[at], luck),
    }
    c.into_iter().collect()
}

fn typing(bank: &Bank, which: &[String]) -> bool {
    let qs = chosen(bank, which);
    let share = qs.len().div_ceil(8).max(1);
    let found: Vec<(usize, usize, usize, usize, usize, Vec<String>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = qs.chunks(share).map(|part| s.spawn(move || part.iter().map(|(_, q)| typing_one(bank, q)).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a check broke")).collect()
    });
    let sum = |f: fn(&(usize, usize, usize, usize, usize, Vec<String>)) -> usize| found.iter().map(f).sum::<usize>();
    let (clean, slips, taken, asked, near) = (sum(|f| f.0), sum(|f| f.1), sum(|f| f.2), sum(|f| f.3), sum(|f| f.4));
    println!("{clean} answers typed without care, {slips} with one slip: {:.1}% taken, {:.1}% asked, {near} real words that look like answers", 100.0 * taken as f64 / slips.max(1) as f64, 100.0 * asked as f64 / slips.max(1) as f64);
    let bad: Vec<String> = found.into_iter().flat_map(|f| f.5).collect();
    report("typing", &bad) && taken + asked >= slips * 9 / 10
}

fn typing_one(bank: &Bank, q: &Question) -> (usize, usize, usize, usize, usize, Vec<String>) {
    let j = Judge::new(q, &[]);
    let mut luck = Luck(q.id.bytes().fold(7, |a, b| a * 31 + u64::from(b)));
    let (mut clean, mut slipped, mut taken, mut asked, mut near, mut bad) = (0, 0, 0, 0, 0, vec![]);
    for (n, a) in q.answers.iter().enumerate() {
        for t in std::iter::once(&a.name).chain(a.forms.iter().filter(|f| !f.starts_with('?'))).flat_map(|f| careless(f)) {
            // In questions about spelling the accents may be left out, the letters may not change.
            if q.exact && exact_key(&t) != exact_key(&a.name) {
                continue;
            }
            clean += 1;
            match j.judge(&t, bank) {
                Verdict::Accepted(Hit::Ranked(i)) if i == n => {}
                // "Rio Preto" is a town and what people call another one: asking is right.
                Verdict::Unsure(l) if l.contains(&Hit::Ranked(n)) && l.iter().any(|h| key(j.name(q, h)) == key(&t)) => {}
                v => bad.push(format!("{}: “{t}” should be “{}” and was {}", q.id, a.name, tell(&j, q, &v))),
            }
        }
        if q.exact || n >= 90 {
            continue;
        }
        let bare = plain(&a.name);
        if key(&bare).len() >= 6 {
            for _ in 0..3 {
                let t = slip(&bare, &mut luck);
                if key(&t) == key(&bare) {
                    continue;
                }
                slipped += 1;
                match j.judge(&t, bank) {
                    Verdict::Accepted(Hit::Ranked(i)) if i == n => taken += 1,
                    Verdict::Unsure(list) if list.contains(&Hit::Ranked(n)) => asked += 1,
                    Verdict::Accepted(h) if apart(&t, j.name(q, &h)) > apart(&t, &a.name) && cafundo_core::text::fold(j.name(q, &h), q.gender) != cafundo_core::text::fold(&t, q.gender) && !std::iter::once(&q.answers[ranked(&h)].name).chain(&q.answers[ranked(&h)].forms).any(|f| cafundo_core::text::fold(f, q.gender) == cafundo_core::text::fold(&t, q.gender)) => {
                        // Became another answer that is not what was written.
                        bad.push(format!("{}: “{t}”, a slip of “{}”, was taken as “{}”", q.id, a.name, j.name(q, &h)));
                    }
                    _ => {}
                }
            }
        }
        // Real words one letter away from a right answer are other things.
        if a.name.contains([' ', '-']) || a.name.chars().count() < 4 {
            continue;
        }
        for t in one_letter_away(&key(&a.name)) {
            if !bank.words.find(&t).iter().any(|w| w.1) || !World::is_known(bank, &t) {
                continue;
            }
            near += 1;
            if let Verdict::Accepted(Hit::Ranked(i)) = j.judge(&t, bank) {
                let same = |s: &str| {
                    let bare = |k: &str| q.lead.iter().any(|l| k.strip_prefix(key(l).as_str()).is_some_and(|r| cafundo_core::text::fold(r, q.gender) == cafundo_core::text::fold(&t, q.gender)));
                    cafundo_core::text::fold(s, q.gender) == cafundo_core::text::fold(&t, q.gender) || key(s) == key(&t) || bare(&key(s))
                };
                let right = std::iter::once(&q.answers[i].name).chain(&q.answers[i].forms).any(|f| same(f));
                if !right {
                    bad.push(format!("{}: “{t}” is another word and was taken as “{}”", q.id, q.answers[i].name));
                }
            }
        }
    }
    (clean, slipped, taken, asked, near, bad)
}

fn ranked(h: &Hit) -> usize {
    if let Hit::Ranked(i) = h { *i } else { 0 }
}

fn one_letter_away(k: &str) -> Vec<String> {
    let c: Vec<char> = k.chars().collect();
    let mut out = vec![];
    for i in 0..c.len() {
        for l in 'a'..='z' {
            if l != c[i] {
                let mut t = c.clone();
                t[i] = l;
                out.push(t.into_iter().collect());
            }
        }
        let mut t = c.clone();
        t.remove(i);
        out.push(t.into_iter().collect());
    }
    out
}

fn tell(j: &Judge, q: &Question, v: &Verdict) -> String {
    match v {
        Verdict::Accepted(h) => format!("taken as “{}”", j.name(q, h)),
        Verdict::Unsure(l) => format!("asked: {}", l.iter().map(|h| j.name(q, h)).collect::<Vec<_>>().join(", ")),
        Verdict::Refused(r) => format!("refused: {r:?}"),
    }
}

// ---------------------------------------------------------------- answers of somebody who has not seen the lists

/// `{"question": ["answer", ...]}`: prints, as JSON, what was refused and why, and how many were taken.
fn blind(bank: &Bank, file: &Path) -> bool {
    let text = std::fs::read_to_string(file).expect("file with the answers");
    let all: BTreeMap<String, Vec<String>> = serde_json::from_str(&text).expect("{question: [answers]}");
    let mut out = serde_json::Map::new();
    for (id, answers) in &all {
        let Some(q) = bank.question(id) else { continue };
        let j = Judge::new(q, &[]);
        let (mut taken, mut places, mut refused) = (0, vec![], vec![]);
        for a in answers {
            match j.judge(a, bank) {
                Verdict::Refused(r) => refused.push(serde_json::json!([a, format!("{r:?}")])),
                v => {
                    taken += 1;
                    let h = match &v {
                        Verdict::Accepted(h) => h,
                        Verdict::Unsure(l) => &l[0],
                        Verdict::Refused(_) => unreachable!(),
                    };
                    places.push(serde_json::json!([a, j.name(q, h), if let Hit::Ranked(i) = h { *i as i64 } else { -1 }, j.tier(q, h).points()]));
                }
            }
        }
        out.insert(id.clone(), serde_json::json!({ "taken": taken, "refused": refused, "places": places }));
    }
    println!("{}", serde_json::to_string(&out).expect("plain data"));
    true
}

// ---------------------------------------------------------------- players

#[derive(Clone, Copy, Debug, PartialEq)]
enum Skill {
    Weak,
    Common,
    Strong,
}

/// Matches played with what simulated people really said: the weak one writes the first thing that comes, the common one
/// tries to be rare once, the strong one thinks of what several people would say and takes the best.
fn players(bank: &Bank, folder: &Path, which: &[String]) -> bool {
    let mut luck = Luck(99);
    let mut ok = true;
    println!("{:12} {:8} {:>16} {:>16}   {}", "", "", "normal", "inside out", "endless: questions, points (middle, best tenth)");
    for pack in &bank.packs {
        if !which.is_empty() && !which.contains(&pack.info.id) {
            continue;
        }
        let mut said: Said = HashMap::new();
        for q in &pack.questions {
            let Ok(text) = std::fs::read_to_string(folder.join(format!("{}.json", q.id))) else { continue };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
            let list = |v: &serde_json::Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(str::to_owned)).collect() };
            said.insert(&q.id, (v["fast"].as_array().into_iter().flatten().map(list).collect(), list(&v["smart"])));
        }
        let judges: HashMap<&str, Judge> = pack.questions.iter().map(|q| (q.id.as_str(), Judge::new(q, &[]))).collect();
        for skill in [Skill::Weak, Skill::Common, Skill::Strong] {
            let mut cells = vec![];
            for inside_out in [false, true] {
                let pool: Vec<&Question> = pack.questions.iter().filter(|q| (!inside_out || q.reverse) && said.get(q.id.as_str()).is_some_and(|s| !s.0.is_empty() && !s.1.is_empty())).collect();
                if pool.len() < ROUNDS {
                    cells.push("few".to_owned());
                    continue;
                }
                let mut totals: Vec<u32> = (0..4000)
                    .map(|_| {
                        (0..ROUNDS)
                            .map(|_| {
                                let q = pool[luck.below(pool.len())];
                                let (fast, smart) = &said[q.id.as_str()];
                                round(bank, q, &judges[q.id.as_str()], fast, smart, skill, inside_out, &mut luck)
                            })
                            .sum()
                    })
                    .collect();
                totals.sort_unstable();
                let mean = totals.iter().sum::<u32>() / totals.len() as u32;
                let full = totals.iter().filter(|t| **t == score::MOST).count();
                cells.push(format!("{mean} ({}-{}) {:.2}%", totals[200], totals[3800], full as f32 / 40.0));
                if skill == Skill::Common && !(250..=500).contains(&mean) {
                    ok = false;
                }
            }
            cells.push(endless(bank, pack, &said, &judges, skill, &mut luck));
            println!("{:12} {:8} {:>16} {:>16}   {}", pack.info.id, format!("{skill:?}"), cells[0], cells[1], cells[2]);
        }
    }
    println!("players: {} (mean, 5% to 95%, share of 700)", if ok { "ok" } else { "the common one is out of the middle" });
    ok
}

/// Lists said fast and the rare ones, for each question.
type Said<'a> = HashMap<&'a str, (Vec<Vec<String>>, Vec<String>)>;

/// The hole with no bottom. Besides a refused answer, there is the hurry: a guess of 6% of rounds with nothing written with the
/// whole fuse, and 1% more for each half second lost. It is only there to see that a match lasts neither two minutes nor two hours.
fn endless(bank: &Bank, pack: &Pack, said: &Said, judges: &HashMap<&str, Judge>, skill: Skill, luck: &mut Luck) -> String {
    let pool: Vec<&Question> = pack.questions.iter().filter(|q| said.get(q.id.as_str()).is_some_and(|s| !s.0.is_empty() && !s.1.is_empty())).collect();
    if pool.is_empty() {
        return "few".into();
    }
    let mut runs: Vec<(u32, u32)> = (0..500)
        .map(|_| {
            let (mut lamps, mut count, mut points) = (LAMPS, 0u32, 0u32);
            while lamps > 0 && count < 2000 {
                let q = pool[luck.below(pool.len())];
                let (fast, smart) = &said[q.id.as_str()];
                let hurry = 0.06 + 0.01 * (count.min(30) as f32);
                let got = if luck.unit() < hurry { 0 } else { round(bank, q, &judges[q.id.as_str()], fast, smart, skill, false, luck) };
                count += 1;
                points += got;
                lamps = if got == 0 { lamps - 1 } else if got == 100 { (lamps + 1).min(LAMPS) } else { lamps };
            }
            (count, points)
        })
        .collect();
    runs.sort_unstable();
    let points = |share: usize| {
        let mut all: Vec<u32> = runs.iter().map(|r| r.1).collect();
        all.sort_unstable();
        all[all.len() * share / 100]
    };
    format!("{} {} {}", runs[runs.len() / 2].0, points(50), points(90))
}

#[allow(clippy::too_many_arguments)]
fn round(bank: &Bank, q: &Question, j: &Judge, fast: &[Vec<String>], smart: &[String], skill: Skill, inside_out: bool, luck: &mut Luck) -> u32 {
    let value = |a: &str| match j.judge(a, bank) {
        Verdict::Accepted(h) => score::points(q, &h, j.tier(q, &h), inside_out),
        Verdict::Unsure(l) => score::points(q, &l[0], j.tier(q, &l[0]), inside_out),
        Verdict::Refused(_) => 0,
    };
    let row = &fast[luck.below(fast.len())];
    if !inside_out {
        return match skill {
            Skill::Weak => row.iter().map(|a| value(a)).find(|v| *v > 0).unwrap_or(0),
            Skill::Common => {
                let v = value(&smart[luck.below(smart.len())]);
                // Refused: there is still time to write the last thing of the first list.
                if v > 0 { v } else { row.iter().rev().map(|a| value(a)).find(|v| *v > 0).unwrap_or(0) }
            }
            Skill::Strong => (0..4).map(|_| value(&smart[luck.below(smart.len())])).max().unwrap_or(0),
        };
    }
    match skill {
        // Whatever comes, not what everybody says.
        Skill::Weak => row.get(luck.below(row.len())).map_or(0, |a| value(a)),
        // In a hurry, one of the first two things that come.
        Skill::Common => row.iter().skip(luck.below(2.min(row.len().max(1)))).map(|a| value(a)).find(|v| *v > 0).unwrap_or(0),
        Skill::Strong => {
            let mut votes: HashMap<String, usize> = HashMap::new();
            for _ in 0..7 {
                if let Some(a) = fast[luck.below(fast.len())].first() {
                    *votes.entry(key(a)).or_default() += 1;
                }
            }
            votes.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map_or(0, |(a, _)| value(&a))
        }
    }
}
