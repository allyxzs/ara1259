
use ara1259::nucleo::{demo_text,parse_scenario,simulate,variants};
fn main(){
 let args:Vec<String>=std::env::args().skip(1).collect();
 match args.first().map(|s|s.as_str()){
  Some("--version")|Some("version")=>println!("ara1259 1.0.0"),
  Some("demo")|None=>print!("{}",demo_text()),
  Some("simulate")=>{
    let path=args.get(1).map(|s|s.as_str()).unwrap_or("exemplo/cenario.json");
    let txt=std::fs::read_to_string(path).unwrap_or_else(|e|{eprintln!("cannot read {}: {}",path,e);std::process::exit(2)});
    let s=parse_scenario(&txt);
    for (name,r) in variants(&s){println!("{}: closing {:.2} minimum {:.2} negative {} runway {}",name,r.closing,r.minimum,r.negative_months,r.runway)}
    let r=simulate(&s); println!("months {} total_in {:.2} total_out {:.2}",r.months.len(),r.total_in,r.total_out);
  }
  Some("grafico")=>{
    let path=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
    std::fs::write(path,ara1259::grafico::grafico_svg()).expect("write grafico");
    println!("wrote {}",path);
  }
  Some("serve")=>{ara1259::web::serve().expect("serve");}
  Some(other)=>{eprintln!("unknown command: {}\nusage: ara1259 [demo|simulate <file>|grafico [path]|serve|--version]",other);std::process::exit(2)}
 }
}
