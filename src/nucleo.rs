
#[derive(Clone,Debug,PartialEq)]
pub struct Scenario{pub initial:f64,pub inflow:f64,pub outflow:f64,pub inflow_growth:f64,pub outflow_growth:f64,pub months:usize,pub shock_month:usize,pub shock:f64}
impl Default for Scenario{fn default()->Self{Self{initial:20000.0,inflow:18000.0,outflow:15500.0,inflow_growth:2.0,outflow_growth:1.0,months:12,shock_month:6,shock:-8000.0}}}
#[derive(Clone,Debug)]
pub struct Month{pub month:usize,pub inflow:f64,pub outflow:f64,pub net:f64,pub balance:f64}
#[derive(Clone,Debug)]
pub struct Result{pub months:Vec<Month>,pub closing:f64,pub minimum:f64,pub negative_months:usize,pub total_in:f64,pub total_out:f64,pub runway:usize}
pub fn simulate(s:&Scenario)->Result{
 let months=s.months.clamp(1,60); let mut bal=s.initial; let mut min=bal; let mut neg=0; let mut tin=0.0; let mut tout=0.0; let mut runway=months; let mut out=Vec::new();
 for m in 1..=months{
  let inf=s.inflow*(1.0+s.inflow_growth/100.0).powi((m-1) as i32);
  let outf=s.outflow*(1.0+s.outflow_growth/100.0).powi((m-1) as i32);
  let shock=if m==s.shock_month{s.shock}else{0.0};
  let net=inf-outf+shock; bal+=net; tin+=inf; tout+=outf;
  if bal<min{min=bal} if bal<0.0{neg+=1; if runway==months{runway=m-1}}
  out.push(Month{month:m,inflow:inf,outflow:outf,net,balance:bal});
 }
 Result{months:out,closing:bal,minimum:min,negative_months:neg,total_in:tin,total_out:tout,runway}
}
pub fn variants(s:&Scenario)->Vec<(&'static str,Result)>{
 let mut opt=s.clone(); opt.inflow*=1.15; opt.outflow*=0.95;
 let mut pes=s.clone(); pes.inflow*=0.85; pes.outflow*=1.10;
 vec![("base",simulate(s)),("optimistic",simulate(&opt)),("pessimistic",simulate(&pes))]
}
fn num(json:&str,key:&str,def:f64)->f64{
 let pat=format!("\"{}\"",key);
 if let Some(i)=json.find(&pat){ let rest=&json[i+pat.len()..];
  if let Some(c)=rest.find(':'){ let tail=rest[c+1..].trim_start();
   let end=tail.find(|ch:char| !(ch.is_ascii_digit()||ch=='-'||ch=='.'||ch=='e'||ch=='E'||ch=='+')).unwrap_or(tail.len());
   if let Ok(v)=tail[..end].parse::<f64>(){return v} } }
 def
}
pub fn parse_scenario(json:&str)->Scenario{let d=Scenario::default();Scenario{
 initial:num(json,"initial",d.initial),inflow:num(json,"inflow",d.inflow),outflow:num(json,"outflow",d.outflow),
 inflow_growth:num(json,"inflow_growth",d.inflow_growth),outflow_growth:num(json,"outflow_growth",d.outflow_growth),
 months:num(json,"months",d.months as f64) as usize,shock_month:num(json,"shock_month",d.shock_month as f64) as usize,shock:num(json,"shock",d.shock)}}
pub fn result_json(r:&Result)->String{
 let items:Vec<String>=r.months.iter().map(|m|format!("{{\"name\":\"M{}\",\"value\":{:.2},\"detail\":{:.2},\"bucket\":\"{}\"}}",m.month,m.balance,m.net,if m.balance>=0.0{"positive"}else{"negative"})).collect();
 format!("{{\"headline\":{:.2},\"summary\":{{\"closing\":{:.2},\"minimum\":{:.2},\"negative_months\":{},\"total_in\":{:.2},\"total_out\":{:.2},\"runway\":{}}},\"items\":[{}]}}",
  r.closing,r.closing,r.minimum,r.negative_months,r.total_in,r.total_out,r.runway,items.join(","))
}
pub fn demo_json()->String{result_json(&simulate(&Scenario::default()))}
pub fn demo_text()->String{
 let s=Scenario::default(); let mut out=String::from("ARA 1259 — Cash Flow Simulator (demo, 2026-12-17)\n");
 for (name,r) in variants(&s){ out+=&format!("- {:<12} closing {:>10.2}  minimum {:>10.2}  negative {}  runway {} months\n",name,r.closing,r.minimum,r.negative_months,r.runway); }
 let r=simulate(&s); out+=&format!("base totals: inflow {:.2} · outflow {:.2} · {} months\n",r.total_in,r.total_out,r.months.len()); out
}
