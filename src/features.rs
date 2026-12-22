#[derive(Clone, Serialize, Deserialize)]
struct Coin {
    flip: Id,
    caller: Id,
    call: Id,
    face: Id,
}
fn coin_face() -> Result<Id, &'static str> {
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut b = [0];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut b))
            .map_err(|_| "Could not toss. Try again.")?;
        Ok((b[0] & 1) as Id)
    }
    #[cfg(not(unix))]
    {
        use std::hash::{BuildHasher, Hasher};
        Ok((std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
            & 1) as Id)
    }
}
fn face(n: Id) -> &'static str {
    if n == 0 {
        "Heads"
    } else {
        "Tails"
    }
}
impl Coin {
    fn winner(&self) -> Id {
        if self.call == self.face {
            self.caller
        } else {
            self.flip
        }
    }
    fn description(&self, d: &Db) -> String {
        format!(
            "{} flipped · {} called {}<p>Landed on {} · {} won</p>",
            d.team(self.flip),
            d.team(self.caller),
            face(self.call),
            face(self.face),
            d.team(self.winner())
        )
    }
}
fn coin(tails: bool) -> String {
    format!("<div class='stage {}'><div class=coin><div class=heads>★<small>HEADS</small></div><div class=tails>♜<small>TAILS</small></div></div></div>",if tails{"reverse"}else{""})
}
impl App {
    fn is_free(&self) -> bool {
        let g = self.d.games[self.game].active();
        g.score(g.innings.len() - 1, &self.d.players).free_hit
    }
    fn coin_view(&self) -> String {
        let g = &self.draft;
        let d = &self.d;
        if self.page == "landed" {
            let c = g.coin.as_ref().unwrap();
            return head("Toss result")+&coin(c.face==1)+&hero(format!("<div class=center><div class=label>{}</div><h1>{} won</h1><p>{} called {}</p></div>",face(c.face),d.team(g.toss),d.team(c.caller),face(c.call))+&choices("Winner’s decision",&["Bat first","Bowl first"],0))+&mainb("Choose openers →","order");
        }
        head("Coin toss")+&coin(false)+&card(sel("Who flips?",g.teams.iter().map(|&i|(i,d.team(i))),g.teams[0]).replace("<select","<select id=flipper onchange='callerName.textContent=this.options[1-this.selectedIndex].text'")+&format!("<p><b id=callerName>{}</b> calls</p>",d.team(g.teams[1]))+"<input type=hidden id=callSide value=''>"+&grid(btn("Heads","call0","btn")+&btn("Tails","call1","btn"),2))+&mainb("Flip coin","flip")+&tap("Record a real toss instead","manual")
    }
    fn restore_preview(&self) -> String {
        let d = self.pending.as_ref().unwrap();
        head("Review backup")+&hero(format!("<h2>{} · {}</h2><p>{}</p>",units(d.teams.len() as N,"team"),units(d.players.len() as N,"player"),units(d.games.len() as N,"match")))+&card(format!("<h3>Replace current records?</h3><p>This replaces {} on this device. Save a backup first if you want to keep the current records.</p>",format!("{} and all local teams and players", units(self.d.games.len() as N,"match"))))+&b("Cancel","back")+"<br>"+&btn("Replace and restore","replace","btn warn")
    }
}
#[derive(Default)]
struct Stand {
    pair: [Id; 2],
    total: N,
    balls: N,
    runs: [N; 2],
    closed: bool,
}
impl Score {
    fn partnerships(&self, d: &Db) -> String {
        if self.pair[0] == self.pair[1] || self.stands.is_empty() {
            return String::new();
        }
        let mut view = String::new();
        for stand in self.stands.iter().rev() {
            let [a, b] = stand.pair;
            let [x, y] = stand.runs;
            let ratio = 100 * x / (x+y).max(1);
            view+=&format!("<div class=stand><b>{} + {}</b><h3>{} · {}</h3><div class=progress><div style='width:{ratio}%'></div></div><small>{} {x} · {} {y} · {}</small></div>",d.name(a),d.name(b),units(stand.total,"run"),units(stand.balls,"ball"),d.name(a),d.name(b),units(stand.total-x-y,"extra"))
        }
        card("<span class=label>Partnerships</span>".to_owned() + &view)
    }
}
fn period_name(n: usize) -> String {
    if n == 0 {
        "Match".into()
    } else {
        format!("Super Over {n}")
    }
}
impl Game {
    fn active(&self) -> &Self {
        self.rounds.last().unwrap_or(self)
    }
    fn active_mut(&mut self) -> &mut Self {
        if self.rounds.is_empty() {
            self
        } else {
            self.rounds.last_mut().unwrap()
        }
    }
    fn period(&self, n: usize) -> &Self {
        n.checked_sub(1)
            .and_then(|i| self.rounds.get(i))
            .unwrap_or(self)
    }
    fn awards(&self, d: &Db) -> BTreeMap<Id, Stat> {
        combined(&self.score(0, &d.players), &self.score(1, &d.players))
    }
    fn totals(&self, d: &Db) -> String {
        let mut s = String::new();
        for n in 0..=self.rounds.len() {
            let g = self.period(n);
            s += &h(&period_name(n));
            for i in 0..g.innings.len() {
                let t = g.score(i, &d.players);
                s += &row(
                    &d.team(g.teams[i]),
                    &format!("{}/{} ({})", t.total, t.wickets, ov(t.balls)),
                )
            }
        }
        s
    }
    fn poster(&self, d: &Db) -> String {
        let m = self.awards(d);
        let star = m
            .iter()
            .filter(|(_, v)| v.bowled || v.balls > 0 || v.runs > 0)
            .max_by_key(|(i, v)| (v.runs + 20 * v.wk, std::cmp::Reverse(**i)))
            .map(|(&i, t)| {
                format!(
                    "{} · {} · {} wk",
                    d.players[i].name,
                    units(t.runs, "run"),
                    t.wk
                )
            })
            .unwrap_or_default();
        let bowler = best(&m)
            .map(|i| {
                format!(
                    "{} · {}/{} · {} ov",
                    d.players[i].name,
                    m[&i].wk,
                    m[&i].con,
                    ov(m[&i].del)
                )
            })
            .unwrap_or_default();
        let scores = |g: &Game| {
            (0..2)
                .map(|i| {
                    let t = g.score(i, &d.players);
                    vec![
                        d.teams[g.teams[i]].clone(),
                        format!("{}/{} ({})", t.total, t.wickets, ov(t.balls)),
                    ]
                })
                .collect::<Vec<_>>()
        };
        let payload = serde_json::json!({"title":self.result(d),"scores":scores(self),"round":self.rounds.len(),"last":scores(self.active()),"star":star,"bowler":bowler});
        let encoded = esc(&payload.to_string()).replace('\'', "&#39;");
        head("Match poster")
            + &format!("<canvas id=poster width=1080 height=1350 data-match='{encoded}'></canvas>")
            + &grid(mainb("Share image", "share") + &b("Save PNG", "savepng"), 2)
            + "<small>Choose WhatsApp or another app from the Android share sheet.</small>"
    }
}
