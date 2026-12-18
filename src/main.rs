use ara1923::grafico::grafico_svg;
use ara1923::json;
use ara1923::nucleo::{analyze, demo_request, ResultData};
use ara1923::web;
use std::process::exit;

fn print_result(res: &ResultData) {
    for t in &res.teas {
        let sched: Vec<String> = t.schedule_s.iter().map(|v| v.to_string()).collect();
        println!("{:<16} {:<7} {:.0} g / {:.0} ml · {:.0} C · steep {} s · {} infusions · caffeine ~{:.0} mg · score {}/100",
            t.name, t.kind, t.leaf_g, t.water_ml, t.temp_c, sched.join(" -> "),
            t.infusions, t.caffeine_mg, t.score);
        for n in &t.notes {
            println!("    note: {}", n);
        }
    }
    println!("best {}/100 · average {:.1}/100 · {} infusions · total caffeine ~{:.0} mg (estimate)",
        res.best_score, res.avg_score, res.total_infusions, res.total_caffeine_mg);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1923 1.0.0"),
            "demo" => {
                println!("ARA 1923 — Tea Ceremony Notebook (demo, 2026-12-18)");
                print_result(&analyze(&demo_request())?);
            }
            "steep" => {
                let file = args.get(1).ok_or("usage: ara1923 steep exemplo/cha.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                print_result(&analyze(&json::parse(&raw)?)?);
            }
            "grafico" => {
                let svg = grafico_svg(&analyze(&demo_request())?);
                if let Some(path) = args.get(1) {
                    std::fs::write(path, &svg).map_err(|e| e.to_string())?;
                    println!("grafico written to {}", path);
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1923 [demo|steep <file>|grafico [path]|serve|--version]".into()),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
