#![allow(dead_code)]
include!("../../src/lib.rs");
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::io::Read;

#[derive(Serialize, Deserialize)]
struct Room {
    owner: String,
    view: String,
    editor: String,
    code: String,
    expiry: u64,
    tries: u8,
    request: String,
    rev: u64,
    data: Db,
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
fn random() -> String {
    let mut bytes = [0u8; 20];
    std::fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut bytes)
        .unwrap();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn pin() -> String {
    format!(
        "{:06}",
        u64::from_str_radix(&random()[..12], 16).unwrap() % 1000000
    )
}
fn snapshot(v: &Value) -> Result<Db, &'static str> {
    let d = parse_backup(&v.to_string())?;
    if d.games.len() != 1
        || d.players.len() > 3000
        || d.teams.len() > 1000
        || d.players.iter().any(|p| !p.photo.is_empty())
    {
        return Err(BAD);
    }
    Ok(d)
}
fn board(d: &Db) -> Value {
    let root = &d.games[0];
    let g = root.active();
    let j = g.innings.len() - 1;
    let s = g.score(j, &d.players);
    let mut actions: Vec<(String, String)> = vec![];
    let mut add = |title: &str, cmd: String| actions.push((title.to_string(), cmd));
    if s.done {
        if j == 0 {
            let a = &g.squads[1];
            if let Some(c) = g.squads[0]
                .iter()
                .find(|i| !a[..a.len().min(2)].contains(i))
            {
                add(
                    "Start chase · first available players",
                    if a.len() == 1 {
                        format!("start|{}|{c}", a[0])
                    } else {
                        format!("start|{}|{}|{c}", a[0], a[1])
                    },
                )
            }
        }
    } else if s.vacant() {
        for &i in &g.squads[j] {
            if s.eligible(i) {
                add(
                    &format!("Bat · {}", d.players[i].name),
                    format!("batterin {i}"),
                )
            }
        }
    } else if s.need_bowler || s.pair.contains(&s.bowler) || g.capped(&s, s.bowler) {
        for &i in &g.squads[1 - j] {
            if s.need_bowler && g.restriction(&s, j, i).is_none() {
                add(
                    &format!("Bowl · {}", d.players[i].name),
                    format!("bowlin {i}"),
                )
            } else if !s.need_bowler && g.change_ok(&s, j, i) {
                add(
                    &format!("Replace · {}", d.players[i].name),
                    format!("switch {i}"),
                )
            }
        }
    } else {
        for r in 0..=6 {
            add(&r.to_string(), format!("run {r}"))
        }
        add("Wide", "wide;extra|0".into());
        add("No ball", "nb;extra|0|0".into());
        if !s.free_hit {
            add("Bowled", "kind 0;out".into())
        }
        add(
            "Run out · striker",
            "kind 3;out|".to_owned() + &s.pair[0].to_string() + "|0|" + &s.bowler.to_string(),
        );
        add("Swap", "swap".into())
    }
    add("Undo", "undo".into());
    if !s.done {
        add("End innings", "finish".into())
    }
    let mut bat = vec![];
    for &i in &s.pair {
        if let Some(t) = s.stats.get(&i) {
            bat.push(format!("{}  {} ({})", d.players[i].name, t.runs, t.balls))
        }
    }
    if s.pair[0] == s.pair[1] {
        bat.truncate(1)
    }
    let target = if j == 1 {
        format!("Target {} · ", g.score(0, &d.players).total + 1)
    } else {
        String::new()
    };
    json!({"title":format!("{} vs {}",d.teams[g.teams[j]],d.teams[g.teams[1-j]]),"score":format!("{}/{}",s.total,s.wickets),"overs":format!("{target}{} / {} ov",ov(s.balls),g.overs),"state":root.result(d),"bat":bat,"bowler":d.players[s.bowler].name,"free":s.free_hit,"log":s.log.iter().rev().take(12).collect::<Vec<_>>(),"actions":actions})
}
fn api(db: &Connection, v: Value) -> Result<Value, &'static str> {
    let id = v["id"].as_str().ok_or("Invalid room")?;
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid room");
    }
    let key = v["key"].as_str().unwrap_or("");
    let op = v["op"].as_str().unwrap_or("");
    let existing: Option<String> = db
        .query_row("SELECT body FROM rooms WHERE id=?", [id], |r| r.get(0))
        .optional()
        .map_err(|_| "Storage")?;
    let mut room: Room = if let Some(s) = existing {
        serde_json::from_str(&s).map_err(|_| BAD)?
    } else {
        if op != "create" || key.len() != 64 {
            return Err("Room unavailable");
        }
        if db
            .query_row("SELECT count(*) FROM rooms", [], |r| r.get::<_, u64>(0))
            .unwrap_or(999)
            >= 250
        {
            return Err("Server capacity");
        }
        Room {
            owner: key.into(),
            view: random(),
            editor: String::new(),
            code: String::new(),
            expiry: 0,
            tries: 0,
            request: String::new(),
            rev: 1,
            data: snapshot(&v["data"])?,
        }
    };
    let owner = key == room.owner;
    let editor = !key.is_empty() && key == room.editor;
    let viewer = key == room.view;
    if !owner && !editor && !viewer {
        return Err("Access revoked");
    }
    let mut reply = json!({});
    let mut save = true;
    match op {
        "watch" if viewer || editor => {
            let mut b = board(&room.data);
            if !editor {
                b["actions"] = json!([])
            }
            return Ok(json!({"board":b,"rev":room.rev,"editor":editor}));
        }
        "request" if viewer => {
            if room.expiry <= now() || room.code.is_empty() || room.tries >= 5 {
                return Err("Request a fresh code");
            }
            room.tries += 1;
            if v["code"] == room.code {
                room.request = random();
                room.code.clear();
                reply = json!({"ticket":room.request})
            } else {
                reply = json!({"error":"Incorrect code"})
            }
        }
        "score" if editor => {
            if v["rev"] != room.rev {
                return Err("Score changed. Refresh");
            }
            let b = board(&room.data);
            let cmd = v["cmd"].as_str().ok_or(BAD)?;
            if !b["actions"].as_array().unwrap().iter().any(|a| a[1] == cmd) {
                return Err("Unavailable");
            }
            let mut a = App {
                d: room.data,
                ..Default::default()
            };
            a.resume();
            for c in cmd.split(';') {
                a.action(&c.split('|').map(String::from).collect::<Vec<_>>())?
            }
            room.data = a.d;
            room.rev += 1
        }
        _ if owner => {
            match op {
                "create" => {}
                "state" => save = false,
                "sync" if room.editor.is_empty() && v["rev"] == room.rev => {
                    room.data = snapshot(&v["data"])?;
                    room.rev += 1
                }
                "invite" if room.editor.is_empty() => {
                    room.code = pin();
                    room.tries = 0;
                    room.expiry = now() + 600;
                    room.request.clear()
                }
                "approve"
                    if room.expiry > now()
                        && !room.request.is_empty()
                        && v["confirm"] == room.request[..8]
                        && v["rev"] == room.rev =>
                {
                    room.editor = std::mem::take(&mut room.request)
                }
                "take" => {
                    room.editor.clear();
                    room.code.clear();
                    room.request.clear()
                }
                "rotate" => {
                    room.view = random();
                    room.code.clear();
                    room.request.clear()
                }
                "stop" => {
                    db.execute("DELETE FROM rooms WHERE id=?", [id])
                        .map_err(|_| BAD)?;
                    return Ok(json!({"stopped":true}));
                }
                _ => return Err("Review current score before changing access"),
            }
            reply = json!({"rev":room.rev,"view":room.view,"remote":!room.editor.is_empty(),"code":if room.expiry>now(){&room.code}else{""},"confirm":if room.expiry>now(){room.request.get(..8).unwrap_or("")}else{""}});
            if op == "take" || op == "state" && v["rev"] != room.rev {
                reply["game"] = json!(room.data)
            }
        }
        _ => return Err("Not permitted"),
    }
    if save {
        db.execute(
            "INSERT OR REPLACE INTO rooms VALUES(?,?,?)",
            params![id, serde_json::to_string(&room).unwrap(), now()],
        )
        .map_err(|_| "Storage full")?;
    }
    Ok(reply)
}
fn main() {
    let db = Connection::open("scores.db").unwrap();
    db.execute_batch("CREATE TABLE IF NOT EXISTS rooms(id TEXT PRIMARY KEY,body TEXT,t INTEGER);PRAGMA max_page_count=32768;").unwrap();
    let server = tiny_http::Server::http("127.0.0.1:4387").unwrap();
    let mut window = now();
    let mut hits = 0;
    for mut req in server.incoming_requests() {
        if now() > window + 60 {
            window = now();
            hits = 0;
            let _ = db.execute("DELETE FROM rooms WHERE t<?", [now() - 30 * 86400]);
        }
        hits += 1;
        let (ty, body) = if req.url() == "/api"
            && req.method() == &tiny_http::Method::Post
            && hits < 900
            && req.body_length().is_some_and(|n| n < 512000)
            && req.headers().iter().any(|h| {
                h.field.equiv("Content-Type") && h.value.as_str().starts_with("application/json")
            }) {
            let data = serde_json::from_reader(req.as_reader().take(512000)).unwrap_or(Value::Null);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| api(&db, data)))
                .unwrap_or(Err(BAD))
                .unwrap_or_else(|e| json!({"error":e}));
            ("application/json", result.to_string())
        } else {
            (
                "text/html; charset=utf-8",
                include_str!("../watch.html").into(),
            )
        };
        let mut response = tiny_http::Response::from_string(body);
        for (k, v) in [
            ("Content-Type", ty),
            ("Cache-Control", "no-store"),
            ("X-Frame-Options", "DENY"),
            ("Referrer-Policy", "no-referrer"),
            ("X-Content-Type-Options", "nosniff"),
        ] {
            response.add_header(tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap())
        }
        let _ = req.respond(response);
    }
}
