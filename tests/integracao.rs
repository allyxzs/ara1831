use ara1831::{core, grafico, json, pagina, web};
use std::collections::BTreeSet;

#[test] fn demo_is_deterministic() {
    assert_eq!(core::demo_plan().demo_text(), core::demo_plan().demo_text());
    assert_eq!(core::demo_plan().stops.len(), 6);
}
#[test] fn demo_totals() {
    let p = core::demo_plan();
    assert_eq!(p.summary[0], "82"); // 8+14+18+9+11+22, over the 60 budget
    assert_eq!(p.summary[1], "2210");
    assert!(p.alerts.iter().any(|(c, _)| c == "over_budget"));
    assert!(p.alerts.iter().any(|(c, _)| c == "over_kcal"));
}
#[test] fn closed_stall_is_flagged() {
    let v = json::parse(r#"{"start":"13:30","budget":100,"maxKcal":3000,"items":[
      {"name":"Early","travelMin":10,"stayMin":10,"price":5,"kcal":100,"opens":"08:00","closes":"13:00"}]}"#).unwrap();
    let p = core::plan(&v).unwrap();
    assert!(p.alerts.iter().any(|(c, i)| c == "closed" && i == "Early"));
    assert!(p.score <= 75.0);
}
#[test] fn wait_for_opening() {
    let v = json::parse(r#"{"start":"09:00","budget":100,"maxKcal":3000,"items":[
      {"name":"Late","travelMin":5,"stayMin":10,"price":5,"kcal":100,"opens":"10:00","closes":"18:00"}]}"#).unwrap();
    let p = core::plan(&v).unwrap();
    assert_eq!(core::fmt_clock(p.stops[0].arrive), "10:00");
    assert!(p.alerts.iter().any(|(c, _)| c == "wait"));
}
#[test] fn empty_items_rejected() {
    let v = json::parse(r#"{"start":"09:00","items":[]}"#).unwrap();
    assert!(core::plan(&v).is_err());
}
#[test] fn health_and_demo_api() {
    let (code, _, body) = web::handle("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"agente\":\"ara1831\"") && body.contains("18310"));
    let (code, _, body) = web::handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"plan\""));
    let (code, _, _) = web::handle("POST", "/api/plan", "{bad json");
    assert_eq!(code, 400);
}
#[test] fn grafico_is_deterministic_svg() {
    let g = grafico::grafico(&core::demo_plan());
    assert_eq!(g, grafico::grafico(&core::demo_plan()));
    assert!(g.starts_with("<svg") && g.contains("#fb7185"));
}
#[test] fn trilingual_dictionaries_match() {
    let keys = |d: &'static [(&'static str, &'static str)]| d.iter().map(|(k, _)| *k).collect::<BTreeSet<_>>();
    assert_eq!(keys(pagina::EN), keys(pagina::PT));
    assert_eq!(keys(pagina::EN), keys(pagina::ES));
    let page = pagina::page();
    for needle in ["localStorage", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(page.contains(needle), "page missing {}", needle);
    }
}
#[test] fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for (f, others) in [("README.md", ["README.pt-BR.md", "README.es.md"]),
                        ("README.pt-BR.md", ["README.md", "README.es.md"]),
                        ("README.es.md", ["README.md", "README.pt-BR.md"])] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).expect(f);
        for o in others { assert!(text.contains(&format!("({})", o)), "{} missing link {}", f, o); }
    }
}
