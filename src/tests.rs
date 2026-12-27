use super::*;
fn run(x: &mut App, a: &str) {
    let cmd = a.split('|').map(String::from).collect::<Vec<_>>();
    x.action(&cmd).unwrap();
    assert!(!x.page().is_empty(), "{a}");
}
pub(super) fn sample() -> App {
    let mut a = App::default();
    for s in [
        "init",
        "guest",
        "create",
        "saveclub|Kings",
        "saveplayer|Arun",
        "saveplayer|Bala",
        "saveplayer|Vijay",
        "saveplayer|Hari",
        "tab 1",
        "create",
        "saveclub|Hawks",
        "saveplayer|Ravi",
        "saveplayer|Kumar",
        "saveplayer|Ajay",
        "tab 0",
        "new",
        "setup|0|1|2|0|1|0",
        "order|0|0",
        "start|0|1|4",
    ] {
        run(&mut a, s)
    }
    a
}
fn score(a: &App) -> Score {
    a.d.games[0].score(0, &a.d.players)
}
#[test]
fn extras_and_undo() {
    let mut a = sample();
    for s in [
        "wide",
        "extra|0",
        "nb",
        "extra|4|0",
        "byes",
        "extra|1|1",
        "swap",
        "run 6",
        "card",
        "history",
        "back",
        "back",
    ] {
        run(&mut a, s)
    }
    let s = score(&a);
    assert_eq!(
        (s.total, s.balls, s.stats[&0].runs, s.stats[&4].con),
        (12, 2, 10, 11)
    );
    run(&mut a, "undo");
    assert_eq!(score(&a).total, 6);
    let json = serde_json::to_string(&a.d).unwrap();
    let d: Db = serde_json::from_str(&json).unwrap();
    assert_eq!(d.games[0].score(0, &d.players).total, 6)
}
#[test]
fn retire_runout() {
    let mut a = sample();
    for s in [
        "retire",
        "leave|0|0",
        "batterin 2",
        "wicket",
        "kind 3",
        "out|1|1|5",
        "batterin 0",
    ] {
        run(&mut a, s)
    }
    let s = score(&a);
    assert_eq!(s.pair, [0, 2]);
    assert_eq!(s.wickets, 1);
    assert_eq!(s.stats[&4].wk, 0);
    for s in [
        "retire",
        "leave|2|1",
        "batterin 3",
        "wicket",
        "kind 0",
        "out",
    ] {
        run(&mut a, s)
    }
    assert_eq!(a.page, "break");
    assert_eq!(score(&a).wickets, 3)
}
#[test]
fn over_chase_and_award() {
    let mut a = sample();
    for s in [
        "run 1",
        "run 0",
        "run 0",
        "run 0",
        "run 0",
        "run 0",
        "bowlin 6",
        "wicket",
        "kind 1",
        "out|5",
        "batterin 2",
        "finish",
        "start|4|5|1",
        "run 4",
    ] {
        run(&mut a, s)
    }
    assert_eq!(a.page, "result");
    assert!(a.page().contains("Best Bowler"));
    assert_eq!(
        best(&combined(&score(&a), &a.d.games[0].score(1, &a.d.players))),
        Some(6)
    );
    run(&mut a, "person 6");
    assert!(a.page().contains("Best Bowler × 1"));
    run(&mut a, "back");
    run(&mut a, "confirmundo");
    run(&mut a, "undo");
    assert_eq!(a.page, "score")
}
#[test]
fn economy() {
    let mut m = BTreeMap::new();
    for (i, del, con, wk) in [(0, 6, 10, 2), (1, 12, 13, 2), (2, 6, 1, 1)] {
        m.insert(
            i,
            Stat {
                bowled: true,
                del,
                con,
                wk,
                ..Default::default()
            },
        );
    }
    assert_eq!(best(&m), Some(1))
}
#[test]
fn profile_transfer() {
    let mut a = sample();
    for s in [
        "tab 1", "club 0", "remove 0", "change", "club 1", "add", "assign 0", "change|1",
        "person 0", "chart",
    ] {
        run(&mut a, s)
    }
    assert_eq!(a.d.players[0].team, Some(1));
    assert_eq!(a.d.games[0].squads[0][0], 0)
}
#[test]
fn twins() {
    let mut a = sample();
    for s in ["finish", "start|4|5|0", "finish"] {
        run(&mut a, s)
    }
    assert!(a.page().contains("Match tied"))
}
#[test]
fn solo() {
    let mut a = App::default();
    for s in [
        "init",
        "guest",
        "create",
        "saveclub|A",
        "saveplayer|P",
        "tab 1",
        "create",
        "saveclub|B",
        "saveplayer|Q",
        "tab 0",
        "new",
        "setup|0|1|1|1|0|0",
        "order|1|1",
        "start|0|1",
        "run 1",
        "wicket",
        "kind 0",
        "out",
        "start|1|0",
        "run 2",
    ] {
        run(&mut a, s)
    }
    assert_eq!(a.page, "result");
    assert!(a.page().contains("B won by 1 wicket"));
}
#[test]
fn durable_resume_and_practice() {
    let path = std::env::temp_dir().join(format!("crease-test-{}.json", std::process::id()));
    let mut a = sample();
    a.dispatch(&path, vec!["run 6".into()]);
    let bytes = std::fs::read(&path).unwrap();
    let mut b = App {
        d: serde_json::from_slice(&bytes).unwrap(),
        ..Default::default()
    };
    for s in [
        "init",
        "open 0",
        "tab 4",
        "practice",
        "stoppractice",
        "open 0",
    ] {
        b.dispatch(&path, vec![s.into()]);
    }
    assert_eq!(score(&b).total, 6);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    std::fs::remove_file(path).unwrap();
}

