use ara1923::grafico::grafico_svg;
use ara1923::json;
use ara1923::nucleo::{analyze, demo_request};
use ara1923::web::PAGE;

#[test]
fn demo_scores_and_schedule() {
    let res = analyze(&demo_request()).unwrap();
    assert_eq!(res.teas.len(), 4);
    assert_eq!(res.total_infusions, 12);
    // sencha sits exactly in the green window: 75 C, 60 s, 2 g/100ml
    let sencha = res.teas.iter().find(|t| t.name == "Sencha").unwrap();
    assert_eq!(sencha.score, 100);
    assert_eq!(sencha.schedule_s, vec![60, 90, 135]);
    assert_eq!(res.best_score, 100);
    assert!(res.avg_score > 80.0);
    assert!(res.total_caffeine_mg > 0.0);
}

#[test]
fn boiling_water_hurts_green_tea() {
    let bad = json::parse(r#"{"teas":[{"name":"Sencha","type":"green","leaf_g":4,
      "water_ml":200,"temp_c":100,"steep_s":300,"infusions":1}]}"#).unwrap();
    let res = analyze(&bad).unwrap();
    assert!(res.teas[0].score < 60, "score {}", res.teas[0].score);
    assert!(res.teas[0].notes.iter().any(|n| n.contains("too hot")));
}

#[test]
fn herbal_has_no_caffeine() {
    let req = json::parse(r#"{"teas":[{"name":"Chamomile","type":"herbal","leaf_g":3,
      "water_ml":200,"temp_c":98,"steep_s":420,"infusions":1}]}"#).unwrap();
    assert_eq!(analyze(&req).unwrap().total_caffeine_mg, 0.0);
}

#[test]
fn example_file_matches_demo() {
    let raw = std::fs::read_to_string("exemplo/cha.json").unwrap();
    let res = analyze(&json::parse(&raw).unwrap()).unwrap();
    assert_eq!(res.best_score, 100);
}

#[test]
fn errors() {
    assert!(analyze(&json::parse("{}").unwrap()).is_err());
    assert!(analyze(&json::parse(r#"{"teas":[]}"#).unwrap()).is_err());
    assert!(analyze(&json::parse(
        r#"{"teas":[{"name":"X","type":"purple","leaf_g":3,"water_ml":200,"temp_c":80,"steep_s":60}]}"#)
        .unwrap()).is_err());
}

#[test]
fn grafico_deterministic() {
    let res = analyze(&demo_request()).unwrap();
    assert_eq!(grafico_svg(&res), grafico_svg(&res));
    assert!(grafico_svg(&res).contains("ceremony score"));
}

#[test]
fn page_trilingual_and_readmes() {
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "ara1923-lang", "\"en\":{", "\"pt\":{", "\"es\":{"] {
        assert!(PAGE.contains(frag), "missing {}", frag);
    }
    let seg = PAGE.split("const I18N=").nth(1).unwrap()
        .split(";\nlet lang").next().unwrap();
    for key in ["title", "subtitle", "hero", "list", "teas", "best", "avgscore", "caffeine", "seconds", "infusions", "schedule", "score", "try", "tryhint", "run", "ok", "err", "limits"] {
        assert_eq!(seg.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
