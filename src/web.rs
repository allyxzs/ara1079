//! Trilingual page for ARA 1079 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1079 — Bridge Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#4c1d95,transparent),radial-gradient(820px 520px at 112% 112%,#2e1065,transparent),#12081f;color:#f5f0ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ede9fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#a78bfa,#7c3aed);color:#1e1033}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#cdbcf5;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.lab{display:grid;grid-template-columns:minmax(260px,340px) 1fr;gap:20px}@media(max-width:820px){.lab{grid-template-columns:1fr}}
.ctl{margin:18px 0}.ctl label{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;font-weight:700}
.ctl output{color:#a78bfa;font-size:22px;font-weight:800}
input[type=range]{width:100%;accent-color:#a78bfa;height:34px;cursor:pointer}
.scale{display:flex;justify-content:space-between;color:#a78bfa;font-size:12px}
svg.bridge{width:100%;height:auto;display:block;border-radius:20px;background:linear-gradient(180deg,rgba(76,29,149,.35),rgba(18,8,31,.25));border:1px solid rgba(167,139,250,.35)}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:16px}
.metric{border-radius:22px;padding:16px;background:rgba(255,255,255,.06);border:1px solid rgba(167,139,250,.4)}
.metric small{color:#cdbcf5;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.metric b{display:block;font-size:clamp(30px,4vw,44px);margin-top:6px}.metric span{color:#cdbcf5}
.bar{height:14px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:12px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#a78bfa,#7c3aed);transition:width .25s}
.verdict{display:inline-flex;flex-wrap:wrap;gap:8px;align-items:center;border-radius:999px;padding:10px 18px;font-weight:800;margin-top:16px;border:2px solid #a78bfa}
.verdict.comfortable{border-color:#22c55e;color:#bbf7d0}.verdict.watch{border-color:#facc15;color:#fef08a}
.verdict.near_limit{border-color:#f97316;color:#fed7aa}.verdict.over_limit{border-color:#ef4444;color:#fecaca}
.presets{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.preset{border-radius:22px;padding:16px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.16);cursor:pointer;text-align:left;color:inherit;font:inherit}
.preset:hover,.preset.sel{border-color:#a78bfa}.preset b{font-size:30px;display:block;margin-top:6px}
.preset span{color:#cdbcf5;font-size:14px;line-height:1.5;display:block}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#170b2a;color:#f5f0ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#a78bfa,#7c3aed);color:#1e1033;cursor:pointer;margin-top:12px}
.note{color:#cdbcf5;font-size:14px;line-height:1.6;margin-top:14px}
ul{line-height:1.7}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1079</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="lab"></h2>
<div class="lab">
<div>
<div class="ctl"><label><span data-i18n="load"></span><output id="loadv"></output></label>
<input type="range" id="load" min="0" max="120" step="1" value="45"><div class="scale"><span>0 t</span><span>120 t</span></div></div>
<div class="ctl"><label><span data-i18n="span"></span><output id="spanv"></output></label>
<input type="range" id="span" min="5" max="90" step="1" value="38"><div class="scale"><span>5 m</span><span>90 m</span></div></div>
<div class="ctl"><label><span data-i18n="wind"></span><output id="windv"></output></label>
<input type="range" id="wind" min="0" max="180" step="1" value="65"><div class="scale"><span>0 km/h</span><span>180 km/h</span></div></div>
<p class="note" data-i18n="hint"></p>
</div>
<div>
<svg class="bridge" id="bridge" viewBox="0 0 900 340" role="img" aria-label="Bridge schematic"></svg>
<div class="metrics">
<div class="metric"><small data-i18n="deflection"></small><b id="mdefl">–</b><span id="mdefllimit"></span></div>
<div class="metric"><small data-i18n="stress"></small><b id="mstress">–</b><span id="mstresslimit"></span></div>
<div class="metric"><small data-i18n="utilization"></small><b id="mutil">–</b><div class="bar"><i id="utilbar" style="width:0%"></i></div></div>
</div>
<div><span class="verdict" id="verdict">–</span></div>
<h3 data-i18n="recommendations"></h3><ul id="actions"></ul>
</div>
</div></section>
<section class="card"><h2 data-i18n="presets"></h2><div class="presets" id="presets"></div></section>
<section class="card"><h2 data-i18n="model"></h2><p class="note" data-i18n="modeltext"></p>
<p class="note"><strong data-i18n="limits"></strong></p></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="simulate"></button><p id="msg" class="note"></p></section>
</div>
<script>
const I18N={
en:{title:"Bridge Lab",subtitle:"A bridge laboratory on your machine: drag load, span and wind, watch the deck sag and read estimated deflection, stress and utilisation — private and offline.",lab:"Experiment bench",load:"Load",span:"Span",wind:"Wind",hint:"The deck curve exaggerates the sag so you can see it. Numbers come from the local Rust core.",deflection:"Deflection",stress:"Estimated stress",utilization:"Utilisation",presets:"Preset experiments (click to load)",model:"The simplified model",modeltext:"Deflection grows with load and with the cube of the span, plus a wind component growing with wind speed squared. Stress grows with load × span plus a wind term. Utilisation is the worst of stress ÷ 355 MPa and deflection ÷ (span ÷ 250).",limits:"Honest limits: an educational model with invented coefficients. It does NOT replace structural calculation, inspection or a licensed engineer — never size, approve or clear a real bridge from these numbers.",try:"Simulate your scenarios",tryhint:"Paste JSON like the example ({\"scenarios\":[...]}) with load_t, span_m and wind_kmh, and simulate locally.",simulate:"Simulate",recommendations:"Recommendations",comfortable:"Comfortable",watch:"Watch",near_limit:"Near the limit",over_limit:"Over the limit",dominant:"dominant factor",limitof:"limit",reduce_load:"Reduce the load in the experiment",close_experiment:"Stop the experiment — over the educational limit",inspect_deck:"Inspect deck, bearings and joints",keep_monitoring:"Keep monitoring as planned",stiffen_deck:"Stiffen the deck (deflection dominates)",reinforce_girder:"Reinforce the girder (stress dominates)",wind_alert:"Wind alert: check lateral bracing and closures",ok:"Simulation updated.",err:"Invalid JSON or values out of range."},
pt:{title:"Laboratório de Pontes",subtitle:"Um laboratório de pontes na sua máquina: arraste carga, vão e vento, veja o tabuleiro flexionar e leia flecha, tensão e utilização estimadas — privado e offline.",lab:"Bancada de experimentos",load:"Carga",span:"Vão",wind:"Vento",hint:"A curva do tabuleiro exagera a flecha para você enxergar. Os números vêm do núcleo Rust local.",deflection:"Flecha (deflexão)",stress:"Tensão estimada",utilization:"Utilização",presets:"Experimentos prontos (clique para carregar)",model:"O modelo simplificado",modeltext:"A flecha cresce com a carga e com o cubo do vão, mais uma parcela de vento que cresce com o quadrado da velocidade. A tensão cresce com carga × vão mais um termo de vento. A utilização é o pior entre tensão ÷ 355 MPa e flecha ÷ (vão ÷ 250).",limits:"Limites honestos: modelo educacional com coeficientes inventados. NÃO substitui cálculo estrutural, inspeção nem engenheiro responsável — nunca dimensione, aprove ou libere uma ponte real a partir destes números.",try:"Simule seus cenários",tryhint:"Cole JSON como o exemplo ({\"scenarios\":[...]}) com load_t, span_m e wind_kmh, e simule localmente.",simulate:"Simular",recommendations:"Recomendações",comfortable:"Confortável",watch:"Atenção",near_limit:"Perto do limite",over_limit:"Acima do limite",dominant:"fator dominante",limitof:"limite",reduce_load:"Reduzir a carga do experimento",close_experiment:"Parar o experimento — acima do limite educacional",inspect_deck:"Inspecionar tabuleiro, apoios e juntas",keep_monitoring:"Seguir monitorando como planejado",stiffen_deck:"Enrijecer o tabuleiro (a flecha domina)",reinforce_girder:"Reforçar a viga (a tensão domina)",wind_alert:"Alerta de vento: conferir contraventamento e interdições",ok:"Simulação atualizada.",err:"JSON inválido ou valores fora da faixa."},
es:{title:"Laboratorio de Puentes",subtitle:"Un laboratorio de puentes en tu máquina: arrastra carga, luz y viento, mira cómo se flexiona el tablero y lee flecha, tensión y utilización estimadas — privado y sin conexión.",lab:"Banco de experimentos",load:"Carga",span:"Luz (vano)",wind:"Viento",hint:"La curva del tablero exagera la flecha para que puedas verla. Los números vienen del núcleo Rust local.",deflection:"Flecha (deflexión)",stress:"Tensión estimada",utilization:"Utilización",presets:"Experimentos listos (clic para cargar)",model:"El modelo simplificado",modeltext:"La flecha crece con la carga y con el cubo de la luz, más una parte de viento que crece con el cuadrado de la velocidad. La tensión crece con carga × luz más un término de viento. La utilización es lo peor entre tensión ÷ 355 MPa y flecha ÷ (luz ÷ 250).",limits:"Límites honestos: modelo educativo con coeficientes inventados. NO sustituye el cálculo estructural, la inspección ni a un ingeniero responsable: nunca dimensiones, apruebes ni habilites un puente real a partir de estos números.",try:"Simula tus escenarios",tryhint:"Pega JSON como el ejemplo ({\"scenarios\":[...]}) con load_t, span_m y wind_kmh, y simula localmente.",simulate:"Simular",recommendations:"Recomendaciones",comfortable:"Cómodo",watch:"Atención",near_limit:"Cerca del límite",over_limit:"Sobre el límite",dominant:"factor dominante",limitof:"límite",reduce_load:"Reducir la carga del experimento",close_experiment:"Detener el experimento: sobre el límite educativo",inspect_deck:"Inspeccionar tablero, apoyos y juntas",keep_monitoring:"Seguir monitoreando como estaba previsto",stiffen_deck:"Rigidizar el tablero (domina la flecha)",reinforce_girder:"Reforzar la viga (domina la tensión)",wind_alert:"Alerta de viento: revisar arriostramiento y cierres",ok:"Simulación actualizada.",err:"JSON no válido o valores fuera de rango."}};
let lang=localStorage.getItem("ara1079-lang")||"en"; if(!I18N[lang])lang="en";
let presets=[],last=null,timer=null;
const $=id=>document.getElementById(id);
function vals(){return{load_t:+$("load").value,span_m:+$("span").value,wind_kmh:+$("wind").value};}
function mirrorDeflection(v){const vert=0.000022*v.load_t*Math.pow(v.span_m,3),lat=0.000025*v.wind_kmh*v.wind_kmh*v.span_m;return Math.sqrt(vert*vert+lat*lat);}
function deckY(x,sag){const u=(x-450)/380;return 205+sag*Math.max(0,1-u*u);}
function draw(defl,wind){
 const sag=Math.max(2,Math.min(88,defl*0.45));
 let s='<line x1="70" y1="205" x2="830" y2="205" stroke="#a78bfa" stroke-width="2" stroke-dasharray="7 7" opacity=".55"/>';
 for(const tx of[250,650]){s+='<rect x="'+(tx-9)+'" y="58" width="18" height="205" rx="7" fill="#7c3aed"/>';
  for(const dx of[-150,-95,-45,45,95,150]){const x=tx+dx;s+='<line x1="'+tx+'" y1="66" x2="'+x+'" y2="'+deckY(x,sag).toFixed(1)+'" stroke="#c4b5fd" stroke-width="2.5" opacity=".8"/>';}}
 s+='<path d="M70 205 Q450 '+(205+2*sag).toFixed(1)+' 830 205" fill="none" stroke="#a78bfa" stroke-width="13" stroke-linecap="round"/>';
 const cy=205+sag;
 s+='<g><rect x="398" y="'+(cy-52)+'" width="86" height="38" rx="8" fill="#22d3ee"/><rect x="484" y="'+(cy-40)+'" width="34" height="26" rx="7" fill="#67e8f9"/>'
   +'<circle cx="420" cy="'+(cy-8)+'" r="11" fill="#1e1033" stroke="#e9d5ff" stroke-width="4"/><circle cx="492" cy="'+(cy-8)+'" r="11" fill="#1e1033" stroke="#e9d5ff" stroke-width="4"/></g>';
 s+='<line x1="450" y1="205" x2="450" y2="'+cy.toFixed(1)+'" stroke="#facc15" stroke-width="3"/><polygon points="450,'+(cy+10)+' 441,'+(cy-4)+' 459,'+(cy-4)+'" fill="#facc15"/>';
 const wl=20+wind*0.55;
 for(const y of[92,126,160]){s+='<line x1="36" y1="'+y+'" x2="'+(36+wl)+'" y2="'+y+'" stroke="#67e8f9" stroke-width="4" stroke-linecap="round" opacity=".85"/><polygon points="'+(46+wl)+','+y+' '+(32+wl)+','+(y-7)+' '+(32+wl)+','+(y+7)+'" fill="#67e8f9"/>';}
 s+='<rect x="52" y="262" width="34" height="58" rx="6" fill="#4c1d95"/><rect x="814" y="262" width="34" height="58" rx="6" fill="#4c1d95"/>';
 s+='<path d="M0 322 Q150 306 300 322 T600 322 T900 322" fill="none" stroke="#38bdf8" stroke-width="5" opacity=".7"/>';
 $("bridge").innerHTML=s;
}
function renderResult(r){
 last=r;const t=I18N[lang];
 $("mdefl").textContent=r.deflection_mm.toFixed(2)+" mm";
 $("mdefllimit").textContent=t.limitof+" "+r.deflection_limit_mm.toFixed(0)+" mm · "+t.dominant+": "+t[r.dominant];
 $("mstress").textContent=r.stress_mpa.toFixed(1)+" MPa";
 $("mstresslimit").textContent=t.limitof+" "+r.stress_limit_mpa+" MPa";
 $("mutil").textContent=r.utilization_pct.toFixed(1)+"%";
 $("utilbar").style.width=Math.min(100,r.utilization_pct)+"%";
 const v=$("verdict");v.className="verdict "+r.verdict;v.textContent=t[r.verdict]+" · "+r.utilization_pct.toFixed(1)+"%";
 $("actions").innerHTML=r.actions.map(a=>"<li>"+t[a]+"</li>").join("");
 draw(r.deflection_mm,r.wind_kmh);
}
function renderPresets(){
 const t=I18N[lang];
 $("presets").innerHTML=presets.map((r,i)=>'<button class="preset" data-i="'+i+'"><strong>'+r.name+'</strong><b>'+r.utilization_pct.toFixed(1)+'%</b><span>'+t[r.verdict]+' · '+r.load_t+' t · '+r.span_m+' m · '+r.wind_kmh+' km/h</span><span>'+t.deflection+' '+r.deflection_mm.toFixed(1)+' mm · '+t.stress+' '+r.stress_mpa.toFixed(0)+' MPa</span></button>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{const r=presets[+e.dataset.i];
  $("load").value=r.load_t;$("span").value=r.span_m;$("wind").value=r.wind_kmh;sync();simulate();});
}
function sync(){const v=vals();$("loadv").textContent=v.load_t+" t";$("spanv").textContent=v.span_m+" m";$("windv").textContent=v.wind_kmh+" km/h";draw(mirrorDeflection(v),v.wind_kmh);}
async function simulate(){
 try{const r=await fetch("/api/simulate",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(Object.assign({name:"Custom scenario"},vals()))});
  if(!r.ok)throw 0;const d=await r.json();renderResult(d.ranking[0]);}
 catch(e){$("msg").textContent=I18N[lang].err;}
}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(last)renderResult(last); if(presets.length)renderPresets();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1079-lang",lang);apply();});
for(const id of["load","span","wind"])$(id).addEventListener("input",()=>{sync();clearTimeout(timer);timer=setTimeout(simulate,150);});
$("run").onclick=async()=>{try{const r=await fetch("/api/simulate",{method:"POST",headers:{"Content-Type":"application/json"},body:$("input").value});
 if(!r.ok)throw 0;const d=await r.json();presets=d.ranking;renderPresets();renderResult(d.ranking[0]);$("msg").textContent=I18N[lang].ok;}
 catch(e){$("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{presets=d.ranking;renderPresets();});
$("input").value=JSON.stringify({scenarios:[{name:"My bridge",load_t:45,span_m:38,wind_kmh:65},{name:"Storm test",load_t:60,span_m:44,wind_kmh:130}]},null,2);
apply();sync();simulate();
</script></body></html>
"##;
