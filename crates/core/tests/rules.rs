use std::collections::HashSet;

use cafundo_core::bank::{Bank, Pack, PackInfo, Question, Tier};
use cafundo_core::day::{Calendar, Day};
use cafundo_core::pick::{self, Luck, choose, guarded};
use cafundo_core::rule::Lexicon;
use cafundo_core::save::{Clock, Mode, Save, Shelf};
use cafundo_core::session::{Event, Phase, Session, new_match, share};

fn question(id: &str, theme: &str, level: u8) -> Question {
    serde_json::from_str(&format!(
        r#"{{"id":"{id}","theme":"{theme}","text":"Diga {id}","what":"","level":{level},"reverse":true,
        "answers":[["Banana",10,"","",""],["Uva",30,"","",""],["Morango",15,"","",""],["Caqui",60,"","",""],["Cambuci",85,"","",""],["Grumixama",100,"","",""]]}}"#
    ))
    .unwrap()
}

fn bank(n: usize) -> Bank {
    let questions = (0..n).map(|i| question(&format!("q{i}"), &format!("t{}", i % 9), (i % 3 + 1) as u8)).collect();
    Bank::new(vec![Pack { info: PackInfo { id: "gerais".into(), ..Default::default() }, questions, ..Default::default() }], Lexicon::default())
}

fn ids(b: &Bank) -> Vec<&str> {
    b.packs[0].questions.iter().take(7).map(|q| q.id.as_str()).collect()
}

fn play(b: &Bank, mode: Mode, inside_out: bool, answers: [&str; 7]) -> Session {
    let mut s = Session::new(new_match(b, mode, inside_out, &ids(b)), b, &[], Clock::Normal);
    for a in answers {
        assert_eq!(s.start_now(), Event::Started);
        if a.is_empty() {
            assert_eq!(s.tick(30.0, "", b), Event::TimeOut);
        } else {
            assert!(matches!(s.submit(a, b), Event::Accepted { .. }), "{a}");
        }
        s.next(b, &[]);
    }
    assert_eq!(s.phase, Phase::Over);
    s
}

#[test]
fn a_whole_match_both_ways() {
    let b = bank(7);
    let all = ["banana", "uva", "morango", "caqui", "cambuci", "grumixama", ""];
    assert_eq!(play(&b, Mode::Free, false, all).play.points(), 10 + 30 + 15 + 60 + 85 + 100);
    assert_eq!(play(&b, Mode::Free, true, all).play.points(), 100 + 74 + 56 + 43 + 33 + 26);
    assert_eq!(play(&b, Mode::Free, false, ["grumixama"; 7]).play.points(), 700);
    let text = share(&play(&b, Mode::Free, true, all).play, "Livre do avesso", 0);
    assert!(text.contains("332 de 700") && !text.to_lowercase().contains("banana"), "{text}");
}

#[test]
fn a_refused_answer_does_not_end_the_round() {
    let b = bank(7);
    let mut s = Session::new(new_match(&b, Mode::Free, false, &ids(&b)), &b, &[], Clock::Normal);
    assert_eq!(s.submit("banana", &b), Event::Nothing, "the clock has not started");
    s.start_now();
    assert!(matches!(s.submit("parafuso", &b), Event::Refused(_)));
    assert_eq!(s.phase, Phase::Typing);
    // What is in the field when the time ends still counts.
    assert!(matches!(s.tick(30.0, "caqui", &b), Event::Accepted { points: 60, .. }));
}

#[test]
fn closing_the_game_does_not_buy_time() {
    let b = bank(7);
    let mut s = Session::new(new_match(&b, Mode::Free, false, &ids(&b)), &b, &[], Clock::Normal);
    s.start_now();
    s.tick(20.0, "", &b);
    let back = Session::new(s.play.clone(), &b, &[], Clock::Normal);
    assert!((back.left - 5.0).abs() < 0.01);
    let daily = Session::new(new_match(&b, Mode::Daily(Day(1)), false, &ids(&b)), &b, &[], Clock::Off);
    assert_eq!(daily.left, 25.0, "the daily game always has a clock");
}

fn day_done(b: &Bank, save: &mut Save, day: Day) {
    save.arrive(day);
    let s = play(b, Mode::Daily(day), false, ["uva"; 7]);
    save.finish(&s.play, day);
    save.daily.insert(day.to_string(), s.play);
}

#[test]
fn streaks_midnight_and_a_clock_that_goes_back() {
    let b = bank(7);
    let mut save = Save::default();
    for d in 100..103 {
        day_done(&b, &mut save, Day(d));
    }
    assert_eq!((save.streak(Day(102)), save.streak(Day(103)), save.streak(Day(104))), (3, 3, 0));
    // Three days in the future and back: they stay played, but give no streak.
    for d in 103..106 {
        day_done(&b, &mut save, Day(d));
    }
    assert!(save.arrive(Day(102)));
    assert_eq!(save.streak(Day(102)), 3);
    assert_eq!(save.streak(Day(105)), 0);
    assert!(save.daily.contains_key(&Day(104).to_string()));
    assert_eq!(save.best_streak(), 3);
    assert!(!save.arrive(Day(103)));
}

