// Trilingual dictionaries: identical key sets in en/pt/es (tested).
pub const EN: &[(&str, &str)] = &[
    ("alert_closed", "Stall already closed at arrival"),
    ("alert_over_budget", "Route exceeds the budget"),
    ("alert_over_kcal", "Route exceeds the appetite cap"),
    ("alert_wait", "Long wait before opening"),
    ("alerts", "Alerts"),
    ("arrive", "arrive"),
    ("depart", "leave"),
    ("detailHint", "Tap a stop in the hero to inspect it."),
    ("error", "Could not plan. Check the values and try again."),
    ("fP1", "Budget (total)"),
    ("fP2", "Appetite cap (kcal)"),
    ("fStart", "Start time"),
    ("finish", "Finish"),
    ("footer", "ARA 1831 · runs only on 127.0.0.1 · no account, no telemetry, no external network."),
    ("hero", "Market stall route"),
    ("limits", "Honest limits: opening hours, prices and calories are the values you provide; stalls change menus and hours without notice. Confirm on site, and mind allergies yourself — this planner does not check ingredients."),
    ("loadDemo", "Reload demo plan"),
    ("loading", "Loading demo plan…"),
    ("minutes", "min"),
    ("noAlerts", "No alerts in this plan."),
    ("planBtn", "Plan it"),
    ("planHint", "Adjust the settings and re-plan the demo stops. Nothing leaves this machine."),
    ("planTitle", "Re-plan with your settings"),
    ("rec_book_ahead", "Arrive before the lunch rush at popular stalls."),
    ("rec_share_portions", "Share portions at the richest stalls."),
    ("rec_start_earlier", "Start earlier so every stall is still open."),
    ("rec_trim_stops", "Drop or shorten a stop to fit budget and appetite."),
    ("recommendations", "Recommended next steps"),
    ("result", "Result"),
    ("score", "Plan score"),
    ("stops", "Stops"),
    ("subtitle", "Market-stall tasting route: walking legs, opening windows, budget and appetite in one timeline."),
    ("sum1", "Total cost"),
    ("sum2", "Total kcal"),
    ("timeline", "Timeline"),
    ("title", "Food Tour Route Planner"),
    ("totalTime", "Total time"),
];
pub const PT: &[(&str, &str)] = &[
    ("alert_closed", "Barraca já fechada na chegada"),
    ("alert_over_budget", "Rota acima do orçamento"),
    ("alert_over_kcal", "Rota acima do teto de apetite"),
    ("alert_wait", "Espera longa antes de abrir"),
    ("alerts", "Alertas"),
    ("arrive", "chega"),
    ("depart", "sai"),
    ("detailHint", "Toque numa parada no destaque para inspecionar."),
    ("error", "Não foi possível planejar. Confira os valores e tente de novo."),
    ("fP1", "Orçamento (total)"),
    ("fP2", "Teto de apetite (kcal)"),
    ("fStart", "Horário de início"),
    ("finish", "Termina"),
    ("footer", "ARA 1831 · roda só em 127.0.0.1 · sem conta, sem telemetria, sem rede externa."),
    ("hero", "Rota das barracas do mercado"),
    ("limits", "Limites honestos: horários, preços e calorias são os valores que você informa; barracas mudam cardápio e horário sem aviso. Confirme no local e cuide das alergias por conta própria — este planejador não confere ingredientes."),
    ("loadDemo", "Recarregar plano demo"),
    ("loading", "Carregando plano demo…"),
    ("minutes", "min"),
    ("noAlerts", "Nenhum alerta neste plano."),
    ("planBtn", "Planejar"),
    ("planHint", "Ajuste os valores e repleneje as paradas demo. Nada sai desta máquina."),
    ("planTitle", "Replanejar com seus ajustes"),
    ("rec_book_ahead", "Chegue antes do pico do almoço nas barracas concorridas."),
    ("rec_share_portions", "Divida porções nas barracas mais fartas."),
    ("rec_start_earlier", "Comece mais cedo para pegar todas as barracas abertas."),
    ("rec_trim_stops", "Corte ou encurte uma parada para caber no orçamento e no apetite."),
    ("recommendations", "Próximos passos recomendados"),
    ("result", "Resultado"),
    ("score", "Nota do plano"),
    ("stops", "Paradas"),
    ("subtitle", "Rota de degustação por barracas de mercado: trechos a pé, janelas de abertura, orçamento e apetite numa linha do tempo."),
    ("sum1", "Custo total"),
    ("sum2", "Kcal total"),
    ("timeline", "Linha do tempo"),
    ("title", "Roteiro de Tour Gastronômico"),
    ("totalTime", "Tempo total"),
];
pub const ES: &[(&str, &str)] = &[
    ("alert_closed", "Puesto ya cerrado al llegar"),
    ("alert_over_budget", "Ruta por encima del presupuesto"),
    ("alert_over_kcal", "Ruta por encima del tope de apetito"),
    ("alert_wait", "Espera larga antes de abrir"),
    ("alerts", "Alertas"),
    ("arrive", "llega"),
    ("depart", "sale"),
    ("detailHint", "Toca una parada en el destacado para inspeccionarla."),
    ("error", "No se pudo planificar. Revisa los valores e inténtalo de nuevo."),
    ("fP1", "Presupuesto (total)"),
    ("fP2", "Tope de apetito (kcal)"),
    ("fStart", "Hora de inicio"),
    ("finish", "Termina"),
    ("footer", "ARA 1831 · funciona solo en 127.0.0.1 · sin cuenta, sin telemetría, sin red externa."),
    ("hero", "Ruta de puestos del mercado"),
    ("limits", "Límites honestos: horarios, precios y calorías son los valores que tú introduces; los puestos cambian menú y horario sin aviso. Confirma en el lugar y cuida las alergias por tu cuenta: este planificador no revisa ingredientes."),
    ("loadDemo", "Recargar plan demo"),
    ("loading", "Cargando plan demo…"),
    ("minutes", "min"),
    ("noAlerts", "Sin alertas en este plan."),
    ("planBtn", "Planificar"),
    ("planHint", "Ajusta los valores y replanifica las paradas demo. Nada sale de esta máquina."),
    ("planTitle", "Replanificar con tus ajustes"),
    ("rec_book_ahead", "Llega antes de la hora punta del almuerzo a los puestos concurridos."),
    ("rec_share_portions", "Comparte porciones en los puestos más abundantes."),
    ("rec_start_earlier", "Empieza más temprano para encontrar todos los puestos abiertos."),
    ("rec_trim_stops", "Quita o acorta una parada para ajustarte al presupuesto y al apetito."),
    ("recommendations", "Próximos pasos recomendados"),
    ("result", "Resultado"),
    ("score", "Nota del plan"),
    ("stops", "Paradas"),
    ("subtitle", "Ruta de degustación por puestos de mercado: tramos a pie, horarios de apertura, presupuesto y apetito en una línea de tiempo."),
    ("sum1", "Coste total"),
    ("sum2", "Kcal total"),
    ("timeline", "Línea de tiempo"),
    ("title", "Ruta de Tour Gastronómico"),
    ("totalTime", "Tiempo total"),
];

