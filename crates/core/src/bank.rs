//! Questions, answers and packs, read from the data folder. A new pack is a new folder: nothing here names one.

use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::rule::Lexicon;
use crate::text;

pub const GENERAL: &str = "gerais";

/// Five steps of rarity, plus the answer that everybody takes for rare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Tier {
    #[serde(rename = "10")]
    Lid,
    #[serde(rename = "30")]
    Top,
    #[serde(rename = "60")]
    Middle,
    #[serde(rename = "85")]
    Deep,
    #[serde(rename = "100")]
    Bottom,
    #[serde(rename = "15")]
    Trap,
}

impl Tier {
    pub const STEPS: [Tier; 5] = [Tier::Lid, Tier::Top, Tier::Middle, Tier::Deep, Tier::Bottom];

    pub fn points(self) -> u32 {
        match self {
            Tier::Lid => 10,
            Tier::Top => 30,
            Tier::Middle => 60,
            Tier::Deep => 85,
            Tier::Bottom => 100,
            Tier::Trap => 15,
        }
    }

    pub fn from_points(n: u32) -> Option<Tier> {
        [Tier::Lid, Tier::Top, Tier::Middle, Tier::Deep, Tier::Bottom, Tier::Trap].into_iter().find(|t| t.points() == n)
    }

    /// Place in the scale; the trap sits among the common ones.
    pub fn index(self) -> usize {
        match self {
            Tier::Lid => 0,
            Tier::Top | Tier::Trap => 1,
            Tier::Middle => 2,
            Tier::Deep => 3,
            Tier::Bottom => 4,
        }
    }
}

/// In the file: `[name, points, "other; spellings", "what it is", source]`, from the most to the least remembered.
/// A spelling that starts with `?` serves more than one answer on purpose: the game asks which.
#[derive(Clone, Debug)]
pub struct Answer {
    pub name: String,
    pub tier: Tier,
    pub forms: Vec<String>,
    pub what: String,
    pub source: String,
}

impl<'de> Deserialize<'de> for Answer {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let (name, points, forms, what, source) = <(String, u32, String, String, String)>::deserialize(d)?;
        let tier = Tier::from_points(points).ok_or_else(|| serde::de::Error::custom(format!("{name}: {points} points")))?;
        let forms = forms.split(';').map(str::trim).filter(|f| !f.is_empty()).map(str::to_owned).collect();
        Ok(Self { name, tier, forms, what, source })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub name: String,
    pub url: String,
    pub date: String,
    pub license: String,
}

/// Right answers that nobody remembers and nobody celebrates: small towns, bent verbs. All worth the same.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Tail {
    pub points: u32,
    pub names: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Question {
    pub id: String,
    pub theme: String,
    pub text: String,
    /// What counts, in one line.
    pub what: String,
    /// 1 easy, 2 medium, 3 hard to have something to say.
    pub level: u8,
    /// Has one clear most obvious answer, so it can be played inside out.
    pub reverse: bool,
    /// How many answers are tied in first place.
    #[serde(default = "one")]
    pub tied: usize,
    /// About the word itself: only the right spelling counts.
    #[serde(default)]
    pub exact: bool,
    /// Foreign names: more slips are forgiven.
    #[serde(default)]
    pub foreign: bool,
    #[serde(default)]
    pub gender: bool,
    /// Words that may come before the answer and change nothing: "suco de", "rio".
    #[serde(default)]
    pub lead: Vec<String>,
    /// For questions about spelling: any word of the dictionary that follows it is right, see `rule`.
    #[serde(default)]
    pub rule: String,
    /// Said of a word that exists and breaks the rule.
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub sources: Vec<Source>,
    /// Common wrong answers and why.
    #[serde(default)]
    pub nope: Vec<(String, String)>,
    pub answers: Vec<Answer>,
    #[serde(default)]
    pub tail: Tail,
}

fn one() -> usize {
    1
}

impl Question {
    pub fn tail_names(&self) -> impl Iterator<Item = &str> {
        self.tail.names.split(';').map(str::trim).filter(|n| !n.is_empty())
    }

    pub fn tail_tier(&self) -> Tier {
        Tier::from_points(self.tail.points).unwrap_or(Tier::Middle)
    }
}

/// How the place changes for a pack: drawings from the folder `arte` of its own folder.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Decor {
    /// Colour of the pack, as #rrggbb.
    pub accent: String,
    /// PNG names, without extension, buried along the way. `icone.png` is always its mark.
    pub props: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct PackInfo {
    pub id: String,
    pub name: String,
    pub line: String,
    pub order: i32,
    pub decor: Decor,
}

#[derive(Clone, Debug, Default)]
pub struct Pack {
    pub info: PackInfo,
    pub folder: std::path::PathBuf,
    pub questions: Vec<Question>,
}

/// Everything the game knows, and the words that exist outside the lists.
#[derive(Default)]
pub struct Bank {
    pub packs: Vec<Pack>,
    pub words: Lexicon,
    /// Every answer of every question: things that exist.
    names: HashSet<String>,
}

impl Bank {
    /// Reads `gerais` and every folder of `pacotes`.
    pub fn load(data: &Path) -> Result<Bank, String> {
        let mut folders = vec![data.join(GENERAL)];
        if let Ok(list) = std::fs::read_dir(data.join("pacotes")) {
            folders.extend(list.flatten().map(|e| e.path()).filter(|p| p.join("pacote.json").is_file()));
        }
        let mut packs = std::thread::scope(|s| {
            let jobs: Vec<_> = folders.iter().map(|f| s.spawn(move || read_pack(f))).collect();
            jobs.into_iter().map(|j| j.join().map_err(|_| "leitura interrompida".to_owned())?).collect::<Result<Vec<_>, String>>()
        })?;
        packs[1..].sort_by(|a, b| (a.info.order, &a.info.id).cmp(&(b.info.order, &b.info.id)));
        let words = std::fs::read_to_string(data.join("palavras.txt")).unwrap_or_default();
        Ok(Bank::new(packs, Lexicon::unpack(&words)))
    }

    pub fn new(packs: Vec<Pack>, words: Lexicon) -> Bank {
        let names = packs.iter().flat_map(|p| &p.questions).flat_map(|q| &q.answers).map(|a| text::key(&a.name)).collect();
        Bank { packs, words, names }
    }

    pub fn pack(&self, id: &str) -> Option<&Pack> {
        self.packs.iter().find(|p| p.info.id == id)
    }

    pub fn question(&self, id: &str) -> Option<&Question> {
        self.packs.iter().flat_map(|p| &p.questions).find(|q| q.id == id)
    }

    pub fn pack_of(&self, id: &str) -> Option<&Pack> {
        self.packs.iter().find(|p| p.questions.iter().any(|q| q.id == id))
    }

    /// Something people really say, so it is not a slip of the finger for another thing.
    pub fn is_known(&self, typed: &str) -> bool {
        self.names.contains(&text::key(typed)) || self.words.find(typed).iter().any(|w| w.1)
    }
}

fn read_pack(folder: &Path) -> Result<Pack, String> {
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let info: PackInfo = serde_json::from_slice(&read(&folder.join("pacote.json"))?).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut files: Vec<_> = std::fs::read_dir(folder.join("perguntas"))
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut questions = vec![];
    for f in files {
        questions.extend(serde_json::from_slice::<Vec<Question>>(&read(&f)?).map_err(|e| format!("{}: {e}", f.display()))?);
    }
    Ok(Pack { info, folder: folder.to_owned(), questions })
}
