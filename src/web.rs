use crate::json;
use crate::nucleo::{analyze, demo_request, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19230;
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1923 — Tea Ceremony Notebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#f472b633,transparent),radial-gradient(820px 520px at 112% 112%,#34d3992b,transparent),#070b14;color:#eef4fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f472b6,#34d399);color:#0a0e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0;margin-top:20px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #f472b6}
.row.warn{border-left-color:#f87171}.row.best{border-left-color:#34d399;background:rgba(255,255,255,.1)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050a12;color:#eef4fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f472b6,#34d399);color:#0a0e16;cursor:pointer;margin-top:12px}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:18px}
.potwrap{display:flex;flex-wrap:wrap;gap:30px;align-items:flex-end;justify-content:center}
.pot{position:relative;width:min(360px,84vw);text-align:center}
.steam{display:flex;justify-content:center;gap:44px;height:96px}
.steam i{width:10px;height:92px;border-radius:999px;background:linear-gradient(180deg,transparent,#f472b6);opacity:.75;animation:curl 3.2s ease-in-out infinite;transform-origin:bottom}
.steam i:nth-child(2){animation-delay:.7s}.steam i:nth-child(3){animation-delay:1.4s}
@keyframes curl{0%,100%{transform:rotate(-7deg) scaleY(.86)}50%{transform:rotate(8deg) scaleY(1.05)}}
.body{height:168px;border-radius:50% 50% 46% 46%/62% 62% 38% 38%;background:radial-gradient(circle at 34% 26%,rgba(255,255,255,.28),rgba(255,255,255,.05) 55%),linear-gradient(160deg,#f472b655,#34d39933);border:2px solid #f472b6;position:relative}
.body:before{content:"";position:absolute;right:-52px;top:34px;border-left:58px solid #34d399;border-top:16px solid transparent;border-bottom:16px solid transparent;transform:rotate(-18deg)}
.body:after{content:"";position:absolute;left:-40px;top:44px;width:52px;height:78px;border:9px solid #34d399;border-right:0;border-radius:60px 0 0 60px}
.lid{width:74px;height:26px;margin:0 auto -8px;border-radius:999px;background:#f472b6;position:relative;z-index:1}
.cups{display:flex;flex-wrap:wrap;gap:14px;justify-content:center;margin-top:22px}
.cup{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-top:6px solid #f472b6;border-radius:8px 8px 26px 26px;padding:12px 16px;min-width:132px;text-align:center}
.cup b{display:block;font-size:24px}.cup span{color:#a9bccd;font-size:13px}

</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1923</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2><div class="potwrap"><div class="pot"><div class="steam"><i></i><i></i><i></i></div><div class="lid"></div><div class="body"></div></div></div><div class="cups" id="cups"></div></section>
<div class="kpis"><div class="kpi"><span data-i18n="teas"></span><b id="k-teas">–</b></div><div class="kpi"><span data-i18n="best"></span><b id="k-best">–</b></div><div class="kpi"><span data-i18n="avgscore"></span><b id="k-avg">–</b></div><div class="kpi"><span data-i18n="caffeine"></span><b id="k-caf">–</b></div></div>
<section class="card"><h2 data-i18n="list"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en":{"title":"Tea Ceremony Notebook","subtitle":"Temperature, leaf and steep time per tea — private and offline.","hero":"The teapot","list":"Teas in the notebook","teas":"Teas","best":"Best score","avgscore":"Average score","caffeine":"Caffeine est.","seconds":"s","infusions":"infusions","schedule":"steep schedule","score":"score","try":"Note your teas","tryhint":"Paste JSON like the example (teas with name, type, leaf_g, water_ml, temp_c, steep_s, infusions) and score locally.","run":"Score teas","ok":"Notebook updated.","err":"Invalid JSON or tea data.","limits":"Honest limits: windows are classic starting points; caffeine is a rough estimate. Herbal infusions are not medicine."},"pt":{"title":"Caderno da Cerimônia do Chá","subtitle":"Temperatura, folha e tempo de infusão por chá — privado e offline.","hero":"O bule","list":"Chás no caderno","teas":"Chás","best":"Melhor pontuação","avgscore":"Pontuação média","caffeine":"Cafeína est.","seconds":"s","infusions":"infusões","schedule":"cronograma de infusão","score":"pontuação","try":"Anote seus chás","tryhint":"Cole JSON como o exemplo (teas com name, type, leaf_g, water_ml, temp_c, steep_s, infusions) e pontue localmente.","run":"Pontuar chás","ok":"Caderno atualizado.","err":"JSON ou dados de chá inválidos.","limits":"Limites honestos: janelas são pontos de partida clássicos; cafeína é estimativa grosseira. Infusões herbais não são remédio."},"es":{"title":"Cuaderno de la Ceremonia del Té","subtitle":"Temperatura, hoja y tiempo de infusión por té — privado y sin conexión.","hero":"La tetera","list":"Tés en el cuaderno","teas":"Tés","best":"Mejor puntuación","avgscore":"Puntuación media","caffeine":"Cafeína est.","seconds":"s","infusions":"infusiones","schedule":"cronograma de infusión","score":"puntuación","try":"Anota tus tés","tryhint":"Pega JSON como el ejemplo (teas con name, type, leaf_g, water_ml, temp_c, steep_s, infusions) y puntúa localmente.","run":"Puntuar tés","ok":"Cuaderno actualizado.","err":"JSON o datos de té no válidos.","limits":"Límites honestos: las ventanas son puntos de partida clásicos; la cafeína es estimación gruesa. Las infusiones herbales no son medicina."}};
let lang=localStorage.getItem("ara1923-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||"");
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function el(id){return document.getElementById(id);}
function esc(x){return String(x).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function render(){const d=data,t=I18N[lang];
 el("k-teas").textContent=d.teas.length; el("k-best").textContent=d.best_score+"/100";
 el("k-avg").textContent=d.avg_score+"/100"; el("k-caf").textContent=d.total_caffeine_mg+" mg";
 el("cups").innerHTML=d.teas.map(x=>'<div class="cup"><b>'+x.score+'</b><span>'+esc(x.name)+" · "+x.temp_c+" °C</span></div>").join("");
 el("rows").innerHTML=d.teas.map(x=>'<div class="row'+(x.score>=85?" best":x.score<60?" warn":"")+'"><strong>'+esc(x.name)+'</strong><span>'+x.type+" · "+x.leaf_g+" g / "+x.water_ml+" ml · "+x.temp_c+" °C · "+t.schedule+" "+x.schedule_s.join(" → ")+" "+t.seconds+" · "+x.infusions+" "+t.infusions+(x.notes.length?" · "+x.notes.map(esc).join("; "):"")+'</span><strong>'+t.score+" "+x.score+"/100</strong></div>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1923-lang",lang);apply();});
el("run").onclick=async()=>{try{const r=await fetch("/api/steep",{method:"POST",headers:{"Content-Type":"application/json"},body:el("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
el("input").value=JSON.stringify({"teas":[{"name":"Sencha","type":"green","leaf_g":4,"water_ml":200,"temp_c":75,"steep_s":60,"infusions":3},{"name":"Silver Needle","type":"white","leaf_g":3,"water_ml":200,"temp_c":80,"steep_s":120,"infusions":3},{"name":"Assam","type":"black","leaf_g":3,"water_ml":250,"temp_c":98,"steep_s":210,"infusions":2},{"name":"Tie Guan Yin","type":"oolong","leaf_g":5,"water_ml":150,"temp_c":92,"steep_s":45,"infusions":4}]},null,2);
apply();
</script></body></html>
"#;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1923 Tea Ceremony Notebook at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1923\",\"porta\":{}}}", PORT)),
            ("GET", "/api/demo") => {
                let j = analyze(&demo_request()).expect("demo");
                respond(&mut stream, 200, "application/json", &result_json(&j).to_json())
            }
            ("POST", "/api/steep") => match json::parse(body).and_then(|v| analyze(&v)) {
                Ok(j) => respond(&mut stream, 200, "application/json", &result_json(&j).to_json()),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