pub fn dict_json() -> String {
    let one = |d: &[(&str, &str)]| format!("{{{}}}", d.iter()
        .map(|(k, v)| format!("\"{}\":\"{}\"", k, crate::json::escape(v))).collect::<Vec<_>>().join(","));
    format!("{{\"en\":{},\"pt\":{},\"es\":{}}}", one(EN), one(PT), one(ES))
}
pub fn page() -> String { PAGE.replace("__DICT__", &dict_json()) }

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1831</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;color:#f1f5f9;
background:radial-gradient(900px 480px at 85% -10%,#fb718533,transparent 60%),radial-gradient(700px 420px at -10% 110%,#fb718522,transparent 60%),#0b0f17;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{margin:0;font-size:clamp(28px,4.4vw,46px);letter-spacing:-.02em}
.sub{color:#b6c2d4;max-width:720px;line-height:1.5;margin:8px 0 0}
.pill{display:inline-block;padding:5px 12px;border:1px solid #fb7185;color:#fb7185;border-radius:999px;font-size:13px;font-weight:700;letter-spacing:.06em;text-transform:uppercase}
.langs{display:flex;gap:6px;background:#ffffff12;border:1px solid #ffffff26;padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#cbd5e1;padding:7px 16px;border-radius:999px;font-weight:800;cursor:pointer}
.langs button.on{background:#fb7185;color:#111827}
.hero{margin-top:20px;background:linear-gradient(145deg,#ffffff14,#ffffff06);border:1px solid #ffffff24;border-radius:26px;padding:18px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0008}
.heroSvg{width:100%;height:auto;display:block}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.chip{border:1px solid #ffffff30;background:#0f172acc;color:#e2e8f0;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:650}
.chip.on{background:#fb7185;color:#111827;border-color:#fb7185}
.detail{margin-top:12px;color:#dbe7f5;line-height:1.55;min-height:24px}
.grid{display:grid;grid-template-columns:1.25fr .75fr;gap:18px;margin-top:18px}
.card{background:linear-gradient(160deg,#ffffff12,#ffffff05);border:1px solid #ffffff22;border-radius:24px;padding:20px;backdrop-filter:blur(14px)}
.card h2{margin:0 0 14px;font-size:20px}
.big{font-size:76px;font-weight:900;line-height:1;color:#fb7185}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-top:16px}
.stat{background:#0f172a99;border:1px solid #ffffff1c;border-radius:16px;padding:12px}
.stat b{display:block;font-size:24px;margin-top:4px}.stat span{color:#9fb0c6;font-size:13px}
.stop{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:11px 0;border-bottom:1px solid #ffffff14}
.stop:last-child{border-bottom:0}.stop .when{color:#fb7185;font-weight:800;font-variant-numeric:tabular-nums}
.stop .note{color:#9fb0c6;width:100%;font-size:14px}
.alert{border-left:4px solid #fb7185;background:#ffffff0d;border-radius:10px;padding:10px 12px;margin:8px 0}
ul{margin:8px 0;padding-left:20px;line-height:1.6;color:#dbe7f5}
form{display:grid;gap:12px}.fld{display:grid;gap:6px;color:#cbd5e1;font-weight:650}
.fld input[type=number],.fld input[type=time]{background:#0f172a;border:1px solid #ffffff2e;color:#fff;border-radius:12px;padding:11px 12px;font-size:16px;width:100%}
.fld.check{display:flex;align-items:center;gap:10px}.fld.check input{width:20px;height:20px;accent-color:#fb7185}
.go{background:#fb7185;color:#111827;border:0;border-radius:999px;padding:13px 20px;font-weight:900;font-size:16px;cursor:pointer}
.ghost{background:transparent;color:#fb7185;border:1px solid #fb7185;border-radius:999px;padding:11px 18px;font-weight:800;cursor:pointer}
.limits{color:#9fb0c6;line-height:1.6}footer{color:#7d8da3;margin-top:22px;font-size:14px}
@media(max-width:820px){.grid{grid-template-columns:1fr}.big{font-size:58px}}
</style></head><body><div class="wrap">
<header><div><span class="pill" data-i18n="hero"></span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><svg viewBox="0 0 740 130" class="heroSvg" aria-hidden="true"><g transform="translate(20,18)"><path d="M0 34 L14 8 L86 8 L100 34 Z" fill="#fb7185" opacity="0.95"/><path d="M0 34 q12 12 25 0 q12 12 25 0 q12 12 25 0 q12 12 25 0" fill="none" stroke="#fb7185" stroke-width="4"/><rect x="10" y="44" width="80" height="46" rx="8" fill="#ffffff14" stroke="#ffffff33"/><circle cx="32" cy="66" r="9" fill="#fb7185"/><circle cx="54" cy="60" r="9" fill="#fde68a"/><circle cx="72" cy="68" r="9" fill="#a3e635"/></g><g transform="translate(138,18)"><path d="M0 34 L14 8 L86 8 L100 34 Z" fill="#fb7185" opacity="0.85"/><path d="M0 34 q12 12 25 0 q12 12 25 0 q12 12 25 0 q12 12 25 0" fill="none" stroke="#fb7185" stroke-width="4"/><rect x="10" y="44" width="80" height="46" rx="8" fill="#ffffff14" stroke="#ffffff33"/><circle cx="32" cy="66" r="9" fill="#fb7185"/><circle cx="54" cy="60" r="9" fill="#fde68a"/><circle cx="72" cy="68" r="9" fill="#a3e635"/></g><g transform="translate(256,18)"><path d="M0 34 L14 8 L86 8 L100 34 Z" fill="#fb7185" opacity="0.75"/><path d="M0 34 q12 12 25 0 q12 12 25 0 q12 12 25 0 q12 12 25 0" fill="none" stroke="#fb7185" stroke-width="4"/><rect x="10" y="44" width="80" height="46" rx="8" fill="#ffffff14" stroke="#ffffff33"/><circle cx="32" cy="66" r="9" fill="#fb7185"/><circle cx="54" cy="60" r="9" fill="#fde68a"/><circle cx="72" cy="68" r="9" fill="#a3e635"/></g><g transform="translate(374,18)"><path d="M0 34 L14 8 L86 8 L100 34 Z" fill="#fb7185" opacity="0.65"/><path d="M0 34 q12 12 25 0 q12 12 25 0 q12 12 25 0 q12 12 25 0" fill="none" stroke="#fb7185" stroke-width="4"/><rect x="10" y="44" width="80" height="46" rx="8" fill="#ffffff14" stroke="#ffffff33"/><circle cx="32" cy="66" r="9" fill="#fb7185"/><circle cx="54" cy="60" r="9" fill="#fde68a"/><circle cx="72" cy="68" r="9" fill="#a3e635"/></g><g transform="translate(492,18)"><path d="M0 34 L14 8 L86 8 L100 34 Z" fill="#fb7185" opacity="0.55"/><path d="M0 34 q12 12 25 0 q12 12 25 0 q12 12 25 0 q12 12 25 0" fill="none" stroke="#fb7185" stroke-width="4"/><rect x="10" y="44" width="80" height="46" rx="8" fill="#ffffff14" stroke="#ffffff33"/><circle cx="32" cy="66" r="9" fill="#fb7185"/><circle cx="54" cy="60" r="9" fill="#fde68a"/><circle cx="72" cy="68" r="9" fill="#a3e635"/></g><g transform="translate(610,18)"><path d="M0 34 L14 8 L86 8 L100 34 Z" fill="#fb7185" opacity="0.45"/><path d="M0 34 q12 12 25 0 q12 12 25 0 q12 12 25 0 q12 12 25 0" fill="none" stroke="#fb7185" stroke-width="4"/><rect x="10" y="44" width="80" height="46" rx="8" fill="#ffffff14" stroke="#ffffff33"/><circle cx="32" cy="66" r="9" fill="#fb7185"/><circle cx="54" cy="60" r="9" fill="#fde68a"/><circle cx="72" cy="68" r="9" fill="#a3e635"/></g><path d="M10 118 C 200 96, 420 132, 730 108" fill="none" stroke="#fb7185" stroke-width="3" stroke-dasharray="7 7"/></svg><div class="chips" id="chips"></div><p class="detail" id="detail"></p></section>
<div class="grid">
<section class="card"><h2 data-i18n="score"></h2><div class="big" id="score">–</div>
<div class="stats">
<div class="stat"><span data-i18n="finish"></span><b id="finish">–</b></div>
<div class="stat"><span data-i18n="totalTime"></span><b id="total">–</b></div>
<div class="stat"><span data-i18n="stops"></span><b id="count">–</b></div>
<div class="stat"><span data-i18n="sum1"></span><b id="sum1">–</b></div>
<div class="stat"><span data-i18n="sum2"></span><b id="sum2">–</b></div>
</div>
<h2 style="margin-top:22px" data-i18n="alerts"></h2><div id="alerts"></div>
<h2 style="margin-top:22px" data-i18n="recommendations"></h2><ul id="recs"></ul></section>
<section class="card"><h2 data-i18n="timeline"></h2><div id="stops"></div>
<h2 style="margin-top:24px" data-i18n="planTitle"></h2><p class="limits" data-i18n="planHint"></p>
<form id="form">
<label class="fld"><span data-i18n="fStart"></span><input id="in-start" type="time" value="10:30"></label>
<label class="fld"><span data-i18n="fP1"></span><input id="in-budget" type="number" value="60"></label><label class="fld"><span data-i18n="fP2"></span><input id="in-maxKcal" type="number" value="1800"></label>
<button class="go" type="submit" data-i18n="planBtn"></button>
<button class="ghost" type="button" id="reload" data-i18n="loadDemo"></button>
<p class="detail" id="msg"></p></form></section>
</div>
<section class="card" style="margin-top:18px"><p class="limits" data-i18n="limits"></p></section>
<footer data-i18n="footer"></footer></div>
<script>
var DICIONARIOS = __DICT__;
var lang = localStorage.getItem('ara1831-lang') || 'en';
if (!DICIONARIOS[lang]) lang = 'en';
var demoInput = null, plan = null, selected = 0;
function t(k){ return DICIONARIOS[lang][k] || k; }
function applyLang(){
  document.documentElement.lang = lang === 'pt' ? 'pt-BR' : lang;
  document.title = 'ARA 1831 · ' + t('title');
  document.querySelectorAll('[data-i18n]').forEach(function(el){ el.textContent = t(el.getAttribute('data-i18n')); });
  document.querySelectorAll('.langs button').forEach(function(b){ b.classList.toggle('on', b.getAttribute('data-lang') === lang); });
  if (plan) render();
}
document.querySelectorAll('.langs button').forEach(function(b){
  b.addEventListener('click', function(){ lang = b.getAttribute('data-lang'); localStorage.setItem('ara1831-lang', lang); applyLang(); });
});
function esc(s){ return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;'); }
function render(){
  document.getElementById('score').textContent = Math.round(plan.score);
  document.getElementById('finish').textContent = plan.finish;
  document.getElementById('total').textContent = plan.totalMin + ' ' + t('minutes');
  document.getElementById('count').textContent = plan.items.length;
  document.getElementById('sum1').textContent = plan.summary[0].value;
  document.getElementById('sum2').textContent = plan.summary[1].value;
  var chips = document.getElementById('chips'); chips.innerHTML = '';
  plan.items.forEach(function(it, i){
    var b = document.createElement('button'); b.className = 'chip' + (i === selected ? ' on' : '');
    b.textContent = (i + 1) + '. ' + it.name;
    b.addEventListener('click', function(){ selected = i; render(); });
    chips.appendChild(b);
  });
  var sel = plan.items[selected];
  document.getElementById('detail').textContent = sel ? (sel.name + ' · ' + t('arrive') + ' ' + sel.arrive + ' · ' + t('depart') + ' ' + sel.depart + (sel.note ? ' · ' + sel.note : '')) : t('detailHint');
  document.getElementById('stops').innerHTML = plan.items.map(function(it){
    return '<div class="stop"><span>' + esc(it.name) + '</span><span class="when">' + it.arrive + ' → ' + it.depart + '</span>' +
      (it.note ? '<span class="note">' + esc(it.note) + '</span>' : '') + '</div>';
  }).join('');
  document.getElementById('alerts').innerHTML = plan.alerts.length ? plan.alerts.map(function(al){
    return '<div class="alert"><strong>' + esc(t('alert_' + al.code)) + '</strong>' + (al.item ? ' — ' + esc(al.item) : '') + '</div>';
  }).join('') : '<p class="limits">' + esc(t('noAlerts')) + '</p>';
  document.getElementById('recs').innerHTML = plan.recommendations.map(function(r){ return '<li>' + esc(t('rec_' + r)) + '</li>'; }).join('');
}
function loadDemo(){
  document.getElementById('msg').textContent = t('loading');
  fetch('/api/demo').then(function(r){ return r.json(); }).then(function(d){
    demoInput = d.input; plan = d.plan; selected = 0;
    document.getElementById('msg').textContent = ''; render();
  }).catch(function(){ document.getElementById('msg').textContent = t('error'); });
}
document.getElementById('reload').addEventListener('click', loadDemo);
document.getElementById('form').addEventListener('submit', function(ev){
  ev.preventDefault(); if (!demoInput) return;
  var body = JSON.parse(JSON.stringify(demoInput));
  body.start = document.getElementById('in-start').value || body.start;
  body.budget = Number(document.getElementById('in-budget').value);
  body.maxKcal = Number(document.getElementById('in-maxKcal').value);
  fetch('/api/plan', {method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify(body)})
    .then(function(r){ if (!r.ok) throw new Error('bad'); return r.json(); })
    .then(function(d){ plan = d; selected = 0; document.getElementById('msg').textContent = t('result') + ': ' + Math.round(plan.score) + '/100'; render(); })
    .catch(function(){ document.getElementById('msg').textContent = t('error'); });
});
applyLang(); loadDemo();
</script></body></html>
"##;
