//! Dates and the calendar of the daily game.

use serde::{Deserialize, Serialize};

/// Days since 1970-01-01, in the local date of the PC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Day(pub i32);

const MONTHS: [&str; 12] =
    ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const WEEK: [&str; 7] = ["quinta", "sexta", "sábado", "domingo", "segunda", "terça", "quarta"];

impl Day {
    pub fn new(year: i32, month: u32, day: u32) -> Day {
        let y = if month <= 2 { year - 1 } else { year };
        let era = y.div_euclid(400);
        let of_era = y.rem_euclid(400);
        let of_year = (153 * ((month as i32 + 9) % 12) + 2) / 5 + day as i32 - 1;
        Day(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468)
    }

    pub fn ymd(self) -> (i32, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let d = z.rem_euclid(146_097);
        let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
        let of_year = d - (365 * y + y / 4 - y / 100);
        let m = (5 * of_year + 2) / 153;
        let month = if m < 10 { m + 3 } else { m - 9 };
        (y + era * 400 + i32::from(month <= 2), month as u32, (of_year - (153 * m + 2) / 5 + 1) as u32)
    }

    pub fn parse(s: &str) -> Option<Day> {
        let mut p = s.split('-').map(|n| n.parse::<i32>().ok());
        let (y, m, d) = (p.next()??, p.next()??, p.next()??);
        let day = Day::new(y, u32::try_from(m).ok()?, u32::try_from(d).ok()?);
        (day.ymd() == (y, m as u32, d as u32)).then_some(day)
    }

    /// "25 de dezembro"
    pub fn long(self) -> String {
        let (_, m, d) = self.ymd();
        format!("{d} de {}", MONTHS[m as usize - 1])
    }

    /// "25/12"
    pub fn short(self) -> String {
        let (_, m, d) = self.ymd();
        format!("{d:02}/{m:02}")
    }

    pub fn weekday(self) -> &'static str {
        WEEK[self.0.rem_euclid(7) as usize]
    }

    pub fn month_name(self) -> &'static str {
        MONTHS[self.ymd().1 as usize - 1]
    }
}

impl std::fmt::Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (y, m, d) = self.ymd();
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}

impl Serialize for Day {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Day::parse(&s).ok_or_else(|| serde::de::Error::custom("data inválida"))
    }
}

/// Written once by the data tool and only extended after that, so a day never changes its questions.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Calendar {
    pub start: Day,
    pub days: Vec<Vec<String>>,
}

impl Calendar {
    /// After the last day written, it starts over from the first.
    pub fn questions(&self, day: Day) -> Option<&[String]> {
        let i = usize::try_from(day.0 - self.start.0).ok()?;
        if self.days.is_empty() {
            return None;
        }
        Some(&self.days[i % self.days.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_and_comes_back() {
        assert_eq!(Day::new(1970, 1, 1).0, 0);
        assert_eq!(Day::new(2026, 12, 25).weekday(), "sexta");
        for n in -1000..60_000 {
            let (y, m, d) = Day(n).ymd();
            assert_eq!(Day::new(y, m, d), Day(n));
        }
        assert_eq!(Day::parse("2027-02-29"), None);
        assert_eq!(Day::parse("2028-02-29").map(|d| d.to_string()).as_deref(), Some("2028-02-29"));
        assert_eq!(Day::new(2026, 12, 31).0 + 1, Day::new(2027, 1, 1).0);
    }
}