#[test]
fn a_dispute_corrects_the_match_and_the_future() {
    let b = bank(7);
    let mut save = Save::default();
    let mut s = Session::new(new_match(&b, Mode::Free, false, &ids(&b)), &b, &[], Clock::Normal);
    s.start_now();
    s.submit("pitomba", &b);
    s.submit("banana", &b);
    s.next(&b, &[]);
    for _ in 0..6 {
        s.start_now();
        s.submit("uva", &b);
        s.next(&b, &[]);
    }
    save.finish(&s.play, Day(1));
    save.accept(&mut s.play, 0, 0, Tier::Deep, 85, Day(1));
    assert_eq!((s.play.points(), save.books["livre"].best, save.books["livre"].sum), (85 + 180, 265, 265));
    let mut again = Session::new(new_match(&b, Mode::Free, false, &ids(&b)), &b, &save.own, Clock::Normal);
    again.start_now();
    assert!(matches!(again.submit("Pitombas", &b), Event::Accepted { points: 85, .. }));
}

#[test]
fn the_free_game_varies_and_guards_the_daily_one() {
    let b = bank(300);
    let calendar = Calendar { start: Day(0), days: (0..40).map(|d| (0..7).map(|i| format!("q{}", d * 7 + i)).collect()).collect() };
    let guard = guarded(&calendar, Day(0));
    assert_eq!(guard.len(), 147);
    let (mut seen, mut luck) = (vec![], Luck(7));
    for _ in 0..15 {
        let got = choose(&b, "gerais", false, &seen, &guard, &mut luck);
        assert_eq!(got.iter().collect::<HashSet<_>>().len(), 7);
        for id in got {
            assert!(!guard.contains(id) && !seen.iter().any(|s| s == id), "{id} came back too soon");
            seen.push(id.to_owned());
        }
    }
}

/// Three lamps, a shorter fuse at each question, and no end while there is light.
#[test]
fn a_hole_with_no_bottom() {
    let b = bank(12);
    let mode = Mode::Endless("gerais".into());
    let mut luck = Luck(3);
    let pick = |played: &[String], luck: &mut Luck| pick::next(&b, "gerais", played, &[], &Default::default(), luck).unwrap().to_owned();
    let first = pick(&[], &mut luck);
    let mut s = Session::new(new_match(&b, mode.clone(), false, &[&first]), &b, &[], Clock::Off);
    assert_eq!(s.total, 50.0, "with no clock it would never end: it gives twice the time");
    s = Session::new(s.play, &b, &[], Clock::Normal);
    // Nothing, a relic, and then nothing until the end.
    let mut times = vec![];
    for n in 0.. {
        assert!(n < 40);
        times.push(s.total);
        s.start_now();
        if n == 1 {
            assert!(matches!(s.submit("grumixama", &b), Event::Accepted { points: 100, .. }));
        } else {
            assert_eq!(s.tick(60.0, "", &b), Event::TimeOut);
        }
        assert_eq!(s.play.lamps(), [2, 3, 2, 1, 0][n]);
        if s.play.lamps() > 0 {
            assert!(!s.play.done());
            let played: Vec<String> = s.play.rounds.iter().map(|r| r.question.clone()).collect();
            let id = pick(&played, &mut luck);
            assert!(!played.contains(&id), "nothing comes back so soon");
            s.add(&b, &id);
        }
        s.next(&b, &[]);
        if s.phase == cafundo_core::session::Phase::Over {
            break;
        }
    }
    assert_eq!(times, [25.0, 24.5, 24.0, 23.5, 23.0]);
    assert!(s.play.done());
    assert_eq!(s.play.points(), 100);
    // A match saved by an older version has no hole with no bottom, and an older version skips the one of now.
    let mut save = Save::default();
    save.finish(&s.play, Day(1));
    assert_eq!(save.books["infinito:gerais"].best, 100);
    let old: Save = serde_json::from_str("{}").unwrap();
    assert!(old.endless.is_none());
}

#[test]
fn progress_survives_a_broken_file() {
    let folder = std::env::temp_dir().join(format!("cafundo-test-{}", std::process::id()));
    let shelf = Shelf::new(&folder);
    let mut save = Save::default();
    save.see("q1");
    shelf.write(&save).unwrap();
    shelf.back_up().unwrap();
    save.see("q2");
    shelf.write(&save).unwrap();
    assert_eq!(shelf.load(), (save, false));
    std::fs::write(folder.join("progresso.json"), "{ half").unwrap();
    let (old, from_copy) = shelf.load();
    assert!(from_copy && old.seen == ["q1"]);
    assert!(folder.join("progresso-quebrado.json").exists());
    std::fs::remove_dir_all(folder).unwrap();
}
