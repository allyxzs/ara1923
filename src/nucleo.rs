//! Tea families, steeping windows, re-steep schedule and caffeine estimate.
use crate::json::Value;
use std::collections::BTreeMap;

pub struct Tea {
    pub name: String,
    pub kind: String,
    pub leaf_g: f64,
    pub water_ml: f64,
    pub temp_c: f64,
    pub steep_s: f64,
    pub infusions: i64,
    pub score: i64,
    pub schedule_s: Vec<i64>,
    pub caffeine_mg: f64,
    pub notes: Vec<String>,
}

pub struct ResultData {
    pub teas: Vec<Tea>,
    pub best_score: i64,
    pub avg_score: f64,
    pub total_caffeine_mg: f64,
    pub total_infusions: i64,
}

/// (temp lo, temp hi, steep lo s, steep hi s, leaf g per 100 ml, caffeine mg per cup)
fn window(kind: &str) -> Option<(f64, f64, f64, f64, f64, f64)> {
    match kind {
        "green" => Some((70.0, 80.0, 45.0, 120.0, 2.0, 30.0)),
        "white" => Some((75.0, 85.0, 90.0, 240.0, 1.5, 25.0)),
        "oolong" => Some((85.0, 96.0, 30.0, 90.0, 3.0, 40.0)),
        "black" => Some((95.0, 100.0, 180.0, 300.0, 1.2, 50.0)),
        "puerh" => Some((95.0, 100.0, 20.0, 60.0, 3.0, 45.0)),
        "matcha" => Some((75.0, 82.0, 15.0, 30.0, 2.5, 70.0)),
        "herbal" => Some((95.0, 100.0, 300.0, 600.0, 1.5, 0.0)),
        _ => None,
    }
}

fn penalty(value: f64, lo: f64, hi: f64, per_unit: f64) -> f64 {
    if value < lo {
        (lo - value) * per_unit
    } else if value > hi {
        (value - hi) * per_unit
    } else {
        0.0
    }
}

pub fn analyze(req: &Value) -> Result<ResultData, String> {
    let items = req.get("teas").and_then(|v| v.as_arr())
        .ok_or("teas must be a non-empty array")?;
    if items.is_empty() {
        return Err("teas must be a non-empty array".into());
    }
    let mut teas = Vec::new();
    for it in items {
        let name = it.get("name").and_then(|v| v.as_str()).ok_or("each tea needs a name")?.to_string();
        let kind = it.get("type").and_then(|v| v.as_str()).ok_or("each tea needs a type")?
            .to_lowercase();
        let (tlo, thi, slo, shi, leaf_ref, caffeine) = window(&kind)
            .ok_or_else(|| format!("unknown tea type {} (green, white, oolong, black, puerh, matcha, herbal)", kind))?;
        let leaf = it.get("leaf_g").and_then(|v| v.as_f64()).ok_or("leaf_g missing")?;
        let water = it.get("water_ml").and_then(|v| v.as_f64()).ok_or("water_ml missing")?;
        let temp = it.get("temp_c").and_then(|v| v.as_f64()).ok_or("temp_c missing")?;
        let steep = it.get("steep_s").and_then(|v| v.as_f64()).ok_or("steep_s missing")?;
        let infusions = it.get("infusions").and_then(|v| v.as_f64()).unwrap_or(1.0) as i64;
        if leaf <= 0.0 || water <= 0.0 || steep <= 0.0 || !(0.0..=100.0).contains(&temp) || infusions < 1 {
            return Err(format!("tea {} has invalid leaf/water/temp/steep/infusions", name));
        }
        let ratio = leaf / water * 100.0; // g per 100 ml
        let mut score = 100.0
            - penalty(temp, tlo, thi, 2.0)
            - penalty(steep, slo, shi, 0.15)
            - ((ratio - leaf_ref).abs() / leaf_ref * 30.0).min(30.0);
        score = score.clamp(0.0, 100.0);
        let mut notes = Vec::new();
        if temp > thi {
            notes.push(format!("water too hot for {}: aim {:.0}-{:.0} C", kind, tlo, thi));
        } else if temp < tlo {
            notes.push(format!("water too cool for {}: aim {:.0}-{:.0} C", kind, tlo, thi));
        }
        if steep > shi {
            notes.push(format!("steep too long: aim {:.0}-{:.0} s", slo, shi));
        } else if steep < slo {
            notes.push(format!("steep too short: aim {:.0}-{:.0} s", slo, shi));
        }
        if (ratio - leaf_ref).abs() / leaf_ref > 0.4 {
            notes.push(format!("leaf ratio {:.1} g/100ml vs reference {:.1}", ratio, leaf_ref));
        }
        // each re-steep takes ~1.5x the previous; caffeine falls off per infusion
        let mut schedule = Vec::new();
        let mut t = steep;
        let mut caf = 0.0;
        let mut share = 0.55;
        for _ in 0..infusions {
            schedule.push(t.round() as i64);
            caf += caffeine * share / 0.55 * 0.55;
            share *= 0.55;
            t *= 1.5;
        }
        teas.push(Tea {
            name, kind, leaf_g: leaf, water_ml: water, temp_c: temp, steep_s: steep,
            infusions, score: score.round() as i64, schedule_s: schedule,
            caffeine_mg: (caf * 10.0).round() / 10.0, notes,
        });
    }
    teas.sort_by(|a, b| b.score.cmp(&a.score));
    let best = teas.iter().map(|t| t.score).max().unwrap_or(0);
    let avg = teas.iter().map(|t| t.score as f64).sum::<f64>() / teas.len() as f64;
    Ok(ResultData {
        best_score: best,
        avg_score: (avg * 10.0).round() / 10.0,
        total_caffeine_mg: (teas.iter().map(|t| t.caffeine_mg).sum::<f64>() * 10.0).round() / 10.0,
        total_infusions: teas.iter().map(|t| t.infusions).sum(),
        teas,
    })
}

