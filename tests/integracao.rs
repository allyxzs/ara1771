
use ara1771::nucleo::{analyze, checkout_route, demo_json, is_bogey, report_json};
use ara1771::web::{handle, PAGE};
#[test] fn route_121_finishes_on_double() { let r = checkout_route(121); assert_eq!(r.len(), 3); }
#[test] fn route_170_is_maximum() { assert_eq!(checkout_route(170), vec!["T20","T20","Bull"]); }
#[test] fn route_40_is_d20() { assert_eq!(checkout_route(40), vec!["D20"]); }
#[test] fn bogey_numbers_have_no_route() { for b in [169,168,166,165,163,162,159] { assert!(is_bogey(b)); assert!(checkout_route(b).is_empty()); } }
#[test] fn demo_averages() { let r = analyze(&demo_json()); assert_eq!(r.visits, 8); assert!((r.avg - 107.75).abs() < 0.01); assert_eq!(r.best, 180.0); assert_eq!(r.tons, 4); }
#[test] fn checkout_percentage() { let r = analyze(&demo_json()); assert!((r.checkout_pct - 33.3).abs() < 0.1); }
#[test] fn json_headline() { assert!(report_json(&demo_json()).contains("\"remaining\":121")); }
#[test] fn health_and_demo_api() {
    assert!(handle("GET /api/health HTTP/1.1\r\n\r\n").2.contains("\"porta\":17710"));
    assert!(handle("GET /api/demo HTTP/1.1\r\n\r\n").2.contains("three_dart_avg"));
    assert!(handle("POST /api/checkout HTTP/1.1\r\n\r\n{\"remaining\":32,\"visits\":[100]}").2.contains("D16"));
}
#[test] fn trilingual_page_and_readmes() {
    for k in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1771-lang", "data-lang"] { assert!(PAGE.contains(k), "missing {k}"); }
    for key in ["subtitle","hint","note","calculate","result"] { assert_eq!(PAGE.matches(&format!("\"{}\"", key)).count() >= 3, true, "key {key}"); }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md","README.pt-BR.md","README.es.md"] { assert!(std::path::Path::new(root).join(f).exists(), "{f}"); }
    let en = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
}
