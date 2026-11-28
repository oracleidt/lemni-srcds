use proto::msg::Msg;
use stringtable::StringTable;

#[derive(Default)]
pub struct TableTracker {
    pub tables: Vec<StringTable>,
}

impl TableTracker {
    pub fn feed(&mut self, m: &Msg) {
        match m {
            Msg::CreateStringTable(c) => {
                let id = self.tables.len();
                match StringTable::from_create(id, c) {
                    Ok(t) => self.tables.push(t),
                    Err(e) => eprintln!("table {} parse error {e}", c.name),
                }
            }
            Msg::UpdateStringTable { table_id, changed, data } => {
                if let Some(t) = self.tables.get_mut(*table_id as usize) {
                    if let Err(e) = t.parse_update(&mut data.reader(), *changed as usize) {
                        eprintln!("update {} error {e}", t.name);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn dump(&self, out_dir: &str) {
        std::fs::create_dir_all(out_dir).ok();
        for t in &self.tables {
            println!("table {:>2} {:<22} entries {:>5}/{:<5} fixed {:?}", t.id, t.name, t.len(), t.max_entries(), t.userdata_fixed);
            let mut s = String::new();
            for (i, e) in t.entries.iter().enumerate() {
                let ud = e.userdata.as_ref().map(|d| d.iter().map(|b| format!("{b:02x}")).collect::<String>()).unwrap_or_default();
                s.push_str(&format!("{i}\t{}\t{}\n", e.string, ud));
            }
            std::fs::write(format!("{out_dir}/{:02}_{}.tsv", t.id, t.name), s).ok();
        }
    }
}
