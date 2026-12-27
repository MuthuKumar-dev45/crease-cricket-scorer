use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
type Id = usize;
type N = u64;
const NONE: Id = usize::MAX;
#[derive(Clone, Serialize, Deserialize, Default)]
struct Player {
    name: String,
    team: Option<Id>,
    #[serde(default)]
    others: Vec<Id>,
    #[serde(default)]
    photo: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
struct Db {
    #[serde(default)]
    light: bool,
    guest: bool,
    hide_chart: bool,
    teams: Vec<String>,
    players: Vec<Player>,
    games: Vec<Game>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
struct Game {
    #[serde(default)]
    last_man: bool,
    #[serde(default)]
    rounds: Vec<Game>,
    #[serde(default)]
    super_over: bool,
    #[serde(default)]
    coin: Option<Coin>,
    #[serde(default)]
    max_overs: N,
    teams: [Id; 2],
    squads: [Vec<Id>; 2],
    overs: N,
    wide: N,
    nb: N,
    toss: Id,
    innings: Vec<Innings>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
struct Innings {
    open: [Id; 3],
    events: Vec<Event>,
}
#[derive(Clone, Serialize, Deserialize)]
enum Event {
    Change(Id),
    Join(Id),
    Swap,
    Bowler(Id),
    Batter(Id),
    Retire(Id, bool),
    End,
    Ball {
        kind: String,
        r: N,
        who: Id,
        helper: Id,
    },
}
#[derive(Default, Clone)]
struct Stat {
    runs: N,
    balls: N,
    four: N,
    six: N,
    con: N,
    del: N,
    wk: N,
    maid: N,
    out: String,
    bat: bool,
    bowled: bool,
}
#[derive(Default)]
struct Score {
    overs: Vec<Over>,
    waiting: Vec<Id>,
    free_hit: bool,
    stands: Vec<Stand>,
    total: N,
    balls: N,
    wickets: N,
    extras: [N; 4],
    pair: [Id; 2],
    bowler: Id,
    stats: BTreeMap<Id, Stat>,
    over: Vec<String>,
    log: Vec<String>,
    need_bowler: bool,
    done: bool,
    over_cost: N,
}
fn ov(b: N) -> String {
    format!("{}.{}", b / 6, b % 6)
}
fn rate(n: N, b: N) -> String {
    if b == 0 {
        "–".into()
    } else {
        format!("{:.2}", n as f64 / b as f64)
    }
}
impl Score {
    fn vacant(&self) -> bool {
        self.pair.contains(&NONE)
    }
    fn eligible(&self, i: Id) -> bool {
        !self.waiting.contains(&i)
            && !self.pair.contains(&i)
            && self
                .stats
                .get(&i)
                .is_none_or(|s| s.out.is_empty() || s.out == "Retired")
    }
    fn leave(&mut self, id: Id, reason: &str) {
        let Some(idx) = self.pair.iter().position(|&x| x == id) else {
            return;
        };
        self.stats.entry(id).or_default().out = reason.into();
        if let Some(last) = self.stands.last_mut() {
            last.closed = true
        }
        self.pair[idx] = NONE;
        if reason != "Retired" {
            self.wickets += 1
        }
    }
    fn apply(&mut self, e: &Event, g: &Game, side: usize, target: N, p: &[Player]) {
        let name = |i: Id| p.get(i).map(|x| x.name.as_str()).unwrap_or("–");
        match e {
            Event::Join(i) => {
                self.waiting.retain(|v| v != i);
                if self.pair[0] == self.pair[1] && g.squads[side].contains(i) {
                    self.pair[1] = *i;
                    self.stats.entry(*i).or_default().bat = true;
                    self.stands.push(Stand {
                        pair: self.pair,
                        ..Default::default()
                    })
                }
            }
            Event::Change(i) => {
                self.bowler = *i;
                self.log.push(format!("Bowler changed to {}", name(*i)))
            }
            Event::Swap => {
                self.pair.swap(0, 1);
                self.log.push("Ends swapped".into())
            }
            Event::Bowler(i) => {
                self.bowler = *i;
                self.need_bowler = false;
                self.over.clear();
                self.log.push(format!("Bowling · {}", name(*i)))
            }
            Event::Batter(i) => {
                if let Some(slot) = self.pair.iter_mut().find(|v| **v == NONE) {
                    *slot = *i;
                    let st = self.stats.entry(*i).or_default();
                    st.bat = true;
                    st.out.clear();
                    self.stands.push(Stand {
                        pair: self.pair,
                        ..Default::default()
                    });
                    self.log.push(format!("In · {}", name(*i)))
                }
            }
            Event::Retire(i, out) => {
                let reason = if *out { "Retired out" } else { "Retired" };
                self.leave(*i, reason);
                self.log.push(format!("{} · {}", name(*i), reason))
            }
            Event::End => self.done = true,
            Event::Ball {
                kind,
                r,
                who,
                helper,
            } => {
                let k = kind.as_str();
                if self.over.is_empty() {
                    self.overs.push(Over::default())
                }
                let striker = self.pair[0];
                let bowler = self.bowler;
                let legal = !matches!(k, "Wd" | "Nb" | "NbB" | "NbLb");
                let free = self.free_hit;
                if legal {
                    self.free_hit = false
                } else if k != "Wd" {
                    self.free_hit = true
                }
                let penalty = match k {
                    "Wd" => g.wide,
                    "Nb" | "NbB" | "NbLb" => g.nb,
                    _ => 0,
                };
                let bat = if matches!(k, "Run" | "Nb" | "Run out") {
                    *r
                } else {
                    0
                };
                let cost = if k == "Wd" {
                    penalty + r
                } else {
                    bat + penalty
                };
                match k {
                    "Wd" => self.extras[0] += penalty + r,
                    "Nb" | "NbB" | "NbLb" => self.extras[1] += penalty,
                    _ => {}
                }
                match k {
                    "B" | "NbB" => self.extras[2] += r,
                    "Lb" | "NbLb" => self.extras[3] += r,
                    _ => {}
                }
                if self.stands.last().is_none_or(|x| x.closed) {
                    self.stands.push(Stand {
                        pair: self.pair,
                        ..Default::default()
                    })
                }
                let stand = self.stands.last_mut().unwrap();
                stand.total += penalty + r;
                stand.balls += legal as N;
                stand.runs[usize::from(stand.pair[0] != striker)] += bat;
                self.total += penalty + r;
                self.balls += legal as N;
                let s = self.stats.entry(striker).or_default();
                s.runs += bat;
                s.balls += (k != "Wd") as N;
                s.four += (bat == 4) as N;
                s.six += (bat == 6) as N;
                let t = self.stats.entry(bowler).or_default();
                t.bowled = true;
                t.con += cost;
                t.del += legal as N;
                self.over_cost += cost;
                let wicket = matches!(
                    k,
                    "Caught" | "Bowled" | "Stumped" | "LBW" | "Hit wicket" | "Run out"
                );
                if wicket && k != "Run out" {
                    t.wk += 1
                }
                if legal && self.balls % 6 == 0 {
                    t.maid += (self.over_cost == 0
                        && self
                            .overs
                            .last()
                            .unwrap()
                            .bowlers
                            .iter()
                            .all(|i| *i == bowler)) as N;
                    self.over_cost = 0;
                    self.need_bowler = true
                }
                let label = match k {
                    "Run" => r.to_string(),
                    _ if wicket => {
                        if *r > 0 {
                            format!("W+{r}")
                        } else {
                            "W".into()
                        }
                    }
                    _ => format!("{k}{}", penalty + r),
                };
                let mut detail = label.clone();
                if wicket {
                    let id = if k == "Run out" { *who } else { striker };
                    let reason = match k {
                        "Run out" => format!("Run out ({})", name(*helper)),
                        "Caught" | "Stumped" => {
                            format!("{k} · {} b {}", name(*helper), name(bowler))
                        }
                        _ => format!("{k} · {}", name(bowler)),
                    };
                    detail = format!("{label} · {} {reason}", name(id));
                    self.leave(id, &reason)
                }
                if r % 2 == 1 {
                    self.pair.swap(0, 1)
                }
                if self.need_bowler {
                    self.pair.swap(0, 1)
                }
                if free {
                    detail = format!("Free hit · {detail}")
                }
                let last = self.overs.last_mut().unwrap();
                if !last.bowlers.contains(&bowler) {
                    last.bowlers.push(bowler)
                }
                last.runs += penalty + r;
                last.wickets += wicket as N;
                last.end = format!("{}/{}", self.total, self.wickets);
                self.over.push(label);
                self.log.push(format!(
                    "{} · {} to {} · {}  ({}/{})",
                    format!(
                        "{}.{}",
                        (self.balls - legal as N) / 6,
                        (self.balls - legal as N) % 6 + 1
                    ),
                    name(bowler),
                    name(striker),
                    detail,
                    self.total,
                    self.wickets
                ));
                last.lines.push(self.log.last().unwrap().clone())
            }
        }
        if g.last_man
            && !g.super_over
            && self.vacant()
            && !g.squads[side].iter().any(|&i| self.eligible(i))
        {
            let single = self.pair[0].min(self.pair[1]);
            if single != NONE && self.stats.get(&single).is_some_and(|x| x.out.is_empty()) {
                self.pair = [single, single]
            }
        }
        self.done |= (g.super_over && self.wickets >= 2)
            || self.balls >= g.overs * 6
            || self.total >= target
            || (self.vacant() && !g.squads[side].iter().any(|&i| self.eligible(i)))
    }
}
impl Game {
    fn limit_label(&self) -> String {
        if self.max_overs == 0 {
            "Unlimited".into()
        } else {
            units(self.max_overs, "over")
        }
    }
    // After choosing a bowler, that bowler can fill at most the even slots
    // of the remaining schedule. Others can fill at most the odd slots.
    fn restriction(&self, s: &Score, side: usize, id: Id) -> Option<&'static str> {
        let field = &self.squads[1 - side];
        if !s.need_bowler || s.done || !field.contains(&id) {
            return Some("Not available");
        }
        if s.pair.contains(&id) {
            return Some("Currently batting");
        }
        if s.overs.last().is_some_and(|o| o.bowlers.contains(&id)) {
            return Some("Bowled the last over");
        }
        if self.max_overs == 0 {
            return None;
        }
        let left = |i: Id| {
            self.max_overs
                .saturating_sub(s.stats.get(&i).map_or(0, |t| t.del / 6))
        };
        if left(id) == 0 {
            return Some("Over limit reached");
        }
        if s.stats.values().any(|t| t.del % 6 != 0) {
            return None;
        }
        let remaining = self.overs.saturating_sub(s.balls / 6 + 1);
        let capacity: N = field
            .iter()
            .map(|&i| {
                if i == id {
                    (left(i) - 1).min(remaining / 2)
                } else {
                    left(i).min(remaining.div_ceil(2))
                }
            })
            .sum();
        (capacity < remaining).then_some("Needed later to avoid consecutive overs")
    }
    fn score(&self, side: usize, p: &[Player]) -> Score {
        let target = if side == 0 {
            N::MAX
        } else {
            self.score(0, p).total + 1
        };
        let inn = &self.innings[side];
        let [a, b, c] = inn.open;
        let mut s = Score {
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
            s.stats.entry(i).or_default().bat = true
        }
        for e in &inn.events {
            s.apply(e, self, side, target, p)
        }
        s
    }
    fn result(&self, d: &Db) -> String {
        if let Some(last) = self.rounds.last() {
            let res = last.result(d);
            return if res == "In progress" || res == "Match tied" {
                res
            } else {
                format!("{res} · Super Over {}", self.rounds.len())
            };
        }
        if self.innings.len() < 2 {
            return "In progress".into();
        }
        let a = self.score(0, &d.players);
        let b = self.score(1, &d.players);
        if !b.done {
            return "In progress".into();
        }
        if b.total > a.total {
            format!(
                "{} won by {}",
                d.teams[self.teams[1]],
                units(
                    self.squads[1]
                        .len()
                        .min(if self.super_over { 3 } else { usize::MAX })
                        .saturating_sub(
                            usize::from(!self.last_man || self.super_over) + b.wickets as usize
                        )
                        .max(1) as N,
                    "wicket"
                )
            )
        } else if a.total > b.total {
            format!(
                "{} won by {}",
                d.teams[self.teams[0]],
                units(a.total - b.total, "run")
            )
        } else {
            "Match tied".into()
        }
    }
}
fn best(stats: &BTreeMap<Id, Stat>) -> Option<Id> {
    stats
        .iter()
        .filter(|(_, s)| s.bowled)
        .max_by(|(i, a), (j, b)| {
            a.wk.cmp(&b.wk)
                .then_with(|| match (a.del, b.del) {
                    (0, 0) => b.con.cmp(&a.con),
                    (0, _) => std::cmp::Ordering::Less,
                    (_, 0) => std::cmp::Ordering::Greater,
                    _ => (b.con * a.del).cmp(&(a.con * b.del)),
                })
                .then(a.del.cmp(&b.del))
                .then(j.cmp(i))
        })
        .map(|(&i, _)| i)
}
fn combined(a: &Score, b: &Score) -> BTreeMap<Id, Stat> {
    let mut m = a.stats.clone();
    for (&i, s) in &b.stats {
        let t = m.entry(i).or_default();
        if s.bat {
            t.runs += s.runs;
            t.balls += s.balls;
            t.bat = true;
            t.out = s.out.clone()
        }
        if s.bowled {
            t.con += s.con;
            t.del += s.del;
            t.wk += s.wk;
            t.bowled = true
        }
    }
    m
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('@', "&#64;")
}
fn btn(t: &str, a: &str, c: &str) -> String {
    format!(r#"<button class="{c}" data-a="{a}">{t}</button>"#)
}
fn b(t: &str, a: &str) -> String {
    btn(t, a, "btn")
}
fn mainb(t: &str, a: &str) -> String {
    btn(t, a, "btn main")
}
fn tap(t: &str, a: &str) -> String {
    btn(t, a, "tap")
}
fn row(a: &str, b: &str) -> String {
    format!("<div class=between><span>{a}</span><span>{b}</span></div>")
}
fn grid(s: String, n: usize) -> String {
    format!("<div class=grid style='--n:{n}'>{s}</div>")
}
fn card(s: String) -> String {
    format!("<div class=glass>{s}</div>")
}
fn hero(s: String) -> String {
    format!("<div class='glass hero'>{s}</div>")
}
fn h(s: &str) -> String {
    format!("<h3 class=section>{s}</h3>")
}
fn head(s: &str) -> String {
    format!(
        "<div class=bar>{}<h2>{s}</h2></div>",
        btn("@i7", "back", "ico")
    )
}
fn input(s: &str, v: &str) -> String {
    format!("<label>{s}</label><input maxlength=32 value=\"{v}\" autocomplete=off>")
}
fn line(t: &str, sub: &str, a: &str) -> String {
    let initials: String = t
        .split_whitespace()
        .filter_map(|x| x.chars().next())
        .take(2)
        .collect();
    btn(
        &format!("<span class=avatar>{initials}</span><div>{t}<small>{sub}</small></div>@i6"),
        a,
        "line",
    )
}
fn sel(label: &str, opts: impl Iterator<Item = (Id, String)>, def: Id) -> String {
    let o = opts
        .map(|(i, t)| {
            format!(
                "<option value={i} {}>{t}</option>",
                if i == def { "selected" } else { "" }
            )
        })
        .collect::<String>();
    format!("<label>{label}</label><select>{o}</select>")
}
fn choices(s: &str, a: &[&str], v: Id) -> String {
    sel(s, a.iter().enumerate().map(|(i, t)| (i, t.to_string())), v)
}
fn sheet(t: &str, body: String) -> String {
    format!(
        "<div class=sheet><section>{}{}<div class=space></div></section></div>",
        row(&format!("<h2>{t}</h2>"), &tap("@i13", "back")),
        body
    )
}
fn table(cols: &str, rows: Vec<Vec<String>>) -> String {
    let mut out = String::from("<table><tr>");
    for col in cols.split_whitespace() {
        out += &format!("<th>{col}</th>")
    }
    out += "</tr>";
    for r in rows {
        out += &format!("<tr><td>{}</td></tr>", r.join("</td><td>"))
    }
    out + "</table>"
}
macro_rules! cells{($($v:expr),*)=>{vec![$($v.to_string()),*]}}
#[derive(Default, Clone, Serialize, Deserialize)]
struct App {
    period: usize,
    pending: Option<Db>,
    real: Option<Db>,
    d: Db,
    page: String,
    stack: Vec<String>,
    club: Id,
    id: Id,
    game: Id,
    draft: Game,
    mode: String,
    side: Id,
    msg: String,
}
impl Db {
    fn name(&self, i: Id) -> String {
        self.players
            .get(i)
            .map(|x| esc(&x.name))
            .unwrap_or_else(|| "–".into())
    }
    fn team(&self, i: Id) -> String {
        self.teams
            .get(i)
            .map(|x| esc(x))
            .unwrap_or_else(|| "Unassigned".into())
    }
    fn squad(&self, i: Id) -> Vec<Id> {
        self.players
            .iter()
            .enumerate()
            .filter_map(|(j, p)| (p.team == Some(i) || p.others.contains(&i)).then_some(j))
            .collect()
    }
    fn pick(&self, label: &str, list: &[Id], v: Id) -> String {
        sel(label, list.iter().map(|&i| (i, self.name(i))), v)
    }
    fn groups(&self, label: &str, skip: Id, def: Id) -> String {
        sel(
            label,
            (0..self.teams.len())
                .filter(|&i| i != skip)
                .map(|i| (i, self.team(i))),
            def,
        )
    }
    fn summary(&self, i: Id) -> String {
        let g = &self.games[i];
        let g = g.active();
        let s = g.score(g.innings.len() - 1, &self.players);
        line(
            &format!("{} vs {}", self.team(g.teams[0]), self.team(g.teams[1])),
            &format!(
                "{}/{} · {} ov · {}",
                s.total,
                s.wickets,
                ov(s.balls),
                esc(&self.games[i].result(self))
            ),
            &format!("open {i}"),
        )
    }
    fn team_line(&self, i: Id) -> String {
        line(
            &self.team(i),
            &format!("{} players", self.squad(i).len()),
            &format!("club {i}"),
        )
    }
    fn profile(&self, i: Id) -> String {
        let mut teams = BTreeMap::new();
        let mut all = Stat::default();
        let mut played = 0;
        let mut outs = 0;
        let mut runs = vec![];
        let mut awards = 0;
        for g in &self.games {
            for side in 0..2 {
                if !g.squads[side].contains(&i) {
                    continue;
                }
                if side == 0 || !g.squads[0].contains(&i) {
                    played += 1
                }
                *teams.entry(g.teams[side]).or_insert(0) += 1;
                if side == 1 && g.squads[0].contains(&i) {
                    continue;
                }
                for j in 0..g.innings.len() {
                    let s = g.score(j, &self.players);
                    if let Some(t) = s.stats.get(&i) {
                        if t.bat {
                            runs.push(t.runs);
                            outs += (!t.out.is_empty() && t.out != "Retired") as N
                        }
                        all.runs += t.runs;
                        all.balls += t.balls;
                        all.wk += t.wk;
                        all.con += t.con;
                        all.del += t.del;
                        all.four += t.four;
                        all.six += t.six
                    }
                }
                if g.innings.len() == 2 {
                    let z = g.score(1, &self.players);
                    if z.done
                        && g.result(self) != "In progress"
                        && best(&combined(&g.score(0, &self.players), &z)) == Some(i)
                    {
                        awards += 1
                    }
                }
            }
        }
        let mut out=head("Player profile")+&self.photo(i)+&hero(format!("<h1>{}</h1><p>Current team · {}</p><div class=rule></div><h3>{} · {} · {}</h3><p>Best Bowler × {awards}</p>",self.name(i),self.memberships(i),units(played,"match"),units(all.runs,"run"),units(all.wk,"wicket")))
+&card(format!("<div class=label>Batting</div>{}<p>{} fours · {} sixes</p><div class=rule></div><div class=label>Bowling</div>{}",table("High Avg SR Balls",vec![cells![runs.iter().max().copied().unwrap_or(0),rate(all.runs,outs),rate(all.runs*100,all.balls),all.balls]]),all.four,all.six,table("Overs Runs Wickets Econ",vec![cells![ov(all.del),all.con,all.wk,rate(6*all.con,all.del)]])));
        for g in self
            .games
            .iter()
            .rev()
            .filter(|g| g.squads.iter().all(|side| side.contains(&i)))
            .take(1)
        {
            let mut rows = h("Latest shared match");
            for team in 0..2 {
                let bat = g.innings.get(team).map(|_| {
                    g.score(team, &self.players)
                        .stats
                        .get(&i)
                        .map_or(0, |x| x.runs)
                });
                let wk = g.innings.get(1 - team).map(|_| {
                    g.score(1 - team, &self.players)
                        .stats
                        .get(&i)
                        .map_or(0, |x| x.wk)
                });
                rows += &row(
                    &self.team(g.teams[team]),
                    &format!("{} runs · {} wk", bat.unwrap_or(0), wk.unwrap_or(0)),
                )
            }
            out += &card(rows)
        }
        let mut chart = row(
            "<b>Recent runs</b>",
            &tap(if self.hide_chart { "Show" } else { "Hide" }, "chart"),
        );
        if !self.hide_chart {
            if runs.is_empty() {
                chart += "<p>No batting innings yet</p>"
            } else {
                let peak = (*runs.iter().max().unwrap()).max(1);
                chart += "<div class=between style='align-items:end;margin-top:15px'>";
                for (j, v) in runs.iter().enumerate().skip(runs.len().saturating_sub(6)) {
                    chart+=&format!("<div class=center>{v}<div style='background:linear-gradient(#83ffe6,#58c9dd55);width:28px;border-radius:6px;height:{}px'></div><small>#{}</small></div>",v*90/peak+3,j+1)
                }
                chart += "</div>"
            }
        }
        out += &card(chart);
        out += &h("Teams played for");
        for (t, n) in teams {
            out += &card(row(&self.team(t), &units(n, "match")))
        }
        out + &grid(b("Edit name", "edit") + &b("Change team", "transfer"), 2)
    }
}
impl App {
    fn page(&self) -> String {
        let d = &self.d;
        let mut out: String;
        let club = self.club;
        let id = self.id;
        match self.page.as_str(){
"welcome"=>out=format!("<div class=center style='padding-top:7vh'>@logo<h1 style='font-size:42px;margin:32px 0 160px'>Your game.<br>Your rules.</h1></div>")+&card("<h2>Let’s play</h2><p>Score every ball, even without a signal.</p><br>".to_string()+&mainb("Continue as guest →","guest")+"<br>"+&b("G · Google — coming later","later")+"<br>"+&b("Mobile — coming later","later"))+"<p class=center>Guest matches stay on this device.</p>",
"home"=>{
out=row("@logo","<span class=pill>● Offline</span>")+"<br><small>Welcome back, Guest</small><h1>Match day</h1><br>";
if let Some((i,g))=d.games.iter().enumerate().rev().find(|(_,g)|g.result(d)=="In progress"){
let g=g.active();let j=g.innings.len()-1;let s=g.score(j,&d.players);
out+=&hero(format!("<span class=pill>● In progress</span><p>{} vs {}</p><div class=big>{}/{}</div><p>{} / {} ov · {} ★ &nbsp; {}</p>{}",d.team(g.teams[j]),d.team(g.teams[1-j]),s.total,s.wickets,ov(s.balls),g.overs,d.name(s.pair[0]),if g.squads[j].len()>1{d.name(s.pair[1])}else{String::new()},grid(mainb("Resume",&format!("open {i}"))+&b("Scorecard",&format!("quick {i}")),2)))}
else{out+=&hero("<h2>Ready for the first ball?</h2><p>Pick any two squads. Set your own overs and extras.</p><br>".to_owned()+&mainb("Start a match →","new"))}
if self.real.is_none(){out+=&b("Join as scorer · Enter code","joinLive")}
out+=&grid(b("@i5 New match","new")+&b("@i1 Create team","create"),2);out+=&row("<h3>My squads</h3>",&tap("All teams","tab 1"));
out+=&card(if d.teams.is_empty(){"<p>Create two teams and add at least one player to each.</p>".into()}else{(0..d.teams.len().min(2)).map(|i|d.team_line(i)).collect()});
if !d.games.is_empty(){out+=&row("<h3>Recent matches</h3>",&tap("History","tab 3"));out+=&card((0..d.games.len()).rev().take(2).map(|i|d.summary(i)).collect())}},
"teams"=>{out=row("<h1>Teams</h1>",&btn("@i5","create","ico"))+"<br>";for i in 0..d.teams.len(){out+=&card(d.team_line(i))}out+=&mainb("+ Create team","create");out+="<p>Any squad size · No fixed XI</p>"},
"create"=>out=head("Create team")+&card(input("Team name",""))+&mainb("Create & add players","saveclub"),
"club"=>{out=head("Team squad")+&hero(format!("<h1>{}</h1><p>{} players · No squad limit</p>{}",d.team(club),d.squad(club).len(),mainb("+ Add player","add")))+&h("Players");
for i in d.squad(club){out+=&card(row(&tap(&d.name(i),&format!("person {i}")),&(btn("@i8",&format!("move {i}"),"ico")+" "+&btn("@i13",&format!("remove {i}"),"ico"))))}
out+="<p>⇄ Transfer &nbsp; × Remove from team</p>";out+=&b("Create another team","create")},
"add"=>{out=head("Add player")+&card(h(&d.team(club))+&input("New player name","")+"<br>"+&mainb("Add to squad","saveplayer"))+&h("Or choose an existing player");
for (i,p) in d.players.iter().enumerate().filter(|(_,p)|p.team!=Some(club)&&!p.others.contains(&club)){out+=&card(line(&d.name(i),&d.team(p.team.unwrap_or(NONE)),&format!("assign {i}")))}},
"transfer"|"assign"|"remove"=>{let removing=self.page=="remove";out=head(if removing{"Remove from squad"}else{"Transfer player"})+&card(h(&d.name(id))+&format!("<p>Current team · {}</p>",d.team(d.players[id].team.unwrap_or(NONE)))+&if removing{String::new()}else{d.groups("New team",d.players[id].team.unwrap_or(NONE),club)}+"<p>Past matches and career stats are preserved.</p>")+&if !removing{b("Also play for this team","also")+ "<br>"}else{String::new()}+&mainb(if removing{"Remove from team"}else{"Confirm transfer"},"change")},
"players"=>{out="<h1>Players</h1><p>All squads · Career profiles</p>".into();if d.players.is_empty(){out+=&b("Add players in Teams","tab 1")}else{out+="<input placeholder='Search players' oninput='document.querySelectorAll(\".glass\").forEach(x=>x.hidden=!x.textContent.toLowerCase().includes(this.value.toLowerCase()))'><br>"}
for (i,_p) in d.players.iter().enumerate(){out+=&card(line(&d.name(i),&format!("Current team · {}",d.memberships(i)),&format!("person {i}")))}},
"profile"=>out=d.profile(id),
"edit"=>out=head("Edit player")+&card(input("Player name",&d.name(id)))+&mainb("Save name","rename"),
"matches"=>{out=row("<h1>Matches</h1>",&btn("@i5","new","ico"))+"<br>";for i in (0..d.games.len()).rev(){out+=&card(d.summary(i)+&tap("Open scorecard",&format!("quick {i}")))}out+=&mainb("+ New match","new")},
"restore"=>out=self.restore_preview(),
"backup"=>out=head("Backup & restore")+&card(format!("<h2>On this device</h2><p>{} · {} · {}</p>",units(d.teams.len() as N,"team"),units(d.players.len() as N,"player"),units(d.games.len() as N,"match"))+&mainb("Save backup","export")+"<p>Keep this JSON file private. It includes player names, teams, matches and preferences.</p>")+&card(h("Restore from a file")+"<p>Choose a Crease backup. Review the contents before replacing your records.</p>"+&b("Choose backup","import")),
"more"=>out="<h1>More</h1><br>".to_owned()+&card(row("<b>Appearance</b>",if d.light{"Light"}else{"Dark"})+&grid(btn("☀ Light","light",if d.light{"btn active"}else{"btn"})+&btn("☾ Dark","dark",if d.light{"btn"}else{"btn active"}),2))+&if self.real.is_none(){b("Backup & restore","backup")+"<br>"}else{String::new()}+&b("Practice · One-over match","practice")+"<br>"+&card("<h2>Guest · Offline</h2><p>Stored on this device. Uninstalling clears local data.</p>".to_owned()+&tap("Welcome screen","welcome"))+&card(row("Player charts",&tap(if d.hide_chart{"Off"}else{"On"},"chart")))+&card("<h3>Match awards</h3><p>Best Bowler · Most wickets, then lowest economy, then more legal deliveries. Run outs are excluded.</p><p>Player of the Match · One point per run and 20 per bowling wicket.</p><p>Exact ties go to the earlier player profile.</p>".into())+"<p class=center>Crease · 1.2.0</p>",
"new"=>{let g=&self.draft;out=head("New match")+&card(d.groups("Team A",NONE,g.teams[0])+&d.groups("Team B",NONE,g.teams[1])+&format!("<label>Overs per innings</label><input id=overs type=number min=1 value={}>",g.overs)+&grid([2,5,10,20].iter().map(|n|format!("<button class=btn onclick='document.getElementById(\"overs\").value={n}'>{n}</button>")).collect(),4))+&card(h("Gully rules")+&choices("Wide penalty",&["0 runs","1 run"],g.wide as Id)+&choices("No-ball penalty",&["0 runs","1 run"],g.nb as Id)+&limit_picker(g.max_overs)+&choices("Last batter standing",&["Off","Play alone"],g.last_man as Id)+&choices("Shared players",&["Play for both","Team A only","Team B only"],0)+"<p>Six legal balls. Rebowl wides and no-balls. No consecutive overs.</p>")+&mainb("Next · Toss →","setup")+&spacer()+&b("Manage teams","tab 1")},
"toss"|"landed"=>out=self.coin_view(),
"manual"=>out=head("Record a toss")+&card(sel("Who won the toss?",self.draft.teams.iter().map(|&i|(i,d.team(i))),self.draft.teams[0])+&choices("Decision",&["Bat first","Bowl first"],0))+&mainb("Choose openers →","order"),
"opening"|"super"|"break"=>{let j=(self.page=="break")as Id;let g=if j==0{&self.draft}else{d.games[self.game].active()};let a=&g.squads[j];let z=&g.squads[1-j];out=head(if j==0{"Opening players"}else{"Innings break"});
if a.iter().any(|i|z.contains(i)){out+=&card(format!("<b>Both teams</b><p>{}</p>",a.iter().filter(|i|z.contains(i)).map(|&i|d.name(i)).collect::<Vec<_>>().join(", ")))}if g.super_over {out+=&card("<span class=label>Super Over</span><p>Six legal balls or two wickets. The previous chasing team bats first.</p>".into())}
if j==1{out+=&row(&tap("Scorecard","card"),&tap("Live sharing","sharing"));let s=g.score(0,&d.players);out+=&hero(format!("<h3>{} · {}/{} ({})</h3><p>{} need</p><h1 class=mint>{} from {} balls</h1>",d.team(g.teams[0]),s.total,s.wickets,ov(s.balls),d.team(g.teams[1]),s.total+1,g.overs*6))}
out+=&card(h(&format!("{} · Batting{}",d.team(g.teams[j]),if j==1{" in chase"}else{""}))+&d.pick("Striker ★",a,a[0])+&if a.len()>1{d.pick("Non-striker",a,a[1])}else{"<p>Solo batting · One wicket ends the innings</p>".to_owned()});out+=&card(h(&format!("{} · Bowling",d.team(g.teams[1-j])))+&d.pick("First bowler",z,z[0]));out+=&mainb(if j==0{"Start scoring →"}else{"Start chase →"},"start");if j==1{out+=&tap("Undo last action","undo")}else if self.real.is_some() && !g.super_over{out+=&tap("Practice match settings","new")}},
_=>out=self.live()
}
        out
    }
    fn live(&self) -> String {
        let d = &self.d;
        let root = &d.games[self.game];
        let p = self.page.as_str();
        let g = if matches!(p, "card" | "history") {
            root.period(self.period)
        } else {
            root.active()
        };
        let j = g.innings.len() - 1;
        let s = g.score(j, &d.players);
        if p == "poster" {
            return root.poster(d);
        }
        let mut out = String::new();
        if p == "result" {
            let a = g.score(0, &d.players);
            let m = root.awards(d);
            out=head("Match result")+&tap("Live sharing","sharing")+&hero(format!("<div class=center><h1 class=mint>@i14</h1><p>Match complete</p><h2>{}</h2></div><div class=rule></div>{}<br>{}",esc(&root.result(d)),row(&d.team(g.teams[0]),&format!("{}/{} ({})",a.total,a.wickets,ov(a.balls))),row(&d.team(g.teams[1]),&format!("{}/{} ({})",s.total,s.wickets,ov(s.balls)))));
            if !root.rounds.is_empty() {
                out += &card(root.totals(d))
            }
            if root.result(d) == "Match tied" {
                out += &mainb("Play Super Over →", "super");
                out += "<br>"
            }
            if let Some((&i, t)) = m
                .iter()
                .filter(|(_, v)| v.bowled || v.balls > 0 || v.runs > 0)
                .max_by_key(|(i, v)| (v.runs + 20 * v.wk, std::cmp::Reverse(**i)))
            {
                out += &card(
                    "<span class=label>Player of the Match</span>".to_string()
                        + &line(
                            &d.name(i),
                            &format!("{} · {}", units(t.runs, "run"), units(t.wk, "wicket")),
                            &format!("person {i}"),
                        ),
                )
            }
            out += &card(
                "<span class='label peach'>Best Bowler</span>".to_owned()
                    + &if let Some(i) = best(&m) {
                        let t = &m[&i];
                        line(
                            &d.name(i),
                            &format!(
                                "{}/{} · {} ov · Econ {}",
                                t.wk,
                                t.con,
                                ov(t.del),
                                rate(6 * t.con, t.del)
                            ),
                            &format!("person {i}"),
                        )
                    } else {
                        "<p>No deliveries</p>".into()
                    },
            );
            return out
                + &mainb("Match poster · Share", "poster")
                + "<br>"
                + &b("Full scorecard", "card")
                + "<br>"
                + &b("Back home", "tab 0")
                + &tap("Correct last action", "confirmundo");
        }
        if p == "card" || p == "history" {
            let k = self.side.min(j);
            let t = g.score(k, &d.players);
            out = head(if p == "card" {
                "Scorecard"
            } else {
                "Ball by ball"
            });
            if !root.rounds.is_empty() {
                out += &grid(
                    (0..=root.rounds.len())
                        .map(|n| {
                            btn(
                                &period_name(n),
                                &format!("period {n}"),
                                if n == self.period {
                                    "btn active"
                                } else {
                                    "btn"
                                },
                            )
                        })
                        .collect(),
                    2,
                )
            }
            out += &grid(
                (0..=j)
                    .map(|x| {
                        btn(
                            &d.team(g.teams[x]),
                            &format!("side {x}"),
                            if k == x { "btn active" } else { "btn" },
                        )
                    })
                    .collect(),
                j + 1,
            );
            if g.super_over {
                out += &card(format!(
                    "Super Over · {} / {} in {} ov",
                    t.total,
                    t.wickets,
                    ov(t.balls)
                ))
            } else {
                out += &hero(format!(
                    "<h2>{}/{} · {} ov</h2><p>{} won the toss and chose to {} · {} overs</p>",
                    t.total,
                    t.wickets,
                    ov(t.balls),
                    d.team(g.toss),
                    if g.teams[0] == g.toss { "bat" } else { "bowl" },
                    g.overs
                ));
                if let Some(c) = &g.coin {
                    out += &card(c.description(d))
                }
            }
            if p == "card" {
                out += &t.chart()
            }
            if p == "history" {
                for e in t.log.iter().rev() {
                    out += &card(esc(e))
                }
                return out;
            }
            let mut rows = vec![];
            for &i in &g.squads[k] {
                let z = t.stats.get(&i).cloned().unwrap_or_default();
                rows.push(cells![
                    format!(
                        "{}<small style='display:block'>{}</small>",
                        d.name(i),
                        if !z.bat {
                            "Yet to bat"
                        } else if z.out.is_empty() {
                            "Not out"
                        } else {
                            &z.out
                        }
                    ),
                    z.runs,
                    z.balls,
                    z.four,
                    z.six,
                    rate(100 * z.runs, z.balls)
                ])
            }
            out += &card(
                table("Batting R B 4s 6s SR", rows)
                    + &format!(
                        "<p>Extras {} · {} wd, {} nb, {} b, {} lb</p>",
                        t.extras.iter().sum::<N>(),
                        t.extras[0],
                        t.extras[1],
                        t.extras[2],
                        t.extras[3]
                    ),
            );
            out += &card(table(
                "Bowling O M R W Econ",
                t.stats
                    .iter()
                    .filter(|(_, z)| z.bowled)
                    .map(|(&i, z)| {
                        cells![
                            d.name(i),
                            ov(z.del),
                            z.maid,
                            z.con,
                            z.wk,
                            rate(6 * z.con, z.del)
                        ]
                    })
                    .collect(),
            ));
            out += &t.partnerships(d);
            out += &h("Over breakdown");
            out += &t.over_list(d, false);
            return out + &b("Ball by ball →", "history") + &tap("Live sharing", "sharing");
        }
        let batting = &g.squads[j];
        let field = &g.squads[1 - j];
        let done = if j == 0 { "End innings" } else { "End match" };
        let need = if j == 1 {
            let n = (g.score(0, &d.players).total + 1).saturating_sub(s.total);
            format!(
                "<b class=mint>Need {n} from {} balls · RRR {}</b>",
                g.overs * 6 - s.balls,
                rate(n * 6, g.overs * 6 - s.balls)
            )
        } else {
            String::new()
        };
        out += "<div class=score>";
        out += &row(
            &tap(
                if g.super_over {
                    "@i7 Super Over"
                } else {
                    "@i7 &nbsp; Live score"
                },
                "tab 0",
            ),
            &tap("Scorecard →", "card"),
        );
        out += &hero(format!(
            "{}{}{}",
            row(
                &format!(
                    "<b>{}</b> <small>vs {}</small>",
                    d.team(g.teams[j]),
                    d.team(g.teams[1 - j])
                ),
                &tap("Rules", "rules")
            ),
            row(
                &format!("<span class=big>{}/{}</span>", s.total, s.wickets),
                &format!(
                    "<h3>{} / {} ov</h3><small>CRR {}</small>",
                    ov(s.balls),
                    g.overs,
                    rate(6 * s.total, s.balls)
                )
            ),
            need
        ));
        if s.free_hit {
            out += "<div class=free>FREE HIT · Run out only</div>"
        }
        if s.pair[0] != s.pair[1] && !s.vacant() {
            let (r, n) = s.stands.last().map_or((0, 0), |x| (x.total, x.balls));
            out += &btn(
                &row(
                    "Partnership",
                    &format!("{} · {}  ›", units(r, "run"), units(n, "ball")),
                ),
                "stands",
                "partnership",
            )
        }
        let mut rows = vec![];
        for (idx, &i) in s.pair.iter().enumerate() {
            if idx == 1 && s.pair[0] == s.pair[1] {
                continue;
            }
            let t = s.stats.get(&i).cloned().unwrap_or_default();
            rows.push(cells![
                format!(
                    "{}{}",
                    d.name(i),
                    if idx == 0 {
                        " <span class=mint>★</span>"
                    } else {
                        ""
                    }
                ),
                t.runs,
                t.balls,
                t.four,
                t.six,
                rate(100 * t.runs, t.balls)
            ])
        }
        out += &card(
            table("Batting R B 4s 6s SR", rows)
                + &if s.pair[0] == s.pair[1] {
                    "<small>Solo batting</small>".to_string()
                } else {
                    row(&tap("@i8 Swap", "swap"), &tap("Retire", "retire"))
                },
        );
        let t = s.stats.get(&s.bowler).cloned().unwrap_or_default();
        let badges = s
            .over
            .iter()
            .map(|v| {
                format!(
                    "<span class='badge {}'>{v}</span>",
                    match v.as_str() {
                        "4" => "four",
                        "6" => "six",
                        _ if v.starts_with('W') && !v.starts_with("Wd") => "out",
                        _ => "",
                    }
                )
            })
            .collect::<String>();
        out += &card(
            table(
                "Bowling O M R W Econ",
                vec![cells![
                    d.name(s.bowler),
                    ov(t.del),
                    t.maid,
                    t.con,
                    t.wk,
                    rate(6 * t.con, t.del)
                ]],
            ) + "<div class=rule></div><div class=overline><small>This over</small><div class=balls>"
                + &badges
                + "</div>"
                + &tap("@i6", "history")
                + "</div>",
        );
        out += &row(
            &tap("Change bowler", "changebowler"),
            &(tap("+ Player", "late") + " &nbsp; " + &tap("Share live", "sharing")),
        );
        out += "<div class=runs>";
        out += &grid(
            [0, 1, 2, 3, 4, 6]
                .iter()
                .map(|r| {
                    btn(
                        &r.to_string(),
                        &format!("run {r}"),
                        match r {
                            4 => "btn active",
                            6 => "btn orange",
                            _ => "btn",
                        },
                    )
                })
                .collect(),
            3,
        );
        out += "</div>";
        out += &grid(
            b("Wide", "wide")
                + &b("No ball", "nb")
                + &b("Byes", "byes")
                + &btn("Wicket", "wicket", "btn warn"),
            4,
        );
        out += &row(
            &tap("@i11 Undo", "confirmundo"),
            &tap(&format!("{done} →"), "end"),
        );
        out += &s.over_list(d, true);
        out += "</div>";
        let runs = |label: &str| sel(label, (0..=12).map(|x| (x, x.to_string())), 0);
        let pair = |label: &str| d.pick(label, &s.pair[..batting.len().min(2)], s.pair[0]);
        let confirm = |a: &str| "<br>".to_string() + &mainb("Confirm", a);
        let modal=match p{
"late"=>self.late_view(g),"changebowler"=>self.bowl_view(g,&s,j),"sharing"=>self.sharing_view(),
"wide"=>sheet("Wide",format!("<p>+{} penalty · Bowl again</p>",g.wide)+&wide_picker()+&confirm("extra")),
"nb"=>sheet("No ball",format!("<p>+{} penalty · Bowl again</p>",g.nb)+&runs("Additional runs")+&choices("Credit to",&["Batter","Byes","Leg byes"],0)+&confirm("extra")),
"byes"=>sheet("Extras & other runs",runs("Runs")+&choices("Credit to",&["Byes","Leg byes","Batter"],0)+&confirm("extra")),
"retire"=>sheet("Retire batter",pair("Batter")+&choices("Decision",&["Retire · Can return","Retired out · Wicket"],0)+"<p>Retire without a wicket to bring this batter back later.</p>"+&confirm("leave")),
"stands"=>sheet("Partnerships",s.partnerships(d)),
"wicket" if s.free_hit=>sheet("Free hit","<p>Only a run out is available on this delivery.</p>".to_owned()+&b("Run out","kind 3")),
"wicket"=>sheet("How was the batter out?",grid(["Bowled","Caught","LBW","Run out","Stumped","Hit wicket"].iter().enumerate().map(|(i,x)|b(x,&format!("kind {i}"))).collect(),2)),
"dismiss"=>{let mut z=String::new();if self.mode=="Run out"{z=pair("Batter out")+&runs("Completed runs")}if matches!(self.mode.as_str(),"Run out"|"Caught"|"Stumped"){z+=&d.pick("Fielder",field,field[0])}else{z+=&h(&d.name(s.pair[0]))}sheet(&self.mode,z+&confirm("out"))},
"batter"=>sheet("Next batter",tap("+ Late player","late")+&batting.iter().filter(|&&i|s.eligible(i)).map(|&i|line(&d.name(i),if s.stats.get(&i).is_some_and(|z|z.bat){"Return from retirement"}else{"Yet to bat"},&format!("batterin {i}"))).collect::<String>()+&tap("Undo","undo")),
"bowler"=>{
    let mut available=String::new();
    let mut blocked=String::new();
    for &i in field {
        let count=ov(s.stats.get(&i).map_or(0,|v|v.del));
        if let Some(reason)=g.restriction(&s,j,i) {
            blocked+=&format!("<div class='line unavailable'><div>{}<small>{reason} · {count} ov</small></div></div>",d.name(i));
        }else{
            available+=&line(&d.name(i),&format!("{count} ov bowled"),&format!("bowlin {i}"));
        }
    }
    if available.is_empty(){available="<p>No eligible bowler. Undo or end this innings.</p>".to_owned()+&b(done,"end")}
    sheet("Over complete",tap("+ Late player","late")+&h("Choose next bowler")+&format!("<p>Per bowler · {}</p>",g.limit_label())+&available+&blocked+&tap("Undo","undo"))
},
"end"=>sheet(done,"<p>Close this innings now?</p>".to_string()+&confirm("finish")),
"confirmundo"=>sheet("Undo last action?","<p>Revert the most recent scoring change.</p>".to_string()+&confirm("undo")),
"rules"=>sheet("Match rules",format!("<p>{} overs · Six legal balls per over</p><p>Wide +{} · No ball +{} · Rebowl both</p><p>Per bowler · {}. No consecutive overs.</p>",g.overs,g.wide,g.nb,g.limit_label())),
_=>String::new()};
        out + &modal
    }
    fn show(&mut self, p: &str) {
        self.stack.push(self.page.clone());
        self.page = p.into()
    }
    fn root(&mut self, p: &str) {
        self.stack.clear();
        self.page = p.into()
    }
    fn back(&mut self) {
        if let Some(p) = self.stack.pop() {
            self.page = p
        } else if self.page == "home" || self.page == "welcome" {
            self.page = "exit".into()
        } else {
            self.root("home")
        }
    }
    fn resume(&mut self) {
        self.period = self.d.games[self.game].rounds.len();
        let g = self.d.games[self.game].active();
        let j = g.innings.len() - 1;
        let s = g.score(j, &self.d.players);
        self.side = j;
        self.root(if s.done {
            if j == 1 {
                "result"
            } else {
                "break"
            }
        } else if s.vacant() {
            "batter"
        } else if s.need_bowler {
            "bowler"
        } else if s.pair.contains(&s.bowler) || g.capped(&s, s.bowler) {
            "changebowler"
        } else {
            "score"
        })
    }
    fn push(&mut self, e: Event) {
        self.d.games[self.game]
            .active_mut()
            .innings
            .last_mut()
            .unwrap()
            .events
            .push(e);
        self.resume()
    }
    fn action(&mut self, args: &[String]) -> Result<(), &'static str> {
        let a = args[0].split_whitespace().collect::<Vec<_>>();
        let arg = a.get(1).and_then(|x| x.parse::<Id>().ok()).unwrap_or(0);
        let val = |i: usize| args.get(i).map(|v| v.trim()).unwrap_or("");
        let num = |i| {
            val(i)
                .parse::<Id>()
                .map_err(|_| "Select an available option")
        };
        let name = || {
            if val(1).is_empty() {
                Err("Enter a name")
            } else {
                Ok(val(1).to_owned())
            }
        };
        let cmd = a[0];
        if self.special(cmd, arg, args)? {
            return Ok(());
        }
        match cmd {
            "light" | "dark" => self.d.light = cmd == "light",
            "backup" | "poster" | "stands" | "manual" => self.show(cmd),
            "restoredata" => {
                if self.real.is_some() {
                    return Err("Exit practice first");
                }
                self.pending = Some(parse_backup(val(1))?);
                self.show("restore")
            }
            "replace" => {
                let d = self.pending.take().ok_or("Choose a backup first")?;
                *self = App {
                    d,
                    ..Default::default()
                };
                self.root("home");
                self.msg = "Backup restored".into()
            }
            "period" => {
                self.period = arg;
                self.side = 0
            }
            "super" => {
                let root = &self.d.games[self.game];
                if root.result(&self.d) != "Match tied" {
                    return Err("Match is not tied");
                }
                let g = root.active();
                self.draft = Game {
                    super_over: true,
                    teams: [g.teams[1], g.teams[0]],
                    squads: [g.squads[1].clone(), g.squads[0].clone()],
                    overs: 1,
                    toss: g.toss,
                    wide: g.wide,
                    nb: g.nb,
                    ..Default::default()
                };
                self.show("super")
            }
            "flip" => {
                let g = &mut self.draft;
                let flip = num(1)?;
                let call = num(2)?;
                if !g.teams.contains(&flip) || call > 1 {
                    return Err("Choose a call");
                }
                let caller = g.teams[usize::from(g.teams[0] == flip)];
                let coin = Coin {
                    flip,
                    caller,
                    call,
                    face: coin_face()?,
                };
                g.toss = coin.winner();
                g.coin = Some(coin);
                self.show("landed")
            }
            "practice" => {
                if self.real.is_some() {
                    return Err("Already in practice mode");
                }
                self.real = Some(std::mem::take(&mut self.d));
                self.d.light = self.real.as_ref().unwrap().light;
                self.d.guest = true;
                self.d.teams = vec!["Marina Kings".into(), "Kovai Hawks".into()];
                for (i, n) in [
                    "Arun", "Karthik", "Surya", "Hari", "Naveen", "Bala", "Ravi", "Ajay",
                ]
                .iter()
                .enumerate()
                {
                    self.d.players.push(Player {
                        name: n.to_string(),
                        team: Some(i / 4),
                        ..Default::default()
                    });
                }
                self.draft = Game {
                    teams: [0, 1],
                    squads: [self.d.squad(0), self.d.squad(1)],
                    overs: 1,
                    wide: 1,
                    nb: 1,
                    ..Default::default()
                };
                self.root("opening");
            }
            "stoppractice" => {
                if let Some(d) = self.real.take() {
                    *self = App {
                        d,
                        ..Default::default()
                    };
                    self.root("home")
                }
            }
            "init" => {
                let home = if self.d.guest { "home" } else { "welcome" };
                self.root(home)
            }
            "guest" => {
                self.d.guest = true;
                self.root("home")
            }
            "later" => self.msg = "Online sign-in is planned. Continue as guest.".into(),
            "back" => self.back(),
            "tab" => self.root(["home", "teams", "players", "matches", "more"][arg]),
            "club" => {
                self.club = arg;
                self.show("club")
            }
            "person" => {
                self.id = arg;
                self.show("profile")
            }
            "move" | "remove" | "assign" => {
                self.id = arg;
                self.show(if cmd == "move" { "transfer" } else { cmd })
            }
            "saveclub" => {
                let n = name()?;
                if self
                    .d
                    .teams
                    .iter()
                    .any(|t| t.to_lowercase() == n.to_lowercase())
                {
                    return Err("This team already exists");
                }
                self.club = self.d.teams.len();
                self.d.teams.push(n);
                self.root("teams");
                self.show("club");
                self.show("add")
            }
            "saveplayer" => {
                let n = name()?;
                if self
                    .d
                    .players
                    .iter()
                    .any(|p| p.team == Some(self.club) && p.name == n)
                {
                    return Err("Already in this team. Add an initial to distinguish names.");
                }
                self.d.players.push(Player {
                    name: n,
                    team: Some(self.club),
                    ..Default::default()
                });
                self.msg = format!(
                    "Added · {} players. Go back when ready.",
                    self.d.squad(self.club).len()
                )
            }
            "rename" => {
                self.d.players[self.id].name = name()?;
                self.back()
            }
            "change" => {
                let team = if self.page == "remove" {
                    None
                } else {
                    Some(num(1)?)
                };
                let p = &mut self.d.players[self.id];
                if team.is_none() {
                    p.others.retain(|i| *i != self.club);
                    if p.team == Some(self.club) {
                        p.team = p.others.pop()
                    }
                } else {
                    p.others.clear();
                    p.team = team
                }
                self.root("teams");
                if let Some(t) = team {
                    self.club = t;
                    self.show("club")
                } else {
                    self.show("club")
                }
            }
            "chart" => self.d.hide_chart = !self.d.hide_chart,
            "new" => {
                if self.d.teams.len() < 2 {
                    self.root("teams");
                    self.msg = "Create two teams to start a match".into()
                } else {
                    self.draft = Game {
                        teams: [0, 1],
                        overs: 10,
                        wide: 1,
                        nb: 1,
                        ..Default::default()
                    };
                    self.show("new")
                }
            }
            "setup" => {
                let t = [num(1)?, num(2)?];
                if t[0] == t[1] {
                    return Err("Select two different teams");
                }
                let n = num(3)?;
                if n == 0 || n > 1_000_000_000 {
                    return Err("Enter a positive number of overs up to 1 billion");
                }
                let mut squads = t.map(|i| self.d.squad(i));
                if matches!(val(9), "1" | "2") {
                    let other = usize::from(val(9) == "2");
                    let keep = squads[other].clone();
                    squads[1 - other].retain(|p| !keep.contains(p))
                }
                if squads.iter().any(Vec::is_empty) {
                    return Err("Add at least one player to each team");
                }
                let limit = match num(6)? {
                    v @ 0..=2 => v,
                    _ => num(7)
                        .ok()
                        .filter(|v| (1..=1_000_000_000).contains(v))
                        .ok_or("Enter a positive whole number for the bowler limit")?,
                };
                if n > 1 && squads.iter().any(|s| s.len() < 2) {
                    return Err("For more than one over, both teams need at least two bowlers");
                }
                if limit > 0 && squads.iter().any(|s| s.len().saturating_mul(limit) < n) {
                    return Err("Too few bowlers. Increase the limit or reduce match overs");
                }
                self.draft = Game {
                    last_man: val(8) == "1",
                    max_overs: limit as N,
                    teams: t,
                    squads,
                    overs: n as N,
                    wide: num(4)? as N,
                    nb: num(5)? as N,
                    ..Default::default()
                };
                self.show("toss")
            }
            "order" => {
                let g = &mut self.draft;
                let decision = if self.page == "landed" {
                    num(1)?
                } else {
                    g.toss = num(1)?;
                    g.coin = None;
                    num(2)?
                };
                if (g.teams[0] == g.toss) == (decision == 1) {
                    g.teams.swap(0, 1);
                    g.squads.swap(0, 1)
                }
                self.show("opening")
            }
            "start" => {
                let solo = if self.page == "opening" || self.page == "super" {
                    self.draft.squads[0].len() == 1
                } else {
                    self.d.games[self.game].active().squads[1].len() == 1
                };
                let open = if solo {
                    [num(1)?, num(1)?, num(2)?]
                } else {
                    [num(1)?, num(2)?, num(3)?]
                };
                if open[..2].contains(&open[2]) {
                    return Err("Choose a bowler who is not batting");
                }
                if !solo && open[0] == open[1] {
                    return Err("Choose two different batters");
                }
                if self.page == "opening" {
                    self.game = self.d.games.len();
                    self.d.games.push(self.draft.clone())
                }
                if self.page == "super" {
                    self.d.games[self.game].rounds.push(self.draft.clone())
                }
                self.d.games[self.game].active_mut().innings.push(Innings {
                    open,
                    events: vec![],
                });
                self.resume()
            }
            "open" => {
                self.game = arg;
                self.resume()
            }
            "run" => self.push(Event::Ball {
                kind: "Run".into(),
                r: arg as N,
                who: NONE,
                helper: NONE,
            }),
            "swap" => self.push(Event::Swap),
            "extra" => {
                let k = match self.page.as_str() {
                    "wide" => "Wd",
                    "nb" => ["Nb", "NbB", "NbLb"][num(2)?],
                    _ => ["B", "Lb", "Run"][num(2)?],
                };
                self.push(Event::Ball {
                    kind: k.into(),
                    r: num(1)? as N,
                    who: NONE,
                    helper: NONE,
                })
            }
            "leave" => {
                let who = num(1)?;
                let out = num(2)? == 1;
                let g = self.d.games[self.game].active();
                let j = g.innings.len() - 1;
                let s = g.score(j, &self.d.players);
                if !out && !g.squads[j].iter().any(|&i| s.eligible(i)) {
                    return Err("No replacement available");
                }
                self.push(Event::Retire(who, out))
            }
            "kind" => {
                if arg != 3 && self.is_free() {
                    return Err("Free hit · Run out only");
                }
                self.mode = [
                    "Bowled",
                    "Caught",
                    "LBW",
                    "Run out",
                    "Stumped",
                    "Hit wicket",
                ][arg]
                    .into();
                self.show("dismiss")
            }
            "out" => {
                let run = self.mode == "Run out";
                if !run && self.is_free() {
                    return Err("Free hit · Run out only");
                }
                self.push(Event::Ball {
                    kind: self.mode.clone(),
                    r: if run { num(2)? as N } else { 0 },
                    who: if run { num(1)? } else { NONE },
                    helper: num(if run { 3 } else { 1 }).unwrap_or(NONE),
                })
            }
            "batterin" => self.push(Event::Batter(arg)),
            "bowlin" => {
                let g = self.d.games[self.game].active();
                let side = g.innings.len() - 1;
                if let Some(reason) = g.restriction(&g.score(side, &self.d.players), side, arg) {
                    return Err(reason);
                }
                self.push(Event::Bowler(arg))
            }
            "finish" => self.push(Event::End),
            "undo" => {
                let root = &mut self.d.games[self.game];
                let g = root.active_mut();
                if let Some(Event::Join(i)) = g.innings.last().unwrap().events.last() {
                    let i = *i;
                    let side = g.innings.len() - 1;
                    g.squads[side].retain(|x| *x != i);
                }
                if g.innings.last_mut().unwrap().events.pop().is_none() {
                    if g.innings.len() == 2 {
                        g.innings.pop();
                    } else if g.super_over {
                        root.rounds.pop();
                    } else {
                        self.msg = "No deliveries to undo".into()
                    }
                }
                self.resume()
            }
            "side" => self.side = arg,
            "card" => {
                self.period = self.d.games[self.game].rounds.len();
                self.side = self.d.games[self.game].active().innings.len() - 1;
                self.show("card")
            }
            "welcome" | "create" | "add" | "edit" | "transfer" | "history" | "retire"
            | "wicket" | "end" | "confirmundo" | "wide" | "nb" | "byes" | "rules" => self.show(cmd),
            _ => return Err("Unknown action"),
        }
        Ok(())
    }
    fn dispatch(&mut self, path: &std::path::Path, args: Vec<String>) -> String {
        if args[0]=="editorView" {
            let mut guest:App=serde_json::from_str(&args[1]).unwrap();
            guest.d.light=self.d.light;
            return serde_json::to_string(&(guest.page(),-1,&guest.page,&guest.msg,self.d.light,0,false)).unwrap();
        }
        if args[0].starts_with("snapshot ") {
            let i = args[0][9..].parse::<usize>().unwrap_or(NONE);
            return self.snapshot(i);
        }
        let old = self.clone();
        self.msg.clear();
        if let Err(m) = self.action(&args) {
            *self = old.clone();
            self.msg = m.into()
        }
        if self.page == "exit" {
            *self = old;
            return r#"["",-1,"exit",""]"#.into();
        }
        let data = serde_json::to_vec(&self.d).unwrap();
        if self.real.is_none() && old.real.is_none() && data != serde_json::to_vec(&old.d).unwrap()
        {
            let temp = path.with_extension("tmp");
            if std::fs::write(&temp, data)
                .and_then(|_| std::fs::rename(temp, path))
                .is_err()
            {
                *self = old;
                self.msg = "Could not save. Free storage and retry.".into()
            }
        }
        let index = ["home", "teams", "players", "matches", "more"]
            .iter()
            .position(|&p| p == self.page)
            .map(|x| x as i32)
            .unwrap_or(-1);
        let mut html = self.page();
        if self.real.is_some() {
            html = row(
                "<small>Practice · Not saved</small>",
                &tap("Exit practice", "stoppractice"),
            ) + &html
        }
        serde_json::to_string(&(
            html,
            index,
            &self.page,
            &self.msg,
            self.d.light,
            self.game,
            self.real.is_some(),
        ))
        .unwrap()
    }
}
fn spacer() -> String {
    "<div class=space></div>".into()
}
fn units(n: N, name: &str) -> String {
    let suffix = if n == 1 {
        ""
    } else if name == "match" {
        "es"
    } else {
        "s"
    };
    format!("{n} {name}{suffix}")
}
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_io_crease_local_Main_dispatch(
    mut env: jni::JNIEnv,
    _obj: jni::objects::JObject,
    dir: jni::objects::JString,
    input: jni::objects::JString,
) -> jni::sys::jstring {
    use std::sync::Mutex;
    static APP: Mutex<Option<App>> = Mutex::new(None);
    let dir: String = env.get_string(&dir).unwrap().into();
    let args: String = env.get_string(&input).unwrap().into();
    let path = std::path::Path::new(&dir).join("matches.json");
    let mut lock = APP.lock().unwrap();
    let app = lock.get_or_insert_with(|| App {
        d: std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default(),
        ..Default::default()
    });
    let result = app.dispatch(&path, serde_json::from_str(&args).unwrap());
    env.new_string(result).unwrap().into_raw()
}

fn limit_picker(limit: N) -> String {
    let custom = limit > 2;
    let select = choices(
        "Max overs per bowler",
        &["Unlimited", "1 over", "2 overs", "Custom"],
        limit.min(3) as Id,
    )
    .replace(
        "<select",
        "<select onchange='document.getElementById(\"customLimit\").hidden=this.value!=3'",
    );
    format!("{select}<div id=customLimit {}><label>Overs per bowler</label><input type=number min=1 step=1 value={}></div>",if custom{""}else{"hidden"},limit.max(3))
}
fn wide_picker() -> String {
    let buttons = (0..=6)
        .map(|v| {
            format!(
                "<button type=button class='btn {}' onclick='pickWide(this,{v})'>{v}</button>",
                if v == 0 { "active" } else { "" }
            )
        })
        .collect();
    "<label>Additional runs</label><input type=hidden id=wideRuns value=0><div class=wideOptions>"
        .to_owned()
        + &grid(buttons, 4)
        + "<details><summary>7–12 runs</summary>"
        + &grid(
            (7..=12)
                .map(|v| {
                    format!(
                        "<button type=button class=btn onclick='pickWide(this,{v})'>{v}</button>"
                    )
                })
                .collect(),
            3,
        )
        + "</details></div>"
}
