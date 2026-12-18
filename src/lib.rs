
pub mod json; pub mod pagina;
use json::Json;
#[derive(Debug,Clone)] pub struct Item{pub name:String,pub value:f64,pub detail:String}
#[derive(Debug,Clone)] pub struct Analysis{pub summary:Vec<(String,String)>,pub items:Vec<Item>,pub headline:String}
pub fn fmt2(v:f64)->String{format!("{v:.2}")}
pub fn result_json(a:&Analysis)->String{
 let sum=a.summary.iter().map(|(k,v)|format!("\"{}\":\"{}\"",json::esc(k),json::esc(v))).collect::<Vec<_>>().join(",");
 let items=a.items.iter().map(|i|format!("{{\"name\":\"{}\",\"value\":{},\"detail\":\"{}\"}}",json::esc(&i.name),fmt2(i.value),json::esc(&i.detail))).collect::<Vec<_>>().join(",");
 format!("{{\"agent\":\"ara1843\",\"summary\":{{{sum}}},\"items\":[{items}]}}")}
pub fn chart_svg(a:&Analysis)->String{
 let mx=a.items.iter().map(|i|i.value).fold(1.0f64,f64::max);let w=760;let bh=34;let h=70+a.items.len()*(bh+12);
 let mut rows=String::new();
 for (i,it) in a.items.iter().enumerate(){let y=56+i*(bh+12);let bw=(4.0f64).max((w as f64-300.0)*it.value/mx);
  rows.push_str(&format!("<text x=\"24\" y=\"{}\" fill=\"#dbeafe\" font-size=\"15\">{}</text><rect x=\"230\" y=\"{y}\" width=\"{bw:.1}\" height=\"{bh}\" rx=\"9\" fill=\"#818cf8\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#e8eef7\" font-size=\"15\">{:.2}</text>\n",y+22,xml(&it.name),238.0+bw,y+22,it.value));}
 format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"#070b14\"/><text x=\"24\" y=\"34\" fill=\"#818cf8\" font-size=\"20\" font-weight=\"bold\">Comfort score (demo)</text>\n{rows}</svg>\n")}
pub fn xml(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")}
pub fn demo_analysis()->Analysis{analyze(&json::parse(DEMO_JSON).expect("demo json")).expect("demo analysis")}
pub fn demo_text()->String{let a=demo_analysis();let mut o=format!("ARA 1843 — Night Bus Planner (demo, 2026-12-18)\n");
 for i in &a.items{o.push_str(&format!("- {:<22} {}\n",i.name,i.detail));}o.push_str(&a.headline);o.push('\n');o}

pub const DEMO_JSON:&str=r#"{"routes": [{"name": "Aurora Express", "depart_h": 21.5, "duration_h": 9.5, "stops": 2, "pitch_cm": 102, "recline_deg": 145, "price": 189}, {"name": "Via Láctea", "depart_h": 22.25, "duration_h": 11, "stops": 4, "pitch_cm": 88, "recline_deg": 125, "price": 129}, {"name": "Coruja Sul", "depart_h": 20.75, "duration_h": 8, "stops": 1, "pitch_cm": 96, "recline_deg": 138, "price": 215}, {"name": "Madrugada Bus", "depart_h": 23, "duration_h": 7.5, "stops": 3, "pitch_cm": 80, "recline_deg": 115, "price": 99}]}"#;
pub fn clock(h:f64)->String{let m=((h.rem_euclid(24.0))*60.0).round() as i64;format!("{:02}:{:02}",(m/60)%24,m%60)}
pub fn analyze(input:&Json)->Result<Analysis,String>{
 let routes=input.get("routes").and_then(|v|v.arr()).ok_or("expected {\"routes\":[...]}")?;
 if routes.is_empty(){return Err("routes must not be empty".into())}
 let mut items=Vec::new();let mut best=(String::new(),-1.0f64);let mut cheapest=(String::new(),f64::MAX);let mut most_sleep=(String::new(),-1.0f64);
 for r in routes{
  let name=r.req_str("name")?;let depart=r.req_num("depart_h")?;let dur=r.req_num("duration_h")?;let stops=r.req_num("stops")?;
  let pitch=r.req_num("pitch_cm")?;let recline=r.req_num("recline_deg")?;let price=r.req_num("price")?;
  if dur<=0.0||price<0.0||stops<0.0{return Err(format!("{name}: duration_h > 0, price/stops >= 0"))}
  if !(0.0..24.0).contains(&depart){return Err(format!("{name}: depart_h must be in [0,24)"))}
  let arrival=depart+dur;let sleep=(dur*0.75-stops*0.25).max(0.0);
  let comfort=(((pitch-70.0)/40.0*60.0).clamp(0.0,60.0)+((recline-90.0)/70.0*40.0).clamp(0.0,40.0)-stops*2.0).clamp(0.0,100.0);
  if comfort>best.1{best=(name.clone(),comfort)}if price<cheapest.1{cheapest=(name.clone(),price)}if sleep>most_sleep.1{most_sleep=(name.clone(),sleep)}
  items.push(Item{name:name.clone(),value:(comfort*100.0).round()/100.0,detail:format!("dep {} → arr {} · {dur:.1}h · {stops:.0} stops · sleep ~{sleep:.1}h · comfort {comfort:.2}/100 · price {price:.2}",clock(depart),clock(arrival))});
 }
 Ok(Analysis{summary:vec![("best_comfort".into(),format!("{} ({:.2})",best.0,best.1)),("cheapest".into(),format!("{} ({})",cheapest.0,fmt2(cheapest.1))),("most_sleep".into(),format!("{} ({:.1}h)",most_sleep.0,most_sleep.1))],
  headline:format!("best comfort {} {:.2} · cheapest {} {} · most sleep {} {:.1}h",best.0,best.1,cheapest.0,fmt2(cheapest.1),most_sleep.0,most_sleep.1),items})}
