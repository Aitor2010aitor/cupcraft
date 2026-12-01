use std::sync::{Arc, Mutex};
fn main() {
    let id = cupcraft_capcut::encode_path(&std::env::args().nth(1).unwrap());
    let allowed = Arc::new(Mutex::new(Default::default()));
    match cupcraft_capcut::read_draft(&id, &allowed) {
        Ok(v) => println!("{}", serde_json::to_string(&v).unwrap()),
        Err(e) => println!("ERR {e}"),
    }
}
