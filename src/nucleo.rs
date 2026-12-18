//! ARA 1847 Cable Car and Funicular Guide — domain core.
use crate::json::{escape, parse, Value};

pub const CHART_TITLE: &str = "Cable climb score";

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub tag: String,
    pub score: f64,
    pub main: String,
    pub detail: String,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub items: Vec<Item>,
    pub best: String,
    pub summary: String,
}

impl Report {
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self
            .items
            .iter()
            .map(|it| {
                let notes: Vec<String> = it.notes.iter().map(|n| format!("\"{}\"", escape(n))).collect();
                format!(
                    "{{\"name\":\"{}\",\"tag\":\"{}\",\"score\":{:.1},\"main\":\"{}\",\"detail\":\"{}\",\"notes\":[{}]}}",
                    escape(&it.name), escape(&it.tag), it.score, escape(&it.main), escape(&it.detail), notes.join(",")
                )
            })
            .collect();
        format!(
            "{{\"agent\":\"ara1847\",\"items\":[{}],\"best\":\"{}\",\"summary\":\"{}\"}}",
            items.join(","), escape(&self.best), escape(&self.summary)
        )
    }
    pub fn print(&self, title: &str) {
        println!("{title}");
        for it in &self.items {
            println!("- {:<24} {:5.1}  {:<34} {}", it.name, it.score, it.main, it.detail);
            for n in &it.notes {
                println!("    ! {n}");
            }
        }
        println!("{}", self.summary);
    }
}

fn req_num(v: &Value, field: &str, who: &str) -> Result<f64, String> {
    v.get(field).and_then(Value::as_f64).ok_or_else(|| format!("{who}: {field} must be a number"))
}

pub fn analyze(input: &Value) -> Result<Report, String> {
    let rides = input
        .get("rides")
        .and_then(Value::as_arr)
        .filter(|a| !a.is_empty())
        .ok_or("at least one ride is required in {rides:[...]}")?;
    let mut items = Vec::new();
    for r in rides {
        let name = r.get("name").and_then(Value::as_str).filter(|s| !s.trim().is_empty())
            .ok_or("ride name is required")?.to_string();
        let kind = r.get("kind").and_then(Value::as_str).unwrap_or("");
        if !matches!(kind, "cable" | "gondola" | "funicular") {
            return Err(format!("{name}: kind must be cable|gondola|funicular"));
        }
        let rise = req_num(r, "riseM", &name)?;
        let length = req_num(r, "lengthM", &name)?;
        let ride_min = req_num(r, "rideMin", &name)?;
        let queue_min = req_num(r, "queueMin", &name)?;
        let price = req_num(r, "price", &name)?;
        let capacity = req_num(r, "capacityPerHour", &name)?;
        let viewpoint = req_num(r, "viewpoint", &name)?;
        if rise <= 0.0 || length <= 0.0 || ride_min <= 0.0 || queue_min < 0.0 || price < 0.0 || capacity <= 0.0 {
            return Err(format!("{name}: riseM/lengthM/rideMin/capacityPerHour must be > 0, queueMin/price >= 0"));
        }
        if !(0.0..=10.0).contains(&viewpoint) {
            return Err(format!("{name}: viewpoint must be 0-10"));
        }
        let gradient = rise / length * 100.0;
        let vertical_speed = rise / ride_min;
        let total = queue_min + ride_min;
        let score = viewpoint * 6.0 + gradient.min(60.0) * 0.45 - queue_min * 0.8 - price * 0.45
            + (capacity / 2000.0).min(5.0);
        let mut notes = Vec::new();
        if queue_min > 30.0 {
            notes.push("queue over 30 min — go at opening or buy the timed ticket".to_string());
        }
        if gradient > 40.0 {
            notes.push("steep climb: ears will pop, keep the camera strap on".to_string());
        }
        if viewpoint >= 9.0 {
            notes.push("top-tier viewpoint — clear morning beats golden-hour crowds".to_string());
        }
        if kind == "funicular" {
            notes.push("funicular: cars pass mid-slope, sit facing downhill for the city reveal".to_string());
        }
        items.push(Item {
            name,
            tag: kind.to_string(),
            score: (score.clamp(0.0, 100.0) * 10.0).round() / 10.0,
            main: format!("{rise:.0} m rise · {gradient:.0}% grade · €{price:.0}"),
            detail: format!(
                "{length:.0} m line · ride {ride_min:.0} min + queue {queue_min:.0} min = {total:.0} min · {vertical_speed:.0} m/min up · {capacity:.0}/h · viewpoint {viewpoint:.0}/10"
            ),
            notes,
        });
    }
    items.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap_or(std::cmp::Ordering::Equal));
    let best = items.first().map(|i| i.name.clone()).unwrap_or_default();
    let summary = format!("{} cable climbs compared · worth it first: {}", items.len(), best);
    Ok(Report { items, best, summary })
}

pub fn parse_input(raw: &str) -> Result<Report, String> {
    analyze(&parse(raw)?)
}

pub const DEMO_JSON: &str = r#"{"rides":[
 {"name":"Pico Alto Cable Car","kind":"cable","riseM":820,"lengthM":2100,"rideMin":12,"queueMin":25,"price":24,"capacityPerHour":900,"viewpoint":10},
 {"name":"Old Town Funicular","kind":"funicular","riseM":140,"lengthM":320,"rideMin":4,"queueMin":10,"price":6,"capacityPerHour":600,"viewpoint":8},
 {"name":"Serra Gondola","kind":"gondola","riseM":540,"lengthM":2600,"rideMin":16,"queueMin":5,"price":18,"capacityPerHour":1800,"viewpoint":9},
 {"name":"Harbour Sky Cabin","kind":"gondola","riseM":95,"lengthM":900,"rideMin":9,"queueMin":35,"price":15,"capacityPerHour":1200,"viewpoint":7},
 {"name":"Glacier Lift","kind":"cable","riseM":1150,"lengthM":3400,"rideMin":18,"queueMin":15,"price":39,"capacityPerHour":700,"viewpoint":10}
]}"#;

pub fn demo_report() -> Result<Report, String> {
    parse_input(DEMO_JSON)
}
