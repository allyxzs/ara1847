use ara1847::grafico::chart_svg;
use ara1847::json::parse;
use ara1847::nucleo::{analyze, demo_report, parse_input};
use ara1847::web::PAGE;

#[test]
fn demo_ranked() {
    let r = demo_report().unwrap();
    assert_eq!(r.items.len(), 5);
    assert_eq!(r.best, r.items[0].name);
    for w in r.items.windows(2) {
        assert!(w[0].score >= w[1].score);
    }
    assert!(r.items.iter().all(|i| (0.0..=100.0).contains(&i.score)));
}

#[test]
fn gradient_math() {
    // rise 400 / length 1000 = 40% grade
    let r = parse_input(r#"{"rides":[{"name":"T","kind":"cable","riseM":400,"lengthM":1000,"rideMin":10,"queueMin":5,"price":10,"capacityPerHour":1000,"viewpoint":8}]}"#).unwrap();
    assert!(r.items[0].main.contains("40% grade"), "{}", r.items[0].main);
    assert!(r.items[0].detail.contains("= 15 min"), "{}", r.items[0].detail);
}

#[test]
fn invalid_inputs() {
    assert!(parse_input(r#"{"rides":[]}"#).is_err());
    assert!(parse_input("not json").is_err());
    let bad = parse(r#"{"rides":[{"name":"T","kind":"rocket","riseM":1,"lengthM":2,"rideMin":3,"queueMin":0,"price":1,"capacityPerHour":10,"viewpoint":5}]}"#).unwrap();
    assert!(analyze(&bad).is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("#fbbf24"));
}

#[test]
fn page_trilingual() {
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1847-lang"] {
        assert!(PAGE.contains(s), "missing {s}");
    }
    // identical i18n key sets: count occurrences of a few keys per language block
    let start = PAGE.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGE[start..].find("};").unwrap() + start + 1;
    let dict = parse(&PAGE[start..end]).unwrap();
    let keys = |lg: &str| match dict.get(lg) {
        Some(ara1847::json::Value::Obj(m)) => m.keys().cloned().collect::<Vec<_>>(),
        _ => panic!("missing {lg}"),
    };
    assert!(keys("en").len() >= 12);
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
}

#[test]
fn readmes_linked() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let raw = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {f}"));
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(raw.contains(link), "{f} missing {link}");
        }
    }
}

#[test]
fn report_json_shape() {
    let r = demo_report().unwrap();
    let v = parse(&r.to_json()).unwrap();
    assert_eq!(v.get("agent").and_then(|x| x.as_str()), Some("ara1847"));
    assert_eq!(v.get("items").and_then(|x| x.as_arr()).map(|a| a.len()), Some(5));
}
