use crate::json::{obj, parse, fmt_num, Value};
pub const AGENT: &str = "ara1831";
pub const NUM: u32 = 1831;
pub const NAME: &str = "Food Tour Route Planner";
pub const PORT: u16 = 18310;
pub const ACCENT: &str = "#fb7185";
pub const DATE: &str = "2026-12-18";
pub const DEMO_JSON: &str = r#"{"start": "10:30", "budget": 60, "maxKcal": 1800, "items": [{"name": "Casa do Pão de Queijo", "travelMin": 6, "stayMin": 20, "price": 8, "kcal": 320, "opens": "08:00", "closes": "14:00"}, {"name": "Barraca da Dona Lúcia", "travelMin": 9, "stayMin": 25, "price": 14, "kcal": 450, "opens": "09:00", "closes": "15:00"}, {"name": "Empório Serra Alta", "travelMin": 12, "stayMin": 20, "price": 18, "kcal": 280, "opens": "10:00", "closes": "18:00"}, {"name": "Doces da Vovó Rita", "travelMin": 7, "stayMin": 15, "price": 9, "kcal": 390, "opens": "08:30", "closes": "13:00"}, {"name": "Café Torra Clara", "travelMin": 10, "stayMin": 20, "price": 11, "kcal": 150, "opens": "07:00", "closes": "19:00"}, {"name": "Feira do Peixe Frito", "travelMin": 14, "stayMin": 30, "price": 22, "kcal": 620, "opens": "11:00", "closes": "16:00"}]}"#;

pub fn clock(s: &str) -> f64 {
    let p: Vec<&str> = s.split(':').collect();
    if p.len() == 2 { p[0].parse::<f64>().unwrap_or(0.0) * 60.0 + p[1].parse::<f64>().unwrap_or(0.0) } else { 0.0 }
}
pub fn fmt_clock(mins: f64) -> String {
    let m = ((mins.round() as i64) % 1440 + 1440) % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn clamp(x: f64) -> f64 { x.max(0.0).min(100.0) }
pub fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }

pub struct Stop { pub name: String, pub arrive: f64, pub depart: f64, pub score: f64, pub note: String }
pub struct Plan {
    pub start: f64, pub finish: f64, pub score: f64,
    pub summary: Vec<String>, pub stops: Vec<Stop>,
    pub alerts: Vec<(String, String)>, pub recs: Vec<String>,
}
impl Plan {
    pub fn to_value(&self) -> Value {
        obj(vec![
            ("agent", Value::Str(AGENT.into())),
            ("start", Value::Str(fmt_clock(self.start))),
            ("finish", Value::Str(fmt_clock(self.finish))),
            ("totalMin", Value::Num((self.finish - self.start).round())),
            ("score", Value::Num(round1(self.score))),
            ("summary", Value::Arr(self.summary.iter().enumerate().map(|(i, v)| obj(vec![
                ("k", Value::Str(format!("sum{}", i + 1))), ("value", Value::Str(v.clone()))])).collect())),
            ("items", Value::Arr(self.stops.iter().map(|s| obj(vec![
                ("name", Value::Str(s.name.clone())), ("arrive", Value::Str(fmt_clock(s.arrive))),
                ("depart", Value::Str(fmt_clock(s.depart))), ("score", Value::Num(round1(s.score))),
                ("note", Value::Str(s.note.clone()))])).collect())),
            ("alerts", Value::Arr(self.alerts.iter().map(|(c, it)| obj(vec![
                ("code", Value::Str(c.clone())), ("item", Value::Str(it.clone()))])).collect())),
            ("recommendations", Value::Arr(self.recs.iter().map(|r| Value::Str(r.clone())).collect())),
        ])
    }
    pub fn demo_text(&self) -> String {
        let mut o = format!("ARA {} {} — demo (fictional data) ({})\nScore: {}/100 · Finish {} · Total {} min\n",
            NUM, NAME, DATE, fmt_num(round1(self.score)), fmt_clock(self.finish), (self.finish - self.start).round() as i64);
        o.push_str(&format!("Summary: {} · {}\nStops:\n", self.summary[0], self.summary[1]));
        for s in &self.stops {
            o.push_str(&format!("  {}→{} {} (score {}) {}\n", fmt_clock(s.arrive), fmt_clock(s.depart), s.name, fmt_num(round1(s.score)), s.note));
        }
        if self.alerts.is_empty() { o.push_str("Alerts: none\n"); }
        else { for (c, it) in &self.alerts { o.push_str(&format!("Alert: {} — {}\n", c, it)); } }
        o.push_str(&format!("Recommendations: {}\n", self.recs.join(", ")));
        o
    }
}
pub fn demo_input() -> Value { parse(DEMO_JSON).expect("demo json") }
pub fn demo_plan() -> Plan { plan(&demo_input()).expect("demo plan") }

pub fn plan(input: &Value) -> Result<Plan, String> {
    let start = clock(&input.s("start"));
    let budget = input.f("budget", 60.0);
    let max_kcal = input.f("maxKcal", 1800.0);
    let items = input.arr("items");
    if items.is_empty() { return Err("items must not be empty".into()); }
    let (mut t, mut cost, mut kcal) = (start, 0.0, 0.0);
    let (mut stops, mut alerts) = (Vec::new(), Vec::new());
    let (mut closed, mut waits) = (0.0, 0.0);
    for it in &items {
        let name = it.s("name");
        let arrive_raw = t + it.f("travelMin", 0.0);
        let opens = clock(&it.s("opens")); let closes = clock(&it.s("closes"));
        let wait = (opens - arrive_raw).max(0.0);
        let arrive = arrive_raw + wait;
        let is_closed = arrive > closes;
        if wait > 20.0 { alerts.push(("wait".into(), name.clone())); waits += 1.0; }
        if is_closed { alerts.push(("closed".into(), name.clone())); closed += 1.0; }
        cost += it.f("price", 0.0); kcal += it.f("kcal", 0.0);
        let depart = arrive + it.f("stayMin", 0.0);
        let score = clamp(100.0 - if is_closed { 60.0 } else { 0.0 } - wait.min(30.0)
            - if budget > 0.0 && it.f("price", 0.0) > budget / 3.0 { 10.0 } else { 0.0 });
        let note = if wait > 0.0 { format!("wait {} min · {:.0} · {:.0} kcal", wait as i64, it.f("price", 0.0), it.f("kcal", 0.0)) }
            else { format!("{:.0} · {:.0} kcal", it.f("price", 0.0), it.f("kcal", 0.0)) };
        stops.push(Stop { name, arrive, depart, score: score.max(5.0), note });
        t = depart;
    }
    let mut score = 100.0 - 25.0 * closed - 10.0 * waits;
    let mut recs: Vec<String> = Vec::new();
    if closed > 0.0 || waits > 0.0 { recs.push("start_earlier".into()); }
    if budget > 0.0 && cost > budget {
        alerts.push(("over_budget".into(), String::new()));
        score -= (30.0 * (cost - budget) / budget).min(30.0);
    }
    if max_kcal > 0.0 && kcal > max_kcal {
        alerts.push(("over_kcal".into(), String::new()));
        score -= (25.0 * (kcal - max_kcal) / max_kcal).min(25.0);
    }
    if cost > budget || kcal > max_kcal { recs.push("trim_stops".into()); recs.push("share_portions".into()); }
    recs.push("book_ahead".into());
    Ok(Plan { start, finish: t, score: clamp(score),
        summary: vec![format!("{:.0}", cost), format!("{:.0}", kcal)], stops, alerts, recs })
}
