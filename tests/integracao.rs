
use ara1259::nucleo::*;
use std::collections::BTreeSet;
#[test] fn base_demo_is_deterministic(){
 let r=simulate(&Scenario::default());
 assert_eq!(r.months.len(),12); assert!(r.closing>20000.0); assert_eq!(r.negative_months,0); assert_eq!(r.runway,12);
 assert_eq!(demo_text(),demo_text());
}
#[test] fn shock_can_drive_negative_and_runway(){
 let s=Scenario{initial:1000.0,inflow:5000.0,outflow:6000.0,inflow_growth:0.0,outflow_growth:0.0,months:6,shock_month:2,shock:-3000.0};
 let r=simulate(&s); assert!(r.negative_months>=4); assert!(r.runway<6); assert!(r.minimum<r.closing||r.minimum<0.0);
}
#[test] fn variants_order_optimistic_above_pessimistic(){
 let v=variants(&Scenario::default());
 assert!(v[1].1.closing>v[0].1.closing && v[0].1.closing>v[2].1.closing);
}
#[test] fn parse_scenario_reads_example_fields(){
 let s=parse_scenario("{\"initial\": 5000, \"inflow\": 9000, \"months\": 3}");
 assert_eq!(s.initial,5000.0); assert_eq!(s.inflow,9000.0); assert_eq!(s.months,3);
}
#[test] fn grafico_is_deterministic_svg(){
 let g=ara1259::grafico::grafico_svg(); assert_eq!(g,ara1259::grafico::grafico_svg());
 assert!(g.contains("<svg")&&g.contains("#ff8a1e"));
}
#[test] fn health_shape(){assert_eq!(ara1259::health_json(),"{\"ok\":true,\"agente\":\"ara1259\",\"porta\":12590}");}
fn keys_of(json:&str,lang:&str)->BTreeSet<String>{
 // crude: extract segment for lang then quoted keys followed by colon
 let start=json.find(&format!("\"{}\":{{",lang)).unwrap();
 let seg=&json[start..]; let end=seg.find("},\"").unwrap_or(seg.len()-1);
 let seg=&seg[..end]; let mut keys=BTreeSet::new(); let bytes:Vec<char>=seg.chars().collect(); let mut i=0;
 while i<bytes.len(){ if bytes[i]=='"'{ let mut j=i+1; let mut s=String::new();
   while j<bytes.len()&&bytes[j]!='"'{ if bytes[j]=='\\'{j+=1;} if j<bytes.len(){s.push(bytes[j]);} j+=1; }
   let mut k=j+1; while k<bytes.len()&&(bytes[k]==' '){k+=1;}
   if k<bytes.len()&&bytes[k]==':'&&s!=lang{keys.insert(s);} i=j+1; } else {i+=1;} }
 keys
}
#[test] fn trilingual_page_and_readmes(){
 let html=ara1259::web::pagina_html();
 for l in ["en","pt","es"]{assert!(html.contains(&format!("data-lang=\"{}\"",l)));}
 assert!(html.contains("localStorage.getItem(\"ara1259-lang\") || \"en\""));
 assert!(html.contains("localStorage.setItem(\"ara1259-lang\""));
 assert!(html.contains("<html lang=\"en\">"));
 let start=html.find("id=\"i18n-data\"").unwrap();
 let tail=&html[start..]; let json=&tail[..tail.find("</script>").unwrap()];
 let en=keys_of(json,"en"); assert!(en.len()>=15);
 assert_eq!(keys_of(json,"pt"),en); assert_eq!(keys_of(json,"es"),en);
 for f in ["README.md","README.pt-BR.md","README.es.md"]{
   let txt=std::fs::read_to_string(f).unwrap_or_else(|_|panic!("missing {}",f));
   for other in ["README.md","README.pt-BR.md","README.es.md"]{assert!(txt[..1200.min(txt.len())].contains(other),"{} links {}",f,other);}
   assert!(txt.contains("assets/demo.gif")&&txt.contains("127.0.0.1:12590"));
 }
}
