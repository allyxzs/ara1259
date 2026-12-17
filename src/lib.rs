
pub mod nucleo; pub mod grafico; pub mod web;
pub const PORTA: u16 = 12590;
pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1259\",\"porta\":{}}}", PORTA) }
