
use std::io::{Read,Write}; use std::net::TcpListener;
use crate::nucleo::{demo_json,parse_scenario,result_json,simulate};
pub fn pagina_html()->&'static str{include_str!("pagina.html")}
fn reply(stream:&mut std::net::TcpStream,ctype:&str,body:&str){
 let msg=format!("HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",ctype,body.len(),body);
 let _=stream.write_all(msg.as_bytes());
}
pub fn serve()->std::io::Result<()>{
 let listener=TcpListener::bind(("127.0.0.1",crate::PORTA))?;
 println!("ARA 1259 at http://127.0.0.1:{}",crate::PORTA);
 for stream in listener.incoming(){ if let Ok(mut s)=stream{
  let mut buf=[0u8;65536]; let n=s.read(&mut buf).unwrap_or(0);
  let req=String::from_utf8_lossy(&buf[..n]).to_string();
  let first=req.lines().next().unwrap_or("").to_string();
  let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
  if first.starts_with("GET /api/health"){reply(&mut s,"application/json",&crate::health_json())}
  else if first.starts_with("GET /api/demo"){reply(&mut s,"application/json",&demo_json())}
  else if first.starts_with("POST /api/simulate"){reply(&mut s,"application/json",&result_json(&simulate(&parse_scenario(body))))}
  else{reply(&mut s,"text/html; charset=utf-8",pagina_html())}
 }}
 Ok(())
}
