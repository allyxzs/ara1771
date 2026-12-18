
// Darts core: checkout-route search (double-out), visit averages, checkout %.
pub fn demo_json() -> String {
    r#"{"remaining":121,"visits":[100,85,140,60,121,95,180,81],"checkout_attempts":6,"checkout_hits":2}"#.to_string()
}
fn numbers_after(text: &str, key: &str) -> Vec<f64> {
    let Some(pos) = text.find(key) else { return Vec::new() };
    let rest = &text[pos + key.len()..];
    let mut out = Vec::new(); let mut cur = String::new(); let mut in_num = false;
    let mut depth = 0i32; let mut started = false;
    for ch in rest.chars() {
        match ch {
            '[' => { depth += 1; started = true; }
            ']' => { if in_num { if let Ok(v) = cur.parse() { out.push(v); } cur.clear(); in_num = false; } depth -= 1; if started && depth <= 0 { break; } }
            '0'..='9' | '.' | '-' if started => { cur.push(ch); in_num = true; }
            ',' if started && in_num => { if let Ok(v) = cur.parse() { out.push(v); } cur.clear(); in_num = false; }
            _ => {}
        }
    }
    out
}
fn number_after(text: &str, key: &str, default: f64) -> f64 {
    let Some(pos) = text.find(key) else { return default };
    let rest = &text[pos + key.len()..];
    let mut cur = String::new();
    for ch in rest.chars() {
        if ch.is_ascii_digit() || ch == '.' || (ch == '-' && cur.is_empty()) { cur.push(ch); }
        else if !cur.is_empty() { break; }
    }
    cur.parse().unwrap_or(default)
}
#[derive(Clone, Debug)]
struct Dart { label: String, value: i32, is_double: bool, rank: i32 }
fn all_darts() -> Vec<Dart> {
    let mut v = Vec::new();
    for i in 1..=20 { v.push(Dart { label: format!("T{}", i), value: 3 * i, is_double: false, rank: 100 + i }); }
    for i in 1..=20 { v.push(Dart { label: format!("S{}", i), value: i, is_double: false, rank: i }); }
    v.push(Dart { label: "25".into(), value: 25, is_double: false, rank: 25 });
    for i in 1..=20 {
        // Favourite finishing doubles first: 16, 20, 18, 12, 10, 8...
        let fav = match i { 16 => 34, 20 => 33, 18 => 32, 12 => 31, 10 => 30, 8 => 29, 14 => 28, 6 => 27, _ => i };
        v.push(Dart { label: format!("D{}", i), value: 2 * i, is_double: true, rank: fav });
    }
    v.push(Dart { label: "Bull".into(), value: 50, is_double: true, rank: 44 });
    v
}
pub fn is_bogey(remaining: i32) -> bool { matches!(remaining, 169 | 168 | 166 | 165 | 163 | 162 | 159) || remaining > 170 }
pub fn checkout_route(remaining: i32) -> Vec<String> {
    if remaining < 2 || is_bogey(remaining) { return Vec::new(); }
    let darts = all_darts();
    // 1 dart
    for d in darts.iter().filter(|d| d.is_double) {
        if d.value == remaining { return vec![d.label.clone()]; }
    }
    // 2 then 3 darts, best rank sum wins (trebles + favourite double)
    for len in 2..=3usize {
        let mut best: Option<(i32, Vec<String>)> = None;
        fn search(darts: &[Dart], left: i32, depth: usize, len: usize, cur: &mut Vec<Dart>, best: &mut Option<(i32, Vec<String>)>) {
            if depth == len {
                if left == 0 && cur.last().map(|d| d.is_double).unwrap_or(false) {
                    let score: i32 = cur.iter().map(|d| d.rank).sum();
                    if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                        *best = Some((score, cur.iter().map(|d| d.label.clone()).collect()));
                    }
                }
                return;
            }
            for d in darts {
                if d.value > left { continue; }
                if depth < len - 1 && d.value == left { continue; } // would finish early / bust the double-out
                if depth == len - 1 && !d.is_double { continue; }
                cur.push(d.clone());
                search(darts, left - d.value, depth + 1, len, cur, best);
                cur.pop();
            }
        }
        search(&darts, remaining, 0, len, &mut Vec::new(), &mut best);
        if let Some((_, route)) = best { return route; }
    }
    Vec::new()
}
#[derive(Debug)]
pub struct Report { pub remaining: i32, pub route: Vec<String>, pub bogey: bool, pub avg: f64, pub best: f64, pub tons: usize, pub checkout_pct: f64, pub visits: usize }
pub fn analyze(text: &str) -> Report {
    let remaining = number_after(text, "\"remaining\"", 121.0) as i32;
    let visits = numbers_after(text, "\"visits\"");
    let attempts = number_after(text, "\"checkout_attempts\"", 0.0);
    let hits = number_after(text, "\"checkout_hits\"", 0.0);
    let total: f64 = visits.iter().sum();
    Report {
        remaining, route: checkout_route(remaining), bogey: is_bogey(remaining),
        avg: if visits.is_empty() { 0.0 } else { total / visits.len() as f64 },
        best: visits.iter().cloned().fold(0.0, f64::max),
        tons: visits.iter().filter(|v| **v >= 100.0).count(),
        checkout_pct: if attempts > 0.0 { 100.0 * hits / attempts } else { 0.0 },
        visits: visits.len(),
    }
}
pub fn report_json(text: &str) -> String {
    let r = analyze(text);
    let route = r.route.iter().map(|s| format!("\"{}\"", s)).collect::<Vec<_>>().join(",");
    format!("{{\"headline\":\"{} {}\",\"remaining\":{},\"route\":[{}],\"bogey\":{},\"three_dart_avg\":{:.2},\"best_visit\":{:.0},\"tons\":{},\"checkout_pct\":{:.1},\"visits\":{}}}",
        r.remaining, if r.route.is_empty() { "no finish".to_string() } else { r.route.join(" ") },
        r.remaining, route, r.bogey, r.avg, r.best, r.tons, r.checkout_pct, r.visits)
}
pub fn report_text(text: &str) -> String {
    let r = analyze(text);
    format!("remaining {} | route {} | bogey {}\n3-dart average {:.2} over {} visits | best {:.0} | 100+ visits {}\ncheckout {:.1}%\n",
        r.remaining, if r.route.is_empty() { "none in 3 darts".into() } else { r.route.join(" ") }, r.bogey,
        r.avg, r.visits, r.best, r.tons, r.checkout_pct)
}
