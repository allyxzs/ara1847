//! Local HTTP server on 127.0.0.1 only (std TcpListener, no crates).
use crate::json::escape;
use crate::nucleo::{demo_report, parse_input};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 18470;
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1847 — Cable Car and Funicular Guide</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 85% -10%,#fbbf2433,transparent),#070b14;color:#e8eef8;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;max-width:1220px;margin:0 auto 18px}
h1{font-size:clamp(26px,4vw,42px);margin:0}.slogan{color:#aebdd2;margin:6px 0 0;max-width:720px}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button,.pill{background:#ffffff14;border:1px solid #ffffff2b;color:#e8eef8;border-radius:999px;padding:8px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:#fbbf24;color:#10131c;border-color:#fbbf24}
main{max-width:1220px;margin:auto}.wrap{display:grid;grid-template-columns:1fr 380px;gap:18px}.hero{order:2;position:sticky;top:18px}
.glass{background:linear-gradient(160deg,#ffffff14,#ffffff08);border:1px solid #ffffff22;border-radius:24px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 50px #0008}
.hero svg{width:100%;height:auto;display:block}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin:16px 0}.stat{flex:1 1 150px}.stat b{font-size:34px;color:#fbbf24;display:block}.stat span{color:#aebdd2;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.controls{display:flex;flex-wrap:wrap;gap:14px;align-items:center;margin:16px 0}.controls label{color:#c7d3e6;font-weight:600}
input[type=range]{accent-color:#fbbf24;width:min(280px,70vw)}
.cards{display:grid;gap:14px;grid-template-columns:repeat(auto-fit,minmax(270px,1fr))}
.card h3{margin:0 0 4px;font-size:19px}.tag{color:#fbbf24;font-weight:700;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.big{font-size:26px;font-weight:800;margin:10px 0 2px}.detail{color:#aebdd2}.bar{height:10px;background:#ffffff1c;border-radius:99px;overflow:hidden;margin:12px 0 6px}.bar i{display:block;height:100%;background:linear-gradient(90deg,#fbbf24,#ffffff);border-radius:99px}
.notes{color:#fcd9a8;font-size:14px;margin:8px 0 0;padding-left:18px}
textarea{width:100%;min-height:110px;background:#0b1220;color:#e8eef8;border:1px solid #ffffff2b;border-radius:16px;padding:12px;font-family:ui-monospace,monospace}
footer{max-width:1220px;margin:22px auto 0;color:#8fa1ba;font-size:14px}
@media(max-width:820px){.wrap{display:block!important}.hero{position:static!important;margin-bottom:16px}}
</style></head><body>
<header><div><h1 data-i="title"></h1><p class="slogan" data-i="slogan"></p></div>
<div class="langs" role="group" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></header>
<main><div class="wrap">
<section class="glass hero"><svg viewBox="0 0 640 300" role="img" aria-label="cable car cabin"><path d="M20 285 L190 150 L330 245 L470 120 L620 285 Z" fill="#1c1a10" stroke="#475569" stroke-width="3"/><path d="M20 60 L620 190" stroke="#cbd5e1" stroke-width="4"/><path d="M20 78 L620 208" stroke="#64748b" stroke-width="2"/><path d="M255 112v38M470 158v38" stroke="#e2e8f0" stroke-width="5"/><rect x="205" y="150" width="100" height="82" rx="14" fill="#2a2110" stroke="#fbbf24" stroke-width="3"/><rect x="218" y="163" width="74" height="38" rx="8" fill="#bae6fd" opacity=".8"/><rect x="205" y="212" width="100" height="10" fill="#fbbf24"/><rect x="425" y="196" width="90" height="72" rx="13" fill="#17140c" stroke="#94a3b8" stroke-width="3"/><rect x="437" y="208" width="66" height="32" rx="7" fill="#bae6fd" opacity=".55"/><circle cx="95" cy="52" r="20" fill="#fbbf24" opacity=".9"/></svg>
<div class="stats"><div class="stat"><b id="best">–</b><span data-i="best"></span></div>
<div class="stat"><b id="count">–</b><span data-i="items"></span></div>
<div class="stat"><b id="avg">–</b><span data-i="avg"></span></div></div>
<p class="detail"><span data-i="demo"></span> · <span data-i="chartTitle"></span></p></section>
<section><div class="controls glass"><label><span data-i="filter"></span> <b id="fval">0</b><br>
<input id="filter" type="range" min="0" max="100" value="0"></label>
<button class="pill" id="sort" data-i="sort"></button><button class="pill" id="run" data-i="run"></button></div>
<div class="cards" id="cards"></div>
<div class="glass" style="margin-top:16px"><label data-i="paste"></label>
<textarea id="input" spellcheck="false" placeholder='{"rides":[{"name","kind":"cable|gondola|funicular","riseM","lengthM","rideMin","queueMin","price","capacityPerHour","viewpoint":0-10}]}'></textarea>
<p><button class="pill" id="analyse" data-i="analyse"></button> <span id="err" class="detail"></span></p></div>
</section></div></main>
<footer data-i="footer"></footer>
<script>
const I18N={"en": {"title": "ARA 1847 — Cable Car and Funicular Guide", "slogan": "Gradient, queues and viewpoints — is the climb worth it?", "filter": "Worth the climb (minimum score)", "chartTitle": "Cable climb score", "best": "Best pick", "items": "Options", "avg": "Average score", "score": "score", "sort": "Sort: best first", "sortAsc": "Sort: worst first", "run": "Reload demo", "paste": "Paste your JSON and analyse it locally", "analyse": "Analyse", "error": "Could not analyse that JSON.", "footer": "Local only · 127.0.0.1 · no network, no telemetry · fictional demo data", "chart": "Score chart", "notes": "Notes", "lang": "Language", "demo": "Deterministic demo"}, "pt": {"title": "ARA 1847 — Guia de Teleféricos e Funiculares", "slogan": "Inclinação, filas e mirantes — a subida vale a pena?", "filter": "Vale a subida (nota mínima)", "chartTitle": "Nota da subida de teleférico", "best": "Melhor escolha", "items": "Opções", "avg": "Nota média", "score": "nota", "sort": "Ordenar: melhores primeiro", "sortAsc": "Ordenar: piores primeiro", "run": "Recarregar demo", "paste": "Cole seu JSON e analise localmente", "analyse": "Analisar", "error": "Não foi possível analisar esse JSON.", "footer": "Só local · 127.0.0.1 · sem rede, sem telemetria · dados fictícios da demo", "chart": "Gráfico de notas", "notes": "Observações", "lang": "Idioma", "demo": "Demo determinística"}, "es": {"title": "ARA 1847 — Guía de Telecabinas y Funiculares", "slogan": "Pendiente, colas y miradores — ¿vale la pena la subida?", "filter": "Vale la subida (nota mínima)", "chartTitle": "Nota de la subida en telecabina", "best": "Mejor opción", "items": "Opciones", "avg": "Nota media", "score": "nota", "sort": "Ordenar: mejores primero", "sortAsc": "Ordenar: peores primero", "run": "Recargar demo", "paste": "Pega tu JSON y analízalo localmente", "analyse": "Analizar", "error": "No se pudo analizar ese JSON.", "footer": "Solo local · 127.0.0.1 · sin red, sin telemetría · datos ficticios de la demo", "chart": "Gráfico de notas", "notes": "Notas", "lang": "Idioma", "demo": "Demo determinista"}};
let lang=localStorage.getItem('ara1847-lang')||'en'; if(!I18N[lang])lang='en';
let data=null,asc=false;
function t(k){return I18N[lang][k]||k}
function applyLang(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;document.title=t('title');
 document.querySelectorAll('[data-i]').forEach(e=>{e.textContent=t(e.dataset.i)});
 document.querySelectorAll('[data-lang]').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));
 document.getElementById('sort').textContent=t(asc?'sortAsc':'sort');render()}
function esc(s){return String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
function render(){if(!data)return;const min=+document.getElementById('filter').value;
 document.getElementById('fval').textContent=min;
 const items=data.items.filter(i=>i.score>=min).slice().sort((x,y)=>asc?x.score-y.score:y.score-x.score);
 document.getElementById('best').textContent=data.best;document.getElementById('count').textContent=data.items.length;
 document.getElementById('avg').textContent=(data.items.reduce((s,i)=>s+i.score,0)/data.items.length).toFixed(1);
 document.getElementById('cards').innerHTML=items.map(i=>'<article class="glass card"><div><div class="tag">'+esc(i.tag)+'</div><h3>'+esc(i.name)+'</h3><div class="big">'+esc(i.main)+'</div><div class="detail">'+esc(i.detail)+'</div>'+
 (i.notes&&i.notes.length?'<ul class="notes">'+i.notes.map(n=>'<li>'+esc(n)+'</li>').join('')+'</ul>':'')+
 '</div><div><div class="bar"><i style="width:'+Math.max(0,Math.min(100,i.score))+'%"></i></div><div class="detail">'+i.score.toFixed(1)+' / 100 '+esc(t('score'))+'</div></div></article>').join('')}
function load(){fetch('/api/demo').then(r=>r.json()).then(d=>{data=d;render()})}
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem('ara1847-lang',lang);applyLang()});
document.getElementById('filter').oninput=render;
document.getElementById('sort').onclick=()=>{asc=!asc;applyLang()};
document.getElementById('run').onclick=load;
document.getElementById('analyse').onclick=()=>{let body;try{body=JSON.parse(document.getElementById('input').value)}catch(e){document.getElementById('err').textContent=t('error');return}
 fetch('/api/guide',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)})
 .then(r=>r.json().then(d=>{if(!r.ok)throw new Error(d.error||'');data=d;document.getElementById('err').textContent='';render()}))
 .catch(()=>{document.getElementById('err').textContent=t('error')})};
applyLang();load();
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1847 Cable Car and Funicular Guide at http://127.0.0.1:{PORT} (local only)");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            handle(&mut s);
        }
    }
    Ok(())
}

fn handle(stream: &mut std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0).min(1_000_000);
                            }
                        }
                    }
                }
                if let Some(he) = header_end {
                    if buf.len() >= he + content_length {
                        break;
                    }
                }
                if buf.len() > 1_100_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => respond(stream, "200 OK", "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(
            stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara1847\",\"porta\":{PORT}}}"),
        ),
        ("GET", "/api/demo") => match demo_report() {
            Ok(r) => respond(stream, "200 OK", "application/json", &r.to_json()),
            Err(e) => respond(stream, "500 Internal Server Error", "application/json",
                &format!("{{\"error\":\"{}\"}}", escape(&e))),
        },
        ("POST", "/api/guide") | ("POST", "/api/analyze") => match parse_input(body) {
            Ok(r) => respond(stream, "200 OK", "application/json", &r.to_json()),
            Err(e) => respond(stream, "400 Bad Request", "application/json",
                &format!("{{\"ok\":false,\"error\":\"{}\"}}", escape(&e))),
        },
        _ => respond(stream, "404 Not Found", "application/json", "{\"ok\":false,\"error\":\"not found\"}"),
    }
}