fn dots(a: &mut App) {
    for _ in 0..6 {
        run(a, "run 0")
    }
}
#[test]
fn no_repeat_even_unlimited() {
    let mut a = sample();
    a.d.games[0].overs = 4;
    dots(&mut a);
    assert!(!a.page().contains("data-a=\"bowlin 4\""));
    assert!(a.action(&["bowlin 4".into()]).is_err());
    run(&mut a, "bowlin 5");
    dots(&mut a);
    run(&mut a, "bowlin 4");
    assert_eq!(score(&a).bowler, 4);
    run(&mut a, "undo");
    assert_eq!(a.page, "bowler");
    assert!(a.action(&["bowlin 5".into()]).is_err());
}
#[test]
fn capped_bowling_and_wides() {
    let mut a = sample();
    for cmd in [
        "new",
        "setup|0|1|3|1|1|1",
        "order|0|0",
        "start|0|1|4",
        "wide",
        "extra|0",
        "wide",
        "extra|1",
        "wide",
        "extra|2",
    ] {
        run(&mut a, cmd)
    }
    let g = &a.d.games[1];
    let s = g.score(0, &a.d.players);
    assert_eq!((g.max_overs, s.balls, s.total), (1, 0, 6));
    assert_eq!(s.over, ["Wd1", "Wd2", "Wd3"]);
    dots(&mut a);
    run(&mut a, "bowlin 5");
    dots(&mut a);
    assert!(a.action(&["bowlin 4".into()]).is_err());
    assert!(a.action(&["bowlin 5".into()]).is_err());
    run(&mut a, "bowlin 6");
    dots(&mut a);
    assert_eq!(a.page, "break");
    run(&mut a, "start|4|5|2");
    dots(&mut a);
    run(&mut a, "bowlin 1");
}
#[test]
fn avoid_stranding_last_bowler() {
    let mut a = sample();
    a.d.games[0].overs = 6;
    a.d.games[0].max_overs = 2;
    dots(&mut a);
    run(&mut a, "bowlin 5");
    dots(&mut a);
    run(&mut a, "bowlin 4");
    dots(&mut a);
    assert!(a.action(&["bowlin 5".into()]).is_err());
    for i in [6, 5, 6] {
        run(&mut a, &format!("bowlin {i}"));
        dots(&mut a)
    }
    assert_eq!(a.page, "break")
}
#[test]
fn impossible_setup_and_custom() {
    let mut a = sample();
    run(&mut a, "new");
    assert!(a
        .action(
            &"setup|0|1|4|1|1|1"
                .split('|')
                .map(String::from)
                .collect::<Vec<_>>()
        )
        .is_err());
    run(&mut a, "setup|0|1|9|1|1|3|3");
    assert_eq!(a.draft.max_overs, 3);
}
#[test]
fn old_data_loads() {
    let mut a = sample();
    dots(&mut a);
    let mut data = serde_json::to_value(&a.d).unwrap();
    data["games"][0]
        .as_object_mut()
        .unwrap()
        .remove("max_overs");
    let db: Db = serde_json::from_value(data).unwrap();
    assert_eq!(db.games[0].max_overs, 0);
    assert_eq!(db.games[0].score(0, &db.players).balls, 6);
}
#[test]
fn coin_and_decision() {
    let mut a = sample();
    for flip in 0..2 {
        for call in 0..2 {
            for landed in 0..2 {
                let c = Coin {
                    flip,
                    caller: 1 - flip,
                    call,
                    face: landed,
                };
                assert_eq!(c.winner(), if call == landed { 1 - flip } else { flip })
            }
        }
    }
    for c in ["new", "setup|0|1|2|1|1|0", "flip|1|0"] {
        run(&mut a, c)
    }
    let winner = a.draft.toss;
    run(&mut a, "order|1");
    assert_eq!(a.draft.teams[1], winner);
}
#[test]
fn free_hit_and_stands() {
    let mut a = sample();
    for c in [
        "run 1",
        "nb",
        "extra|2|0",
        "wide",
        "extra|1",
        "nb",
        "extra|0|0",
        "wicket",
    ] {
        run(&mut a, c)
    }
    assert!(a.is_free());
    assert!(a.action(&["kind 0".into()]).is_err());
    run(&mut a, "kind 3");
    run(&mut a, "out|1|0|5");
    assert!(!a.is_free());
    run(&mut a, "batterin 2");
    run(&mut a, "run 4");
    let s = score(&a);
    assert_eq!(s.stands.len(), 2);
    assert_eq!(
        (s.stands[0].total, s.stands[0].balls, s.stands[0].runs),
        (6, 2, [1, 2])
    );
    assert_eq!(s.stands[1].total, 4);
    for _ in 0..3 {
        run(&mut a, "undo")
    }
    assert!(a.is_free());
    run(&mut a, "run 6");
    assert!(!a.is_free());
}
#[test]
fn super_over_repeat_and_resume() {
    let mut a = sample();
    for c in [
        "finish",
        "start|4|5|0",
        "finish",
        "super",
        "start|4|5|0",
        "run 1",
        "finish",
        "start|0|1|4",
        "run 1",
        "finish",
        "super",
        "start|0|1|4",
        "run 4",
        "wicket",
        "kind 0",
        "out",
        "batterin 2",
        "wicket",
        "kind 0",
        "out",
    ] {
        run(&mut a, c)
    }
    assert_eq!(a.page, "break");
    a.d = parse_backup(&serde_json::to_string(&a.d).unwrap()).unwrap();
    run(&mut a, "open 0");
    run(&mut a, "start|4|5|0");
    run(&mut a, "run 6");
    assert_eq!(a.page, "result");
    assert!(a.page().contains("Super Over 2"));
    assert_eq!(score(&a).total, 0);
    for c in [
        "poster",
        "back",
        "card",
        "period 0",
        "side 1",
        "period 1",
        "history",
        "back",
        "back",
        "confirmundo",
        "undo",
    ] {
        run(&mut a, c)
    }
    assert_eq!(a.page, "score");
    assert_eq!(a.d.games[0].result(&a.d), "In progress");
}
#[test]
fn invalid_backup_is_non_destructive() {
    let mut a = sample();
    run(&mut a, "light");
    let json = serde_json::to_string(&a.d).unwrap();
    assert!(parse_backup("not json").is_err());
    let mut bad = serde_json::to_value(&a.d).unwrap();
    bad["games"][0]["innings"][0]["open"][0] = serde_json::json!(900);
    assert!(parse_backup(&bad.to_string()).is_err());
    run(&mut a, "dark");
    run(&mut a, "tab 4");
    run(&mut a, "backup");
    run(&mut a, &format!("restoredata|{json}"));
    assert!(!a.d.light);
    run(&mut a, "replace");
    assert!(a.d.light);
    assert_eq!(a.d.players.len(), 7);
}
#[test]
fn stand_survives_strike_changes() {
    let mut a = sample();
    for cmd in [
        "run 1",
        "swap",
        "run 6",
        "retire",
        "leave|0|0",
        "batterin 3",
        "byes",
        "extra|2|0",
        "stands",
    ] {
        run(&mut a, cmd)
    }
    let s = score(&a);
    assert_eq!(s.stands.len(), 2);
    assert_eq!(s.stands[0].runs, [7, 0]);
    assert_eq!(s.stands[1].runs, [0, 0]);
    assert_eq!(s.stands[1].total, 2);
}
#[test]
fn split_and_history() {
    let mut a = sample();
    run(&mut a, "switch 5");
    for _ in 0..3 {
        run(&mut a, "run 1")
    }
    run(&mut a, "nb");
    run(&mut a, "extra|0|0");
    run(&mut a, "switch 4");
    assert!(score(&a).free_hit);
    for _ in 0..3 {
        run(&mut a, "run 0")
    }
    let t = score(&a);
    assert_eq!(t.overs[0].bowlers, [5, 4]);
    assert_eq!(t.overs[0].runs, 4);
    for i in [4, 5] {
        assert!(a.action(&[format!("bowlin {i}")]).is_err())
    }
    run(&mut a, "bowlin 6");
    assert!(a.page().contains("Over 1"));
    assert_eq!(t.stats[&5].del, 3);
    assert_eq!(t.stats[&4].del, 3);
    assert!(parse_backup(&serde_json::to_string(&a.d).unwrap()).is_ok())
}
#[test]
fn shared_bowler_bats() {
    let mut a = sample();
    a.d.games[0].squads[0].push(4);
    for c in ["run 1", "run 0", "run 0", "kind 0", "out", "batterin 4"] {
        run(&mut a, c)
    }
    assert_eq!(a.page, "changebowler");
    assert_eq!(score(&a).balls, 4);
    run(&mut a, "switch 5");
    run(&mut a, "run 4");
    run(&mut a, "run 0");
    assert_eq!(score(&a).stats[&4].runs, 4);
    assert_eq!(score(&a).stats[&4].wk, 1);
    assert!(parse_backup(&serde_json::to_string(&a.d).unwrap()).is_ok())
}
#[test]
fn last_player_and_late_partner() {
    let mut a = sample();
    a.d.games[0].last_man = true;
    for c in [
        "kind 0",
        "out",
        "batterin 2",
        "kind 0",
        "out",
        "batterin 3",
        "kind 0",
        "out",
        "run 1",
    ] {
        run(&mut a, c)
    }
    assert_eq!(score(&a).pair, [1, 1]);
    run(&mut a, &format!("join|0|{NONE}|Late|0"));
    assert_eq!(score(&a).pair, [1, 7]);
    run(&mut a, "run 2");
    assert!(parse_backup(&serde_json::to_string(&a.d).unwrap()).is_ok());
    run(&mut a, "undo");
    run(&mut a, "undo");
    assert_eq!(score(&a).pair, [1, 1]);
    run(&mut a, "kind 0");
    run(&mut a, "out");
    assert_eq!(a.page, "break")
}
#[test]
fn two_squads_one_player_and_private_photo() {
    let mut a = sample();
    for c in [
        "tab 1",
        "club 1",
        "add",
        "assign 0",
        "also|1",
        "person 0",
        "photoData|YWJj",
        "tab 0",
        "quick 0",
    ] {
        run(&mut a, c)
    }
    assert_eq!(a.page, "card");
    assert!(a.d.squad(0).contains(&0) && a.d.squad(1).contains(&0));
    assert!(!a.snapshot(0).contains("YWJj"));
    assert!(parse_backup(&a.snapshot(0)).is_ok());
    run(&mut a, "new");
    run(&mut a, "setup|0|1|3|1|1|0|3|1|1");
    assert!(a.draft.last_man);
    assert!(!a.draft.squads[1].contains(&0));
}
