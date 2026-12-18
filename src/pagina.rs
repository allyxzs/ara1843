pub const PAGE:&str=r###"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1843 — Night Bus Planner</title><style>
:root{--acc:#818cf8;--acc2:#38bdf8}*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 15% -10%,#818cf833,transparent),radial-gradient(800px 480px at 95% 0%,#38bdf82e,transparent),#070b14;color:#e8eef7}
.wrap{max-width:1180px;margin:auto;padding:26px 18px 44px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{background:#ffffff14;border:1px solid #ffffff2a;border-radius:999px;padding:7px 14px;font-size:13px}.langs button{background:transparent;color:#cbd5e1;border:1px solid #ffffff33;border-radius:999px;padding:7px 14px;cursor:pointer;font-weight:700}.langs button.on{background:var(--acc);color:#081018;border-color:var(--acc)}
h1{font-size:clamp(30px,5vw,52px);margin:20px 0 8px;line-height:1.05}h1 em{color:var(--acc);font-style:normal}.sub{color:#aebacd;max-width:760px;font-size:17px}
.grid{display:grid;grid-template-columns:1.05fr .95fr;gap:18px;margin-top:22px}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:24px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px #0008}
.card h2{margin:0 0 14px;font-size:17px;color:var(--acc)}textarea{width:100%;min-height:210px;background:#05090f;color:#dbeafe;border:1px solid #ffffff26;border-radius:16px;padding:13px;font-family:ui-monospace,monospace;font-size:13px}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:12px}button.act{border:0;border-radius:999px;padding:11px 20px;font-weight:800;cursor:pointer;background:linear-gradient(90deg,var(--acc),var(--acc2));color:#081018}button.ghost{background:#ffffff14;color:#e8eef7;border:1px solid #ffffff2a}
pre{white-space:pre-wrap;word-break:break-word;background:#05090f;border-radius:16px;padding:14px;font-size:13px;max-height:340px;overflow:auto}
.kpis{display:flex;flex-wrap:wrap;gap:10px}.kpi{flex:1 1 130px;background:#ffffff0d;border:1px solid #ffffff1c;border-radius:18px;padding:13px}.kpi b{display:block;font-size:23px;color:var(--acc)}.kpi span{font-size:12px;color:#9fb0c3}
.note{color:#fbbf24;font-size:13.5px}footer{color:#7d8da3;font-size:13px;margin-top:24px}
.bus{display:grid;gap:12px}.buswin{position:relative;height:235px;border-radius:34px;overflow:hidden;background:linear-gradient(#0b1030,#05071a 75%);border:6px solid #171c3d}.moon{position:absolute;right:12%;top:13%;width:52px;height:52px;border-radius:50%;background:#e0e7ff;box-shadow:0 0 40px var(--acc)}.star{position:absolute;width:4px;height:4px;border-radius:50%;background:#fff;animation:tw 2.2s infinite}@keyframes tw{50%{opacity:.2}}.road{position:absolute;bottom:0;left:0;right:0;height:44px;background:#0a0d24;border-top:3px dashed var(--acc)}.busseats{display:flex;gap:10px;justify-content:center}.busseats span{width:56px;height:36px;border-radius:14px 14px 6px 6px;background:#141838;border:1px solid var(--acc)}
</style></head><body><div class="wrap">
<header><span class="pill">ARA 1843 · <span data-i="local"></span>:18430</span>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button> <button data-lang="pt">PT</button> <button data-lang="es">ES</button></nav></header>
<h1><em>ARA 1843</em> · <span data-i="title"></span></h1><p class="sub" data-i="sub"></p>
<div class="grid"><section class="card"><h2 data-i="hero"></h2><div class="hero bus"><div class="buswin"><div class="moon"></div><i class="star" style="left:3%;top:6%"></i><i class="star" style="left:40%;top:29%"></i><i class="star" style="left:77%;top:52%"></i><i class="star" style="left:22%;top:75%"></i><i class="star" style="left:59%;top:28%"></i><i class="star" style="left:4%;top:51%"></i><i class="star" style="left:41%;top:74%"></i><i class="star" style="left:78%;top:27%"></i><i class="star" style="left:23%;top:50%"></i><i class="star" style="left:60%;top:73%"></i><i class="star" style="left:5%;top:26%"></i><i class="star" style="left:42%;top:49%"></i><i class="star" style="left:79%;top:72%"></i><i class="star" style="left:24%;top:25%"></i><i class="star" style="left:61%;top:48%"></i><i class="star" style="left:6%;top:71%"></i><i class="star" style="left:43%;top:24%"></i><i class="star" style="left:80%;top:47%"></i><i class="star" style="left:25%;top:70%"></i><i class="star" style="left:62%;top:23%"></i><i class="star" style="left:7%;top:46%"></i><i class="star" style="left:44%;top:69%"></i><i class="star" style="left:81%;top:22%"></i><i class="star" style="left:26%;top:45%"></i><i class="star" style="left:63%;top:68%"></i><i class="star" style="left:8%;top:21%"></i><div class="road"></div></div><div class="busseats"><span></span><span></span><span></span><span></span></div></div><p class="note" data-i="note"></p></section>
<section class="card"><h2 data-i="input"></h2><textarea id="inp">{
 "routes": [
  {
   "name": "Aurora Express",
   "depart_h": 21.5,
   "duration_h": 9.5,
   "stops": 2,
   "pitch_cm": 102,
   "recline_deg": 145,
   "price": 189
  },
  {
   "name": "Via Láctea",
   "depart_h": 22.25,
   "duration_h": 11,
   "stops": 4,
   "pitch_cm": 88,
   "recline_deg": 125,
   "price": 129
  },
  {
   "name": "Coruja Sul",
   "depart_h": 20.75,
   "duration_h": 8,
   "stops": 1,
   "pitch_cm": 96,
   "recline_deg": 138,
   "price": 215
  },
  {
   "name": "Madrugada Bus",
   "depart_h": 23,
   "duration_h": 7.5,
   "stops": 3,
   "pitch_cm": 80,
   "recline_deg": 115,
   "price": 99
  }
 ]
}</textarea>
<div class="btns"><button class="act" id="go" data-i="analyze"></button><button class="act ghost" id="demob" data-i="demo"></button></div>
<h2 style="margin-top:18px" data-i="summary"></h2><div class="kpis" id="kpis"></div>
<h2 style="margin-top:18px" data-i="result"></h2><pre id="out">—</pre></section></div>
<footer data-i="footer"></footer></div>
<script>
const I18N={"en": {"title": "Night Bus Planner", "sub": "Overnight comfort, stops, real sleep window and arrival time — pick the bus you can actually sleep on.", "hero": "Night bus window", "note": "Seat pitch, recline and stops are operator claims that vary by vehicle; confirm schedules before travelling.", "demo": "Run demo", "analyze": "Analyze", "input": "Input (JSON)", "result": "Result", "local": "Local only · 127.0.0.1", "lang": "Language", "health": "Health", "summary": "Summary", "items": "Breakdown", "loading": "Loading…", "error": "Could not analyze: check the JSON.", "footer": "ARA local-first agent · no cloud, no telemetry, zero dependencies."}, "pt": {"title": "Planejador de Ônibus Noturno", "sub": "Conforto noturno, paradas, janela real de sono e horário de chegada — escolha o ônibus em que dá para dormir.", "hero": "Janela do ônibus noturno", "note": "Espaço entre poltronas, reclinação e paradas são dados da operadora e variam por veículo; confirme horários antes de viajar.", "demo": "Rodar demo", "analyze": "Analisar", "input": "Entrada (JSON)", "result": "Resultado", "local": "Só local · 127.0.0.1", "lang": "Idioma", "health": "Saúde", "summary": "Resumo", "items": "Detalhes", "loading": "Carregando…", "error": "Não deu para analisar: confira o JSON.", "footer": "Agente ARA local-first · sem nuvem, sem telemetria, zero dependências."}, "es": {"title": "Planificador de Autobús Nocturno", "sub": "Comodidad nocturna, paradas, ventana real de sueño y hora de llegada — elige el autobús en el que sí puedes dormir.", "hero": "Ventana del autobús nocturno", "note": "El espacio, la reclinación y las paradas son datos del operador y varían por vehículo; confirma horarios antes de viajar.", "demo": "Ejecutar demo", "analyze": "Analizar", "input": "Entrada (JSON)", "result": "Resultado", "local": "Solo local · 127.0.0.1", "lang": "Idioma", "health": "Salud", "summary": "Resumen", "items": "Detalle", "loading": "Cargando…", "error": "No se pudo analizar: revisa el JSON.", "footer": "Agente ARA local-first · sin nube, sin telemetría, cero dependencias."}};
let lang=localStorage.getItem('ara1843-lang')||'en'; if(!I18N[lang])lang='en';
function apply(l){lang=l;localStorage.setItem('ara1843-lang',l);document.documentElement.lang=l==='pt'?'pt-BR':l;
document.querySelectorAll('[data-i]').forEach(e=>e.textContent=I18N[l][e.dataset.i]);
document.querySelectorAll('[data-lang]').forEach(b=>b.classList.toggle('on',b.dataset.lang===l));}
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>apply(b.dataset.lang));
const out=document.getElementById('out'),kpis=document.getElementById('kpis');
function show(r){out.textContent=JSON.stringify(r,null,1);
kpis.innerHTML=Object.entries(r.summary||{}).map(([k,v])=>'<div class="kpi"><b>'+v+'</b><span>'+k+'</span></div>').join('');}
async function post(){out.textContent=I18N[lang].loading;try{const r=await fetch('/api/plan',{method:'POST',headers:{'Content-Type':'application/json'},body:document.getElementById('inp').value});
const j=await r.json(); if(!r.ok)throw new Error(j.error||r.status); show(j);}catch(e){out.textContent=I18N[lang].error+' '+e.message;}}
document.getElementById('go').onclick=post;
document.getElementById('demob').onclick=async()=>{const r=await fetch('/api/demo');show(await r.json());};
document.querySelectorAll('.pin').forEach(p=>p.onclick=()=>{const el=document.getElementById('pinLabel');if(el)el.textContent=p.dataset.pin;});
const fc=document.getElementById('fareCard'); if(fc)fc.onclick=()=>{document.getElementById('tapMsg').textContent='✓ OK';post();};
apply(lang); post();
</script></body></html>"###;