pub fn chart_rows(res: &ResultData) -> Vec<(String, f64, &'static str, String)> {
    res.teas.iter().map(|t| {
        let color = if t.score >= 85 { "#f472b6" } else if t.score >= 60 { "#34d399" } else { "#f87171" };
        (t.name.clone(), t.score as f64, color, format!("{}/100", t.score))
    }).collect()
}

pub fn result_json(res: &ResultData) -> Value {
    let mut root = BTreeMap::new();
    let teas: Vec<Value> = res.teas.iter().map(|t| {
        let mut m = BTreeMap::new();
        m.insert("name".into(), Value::Str(t.name.clone()));
        m.insert("type".into(), Value::Str(t.kind.clone()));
        m.insert("leaf_g".into(), Value::Num(t.leaf_g));
        m.insert("water_ml".into(), Value::Num(t.water_ml));
        m.insert("temp_c".into(), Value::Num(t.temp_c));
        m.insert("steep_s".into(), Value::Num(t.steep_s));
        m.insert("infusions".into(), Value::Num(t.infusions as f64));
        m.insert("score".into(), Value::Num(t.score as f64));
        m.insert("schedule_s".into(), Value::Arr(
            t.schedule_s.iter().map(|v| Value::Num(*v as f64)).collect()));
        m.insert("caffeine_mg".into(), Value::Num(t.caffeine_mg));
        m.insert("notes".into(), Value::Arr(
            t.notes.iter().map(|n| Value::Str(n.clone())).collect()));
        Value::Obj(m)
    }).collect();
    root.insert("teas".into(), Value::Arr(teas));
    root.insert("best_score".into(), Value::Num(res.best_score as f64));
    root.insert("avg_score".into(), Value::Num(res.avg_score));
    root.insert("total_caffeine_mg".into(), Value::Num(res.total_caffeine_mg));
    root.insert("total_infusions".into(), Value::Num(res.total_infusions as f64));
    Value::Obj(root)
}

pub fn demo_request() -> Value {
    crate::json::parse(r#"{"teas":[
      {"name":"Sencha","type":"green","leaf_g":4,"water_ml":200,"temp_c":75,"steep_s":60,"infusions":3},
      {"name":"Silver Needle","type":"white","leaf_g":3,"water_ml":200,"temp_c":80,"steep_s":120,"infusions":3},
      {"name":"Assam","type":"black","leaf_g":3,"water_ml":250,"temp_c":98,"steep_s":210,"infusions":2},
      {"name":"Tie Guan Yin","type":"oolong","leaf_g":5,"water_ml":150,"temp_c":92,"steep_s":45,"infusions":4}]}"#)
        .expect("demo json")
}
