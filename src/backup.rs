const BAD: &str = "Invalid Crease backup. Your data was not changed.";
fn parse_backup(json: &str) -> Result<Db, &'static str> {
    if json.len() > 32 * 1024 * 1024 {
        return Err("Backup exceeds 32 MB");
    }
    let d: Db = serde_json::from_str(json).map_err(|_| BAD)?;
    let valid = |s: &str| !s.trim().is_empty() && s.chars().count() <= 64;
    if d.teams.iter().any(|s| !valid(s))
        || d.players.iter().any(|p| {
            !valid_photo(&p.photo)
                || p.others.iter().any(|&i| i >= d.teams.len())
                || !valid(&p.name)
                || p.team.is_some_and(|t| t >= d.teams.len())
        })
    {
        return Err(BAD);
    }
    for game in &d.games {
        if game.super_over {
            return Err(BAD);
        }
        for n in 0..=game.rounds.len() {
            let g = game.period(n);
            if n > 0 {
                let prev = game.period(n - 1);
                if !g.super_over
                    || g.overs != 1
                    || !g.rounds.is_empty()
                    || prev.innings.len() != 2
                    || g.teams != [prev.teams[1], prev.teams[0]]
                    || prev.score(0, &d.players).total != prev.score(1, &d.players).total
                {
                    return Err(BAD);
                }
            }
            if g.teams[0] == g.teams[1]
                || g.teams.iter().any(|&i| i >= d.teams.len())
                || !g.teams.contains(&g.toss)
                || !(1..=1_000_000_000).contains(&g.overs)
                || g.max_overs > 1_000_000_000
                || g.nb > 1
                || g.wide > 1
                || !(1..=2).contains(&g.innings.len())
            {
                return Err(BAD);
            }
            if let Some(c) = &g.coin {
                if c.call > 1
                    || c.face > 1
                    || c.winner() != g.toss
                    || c.caller == c.flip
                    || !g.teams.contains(&c.flip)
                    || !g.teams.contains(&c.caller)
                {
                    return Err(BAD);
                }
            }
            let mut ids = std::collections::HashSet::new();
            for squad in &g.squads {
                ids.clear();
                if squad.is_empty()
                    || squad
                        .iter()
                        .any(|&i| i >= d.players.len() || !ids.insert(i))
                {
                    return Err(BAD);
                }
            }
            for (side, inn) in g.innings.iter().enumerate() {
                let bat = &g.squads[side];
                let bowl = &g.squads[1 - side];
                let [a, b, c] = inn.open;
                if !bat.contains(&a)
                    || !bat.contains(&b)
                    || !bowl.contains(&c)
                    || (a == b
                        && bat.len() > 1
                        && !inn.events.iter().any(|e| matches!(e, Event::Join(_))))
                {
                    return Err(BAD);
                }
                let target = if side == 0 {
                    N::MAX
                } else {
                    g.score(0, &d.players).total + 1
                };
                let mut score = Score {
                    waiting: inn
                        .events
                        .iter()
                        .filter_map(|e| {
                            if let Event::Join(i) = e {
                                Some(*i)
                            } else {
                                None
                            }
                        })
                        .collect(),
                    pair: [a, b],
                    bowler: c,
                    ..Default::default()
                };
                for i in [a, b] {
                    score.stats.entry(i).or_default().bat = true;
                }
                for e in &inn.events {
                    if score.done {
                        return Err(BAD);
                    }
                    let ready = !score.vacant() && !score.need_bowler;
                    let valid = match e {
                        Event::Ball {
                            kind,
                            r,
                            who,
                            helper,
                        } => {
                            ready
                                && *r <= 12
                                && matches!(
                                    kind.as_str(),
                                    "Run"
                                        | "Wd"
                                        | "Nb"
                                        | "B"
                                        | "Lb"
                                        | "NbB"
                                        | "NbLb"
                                        | "Bowled"
                                        | "Caught"
                                        | "LBW"
                                        | "Run out"
                                        | "Stumped"
                                        | "Hit wicket"
                                )
                                && (kind != "Run out" || score.pair.contains(who))
                                && (*helper == NONE || bowl.contains(helper))
                        }
                        Event::Retire(i, _) => ready && score.pair.contains(i),
                        Event::Batter(i) => score.vacant() && bat.contains(i) && score.eligible(*i),
                        Event::Bowler(i) => score.need_bowler && bowl.contains(i),
                        Event::Change(i) => g.change_ok(&score, side, *i),
                        Event::Join(i) => bat.contains(i),
                        Event::Swap => ready,
                        Event::End => true,
                    };
                    if !valid {
                        return Err(BAD);
                    }
                    score.apply(e, g, side, target, &d.players);
                }
                if n < game.rounds.len() && side == 1 && !score.done {
                    return Err(BAD);
                }
            }
        }
    }
    Ok(d)
}
