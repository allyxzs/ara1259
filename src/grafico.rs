
use crate::nucleo::{simulate,Scenario};
pub fn grafico_svg()->String{
 let r=simulate(&Scenario::default());
 let max=r.months.iter().map(|m|m.balance.abs()).fold(1.0f64,f64::max);
 let mut bars=String::new();
 for (i,m) in r.months.iter().enumerate(){
  let h=(m.balance.abs()/max*260.0).max(4.0); let x=70+i*72; let y=360.0-h;
  let fill=if m.balance>=0.0{"#ff8a1e"}else{"#ff4d5e"};
  bars+=&format!("<rect x=\"{}\" y=\"{:.1}\" width=\"48\" height=\"{:.1}\" rx=\"8\" fill=\"{}\"/><text x=\"{}\" y=\"392\" text-anchor=\"middle\" font-size=\"15\" fill=\"#aab6c6\">M{}</text>",x,y,h,fill,x+24,m.month);
 }
 format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 980 430\"><rect width=\"980\" height=\"430\" rx=\"24\" fill=\"#0b0e14\"/><text x=\"48\" y=\"56\" font-family=\"sans-serif\" font-size=\"30\" font-weight=\"700\" fill=\"#eef2f7\">ARA 1259 — monthly balance (base)</text><line x1=\"48\" y1=\"360\" x2=\"932\" y2=\"360\" stroke=\"#ffffff33\"/>{}</svg>\n",bars)
}
