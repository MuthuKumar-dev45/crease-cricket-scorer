#[derive(Default)]
struct Over {
    bowlers: Vec<Id>,
    runs: N,
    wickets: N,
    end: String,
    lines: Vec<String>,
}
impl Score {
    fn over_list(&self, d: &Db, previous: bool) -> String {
        let mut out = String::new();
        for (i, o) in self.overs.iter().enumerate().rev() {
            if previous && i + 1 != self.balls as usize / 6 {
                continue;
            }
            let names = o
                .bowlers
                .iter()
                .map(|&id| d.name(id))
                .collect::<Vec<_>>()
                .join(" + ");
            let by = o
                .bowlers
                .iter()
                .map(|&id| {
                    let t = &self.stats[&id];
                    format!(
                        "{} · innings {}/{} ({})",
                        d.name(id),
                        t.wk,
                        t.con,
                        ov(t.del)
                    )
                })
                .collect::<Vec<_>>()
                .join("<br>");
            out+=&format!("<details class='glass overdetail'><summary>Over {} · {}<br><small>{} · {} · {}</small></summary><small>{by}</small>{}</details>",i+1,names,units(o.runs,"run"),units(o.wickets,"wicket"),o.end,o.lines.iter().map(|s|format!("<p>{}</p>",esc(s))).collect::<String>());
        }
        out
    }
}
impl Game {
    fn capped(&self, s: &Score, id: Id) -> bool {
        self.max_overs > 0
            && s.stats
                .get(&id)
                .is_some_and(|v| v.del >= self.max_overs * 6)
    }
    fn change_ok(&self, s: &Score, j: Id, id: Id) -> bool {
        let prev = (s.balls / 6)
            .checked_sub(1)
            .and_then(|i| s.overs.get(i as usize));
        self.squads[1 - j].contains(&id)
            && !s.done
            && !s.need_bowler
            && id != s.bowler
            && !s.pair.contains(&id)
            && !prev.is_some_and(|o| o.bowlers.contains(&id))
            && !self.capped(s, id)
    }
}
impl Db {
    fn memberships(&self, id: Id) -> String {
        let p = &self.players[id];
        let names = p
            .team
            .iter()
            .chain(&p.others)
            .map(|&t| self.team(t))
            .collect::<Vec<_>>();
        if names.is_empty() {
            "Unassigned".into()
        } else {
            names.join(" · ")
        }
    }
    fn photo(&self, i: Id) -> String {
        let p = &self.players[i];
        let img = if p.photo.is_empty() {
            format!(
                "<b class=avatar>{}</b>",
                esc(&p.name.chars().take(1).collect::<String>())
            )
        } else {
            format!("<img width=82 height=82 style='border-radius:50%' src='data:image/jpeg;base64,{}'>",p.photo)
        };
        format!(
            "<div class=center>{img}<br>{} {}</div>",
            tap("Choose photo", "photo"),
            if p.photo.is_empty() {
                String::new()
            } else {
                tap("Remove photo", "clearphoto")
            }
        )
    }
}
fn valid_photo(v: &str) -> bool {
    v.len() < 150000
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
}
impl App {
    fn bowl_view(&self, g: &Game, s: &Score, j: Id) -> String {
        let d = &self.d;
        let reason = if s.pair.contains(&s.bowler) {
            "Shared player is now batting"
        } else if g.capped(s, s.bowler) {
            "Bowler limit reached"
        } else if s.over.is_empty() {
            "Correct selection"
        } else {
            "Split this over"
        };
        sheet(
            "Change bowler",
            format!(
                "<h3>{reason}</h3><p>{} · {} legal balls left</p>",
                d.name(s.bowler),
                6 - s.balls % 6
            ) + &g.squads[1 - j]
                .iter()
                .filter(|&&i| g.change_ok(s, j, i))
                .map(|&i| line(&d.name(i), "Available", &format!("switch {i}")))
                .collect::<String>()
                + &row(&tap("+ Late player", "late"), &tap("Undo", "undo"))
                + &tap("End innings", "end"),
        )
    }
    fn late_view(&self, g: &Game) -> String {
        sheet(
            "Late arrival",
            sel(
                "Team",
                g.teams
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| (i, self.d.team(t))),
                0,
            ) + &sel(
                "Player",
                std::iter::once((NONE, "Create player".into()))
                    .chain((0..self.d.players.len()).map(|i| (i, self.d.name(i)))),
                NONE,
            ) + &input("Name for new player", "")
                + &choices("Membership", &["This match only", "Also join squad"], 0)
                + "<br>"
                + &mainb("Add player", "join"),
        )
    }
    fn sharing_view(&self) -> String {
        sheet("Live sharing","<div id=sharing><p>Share this match only. Anyone with the viewer link can see player names, scores and ball history. Photos stay private.</p>".to_owned()+&mainb("Start live sharing","publish")+"</div>")
    }
    fn snapshot(&self, i: Id) -> String {
        if self.real.is_some() || i >= self.d.games.len() {
            return "null".into();
        }
        let g = &self.d.games[i];
        let mut d = Db::default();
        d.games.push(g.clone());
        d.teams = self
            .d
            .teams
            .iter()
            .enumerate()
            .map(|(t, n)| {
                if g.teams.contains(&t) {
                    n.clone()
                } else {
                    "–".into()
                }
            })
            .collect();
        d.players = self
            .d
            .players
            .iter()
            .enumerate()
            .map(|(id, p)| Player {
                name: if g.squads.iter().any(|s| s.contains(&id))
                    || g.active().squads.iter().any(|s| s.contains(&id))
                {
                    p.name.clone()
                } else {
                    "–".into()
                },
                ..Default::default()
            })
            .collect();
        serde_json::to_string(&d).unwrap()
    }
    fn special(&mut self, cmd: &str, arg: Id, args: &[String]) -> Result<bool, &'static str> {
        let parse = |i: usize| {
            args.get(i)
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or("Missing selection")
        };
        match cmd {
            "remote" => {
                let data = parse_backup(&args[1])?;
                let remote = data.games.first().ok_or(BAD)?;
                let local = self.d.games.get_mut(arg).ok_or(BAD)?;
                if local.teams != remote.teams
                    || local.squads.iter().zip(&remote.squads).any(|(old, new)| {
                        !new.starts_with(old)
                            && !(old.starts_with(new)
                                && old[new.len()..].iter().all(|id| {
                                    local.innings.iter().any(|inn| {
                                        inn.events
                                            .iter()
                                            .any(|e| matches!(e,Event::Join(i) if i==id))
                                    })
                                }))
                    })
                {
                    return Err("Match changed. Review before syncing");
                }
                // Editor additions are append-only. Never assign a late arrival to
                // a local player ID created independently during the handoff.
                for i in remote
                    .squads
                    .iter()
                    .chain(remote.active().squads.iter())
                    .flatten()
                    .copied()
                {
                    if !local
                        .squads
                        .iter()
                        .chain(local.active().squads.iter())
                        .any(|s| s.contains(&i))
                        && i < self.d.players.len()
                        && self.d.players[i].name != data.players[i].name
                    {
                        return Err("Player conflict. Review before syncing");
                    }
                }
                self.d
                    .players
                    .extend(data.players.into_iter().skip(self.d.players.len()));
                *local = remote.clone();
                if self.game == arg
                    && matches!(
                        self.page.as_str(),
                        "score"
                            | "result"
                            | "break"
                            | "batter"
                            | "bowler"
                            | "changebowler"
                            | "sharing"
                            | "card"
                            | "history"
                    )
                {
                    self.resume()
                }
            }
            "photoData" | "clearphoto" => {
                let pic = args.get(1).cloned().unwrap_or_default();
                if !valid_photo(&pic) {
                    return Err("Invalid photo");
                }
                self.d.players[self.id].photo = pic
            }
            "also" => {
                let t = parse(1)?;
                let p = &mut self.d.players[self.id];
                if p.team == Some(t) || p.others.contains(&t) {
                    return Err("Already a member");
                }
                if p.team.is_none() {
                    p.team = Some(t)
                } else {
                    p.others.push(t)
                }
                self.club = t;
                self.root("teams");
                self.show("club")
            }
            "quick" => {
                self.game = arg;
                self.period = self.d.games[arg].rounds.len();
                self.side = self.d.games[arg].active().innings.len() - 1;
                self.show("card")
            }
            "changebowler" | "late" | "sharing" => self.show(cmd),
            "switch" => {
                let g = self.d.games[self.game].active();
                let j = g.innings.len() - 1;
                if !g.change_ok(&g.score(j, &self.d.players), j, arg) {
                    return Err("Unavailable bowler");
                }
                self.push(Event::Change(arg))
            }
            "join" => {
                let side = parse(1)?;
                let mut i = parse(2)?;
                let g = self.d.games[self.game].active_mut();
                let t = g.teams[side];

                if i == NONE {
                    let name = args[3].trim();
                    if name.is_empty() {
                        return Err("Enter a name");
                    }
                    i = self.d.players.len();
                    self.d.players.push(Player {
                        name: name.into(),
                        ..Default::default()
                    })
                }
                if g.squads[side].contains(&i) {
                    return Err("Already in this team");
                }
                if parse(4)? == 1 {
                    let p = &mut self.d.players[i];
                    if p.team.is_none() {
                        p.team = Some(t)
                    } else if p.team != Some(t) && !p.others.contains(&t) {
                        p.others.push(t)
                    }
                }
                g.squads[side].push(i);
                if g.innings.len() - 1 == side {
                    g.innings.last_mut().unwrap().events.push(Event::Join(i))
                }
                self.resume();
                self.msg = "Added to match".into()
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
impl Score {
    fn chart(&self) -> String {
        if self.overs.is_empty() {
            return String::new();
        }
        let peak = self.overs.iter().map(|o| o.runs).max().unwrap().max(1);
        let bars=self.overs.iter().enumerate().map(|(i,o)|format!("<div class=center style='min-width:30px;flex:1'><b>{}</b><div style='height:{}px;background:var(--m);border-radius:6px;margin:4px'></div><small>{}</small></div>",o.runs,4+o.runs*54/peak,i+1)).collect::<String>();
        card(format!("<div class=label>Runs by over</div><div style='display:flex;align-items:end;overflow:auto;margin-top:8px'>{bars}</div>"))
    }
}
