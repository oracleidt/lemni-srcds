use crate::{flags, Exclusive, Prop, PropType, RawDump, RawProp};
use std::sync::Arc;

fn collect_excludes(raw: &RawDump, table: &str, out: &mut Vec<(String, String)>, depth: usize) {
    if depth > 64 {
        return;
    }
    let Some(props) = raw.tables.get(table) else { return };
    for p in props {
        if p.flags & flags::EXCLUDE != 0 {
            if let Some(dt) = &p.exclude {
                out.push((dt.clone(), p.name.clone()));
            }
        } else if p.kind == 6 {
            if let Some(t) = &p.table {
                collect_excludes(raw, t, out, depth + 1);
            }
        }
    }
}

fn exclusive_for(table: &str, cur: Exclusive) -> Exclusive {
    match table {
        "DT_LocalPlayerExclusive" | "DT_HL2MPLocalPlayerExclusive" | "DT_LocalWeaponData" | "DT_LocalActiveWeaponData" | "DT_HL2Local" | "DT_GMODLocalPlayerExclusive" => Exclusive::OwnerOnly,
        "DT_NonLocalPlayerExclusive" | "DT_HL2MPNonLocalPlayerExclusive" | "DT_GMODNonLocalPlayerExclusive" => Exclusive::OthersOnly,
        _ => cur,
    }
}

fn utlvector_name(table: &str) -> Option<&str> {
    let rest = table.strip_prefix("_ST_")?;
    let cut = rest.rfind('_')?;
    Some(&rest[..cut])
}

fn to_prop_in(table: &str, prefix: &str, p: &RawProp, array_elem: Option<Arc<Prop>>, exclusive: Exclusive) -> Prop {
    let mut prop = to_prop(p, array_elem, exclusive);
    if !prefix.is_empty() {
        prop.name = format!("{prefix}{}", p.name);
    } else if let Some(v) = utlvector_name(table) {
        prop.name = format!("{v}.{}", p.name);
    } else if table.starts_with("m_") {
        prop.name = format!("{table}.{}", p.name);
    }
    prop
}

fn to_prop(p: &RawProp, array_elem: Option<Arc<Prop>>, exclusive: Exclusive) -> Prop {
    Prop {
        exclusive,
        name: p.name.clone(),
        kind: PropType::from_i32(p.kind).unwrap_or(PropType::Int),
        flags: p.flags,
        bits: p.bits.max(0) as u32,
        low: p.low,
        high: p.high,
        high_low_mul: p.high_low_mul,
        elements: p.elements.max(0) as u32,
        array_elem,
    }
}

struct Builder<'a> {
    raw: &'a RawDump,
    excludes: Vec<(String, String)>,
    out: Vec<Arc<Prop>>,
}

impl Builder<'_> {
    fn excluded(&self, table: &str, prop: &str) -> bool {
        self.excludes.iter().any(|(t, p)| t == table && p == prop)
    }

    fn build_hierarchy(&mut self, table: &str, prefix: &str, depth: usize, ex: Exclusive) {
        let mut non_dt: Vec<Arc<Prop>> = Vec::new();
        self.iterate(table, prefix, &mut non_dt, depth, ex);
        self.out.extend(non_dt);
    }

    fn iterate(&mut self, table: &str, prefix: &str, non_dt: &mut Vec<Arc<Prop>>, depth: usize, ex: Exclusive) {
        let ex = exclusive_for(table, ex);
        if depth > 64 {
            return;
        }
        let Some(props) = self.raw.tables.get(table) else { return };
        for (i, p) in props.iter().enumerate() {
            if p.flags & flags::EXCLUDE != 0 || p.flags & flags::INSIDEARRAY != 0 || self.excluded(table, &p.name) {
                continue;
            }
            if p.kind == 6 {
                let Some(child) = p.table.clone() else { continue };
                let child_prefix = match utlvector_name(table) {
                    Some(v) if !child.starts_with("_LPT_") => format!("{prefix}{v}.{}.", p.name),
                    _ => prefix.to_string(),
                };
                if p.flags & flags::COLLAPSIBLE != 0 {
                    self.iterate(&child, &child_prefix, non_dt, depth + 1, ex);
                } else {
                    self.build_hierarchy(&child, &child_prefix, depth + 1, ex);
                }
            } else if p.kind == 5 {
                let elem = if i > 0 { Some(Arc::new(to_prop(&props[i - 1], None, ex))) } else { None };
                non_dt.push(Arc::new(to_prop_in(table, prefix, p, elem, ex)));
            } else {
                non_dt.push(Arc::new(to_prop_in(table, prefix, p, None, ex)));
            }
        }
    }
}

pub fn sort_by_priority(props: &mut [Arc<Prop>]) {
    let mut start = 0usize;
    loop {
        let mut found = false;
        for i in start..props.len() {
            if props[i].flags & flags::CHANGES_OFTEN != 0 {
                props.swap(i, start);
                start += 1;
                found = true;
                break;
            }
        }
        if !found {
            return;
        }
    }
}

pub fn flatten_table(raw: &RawDump, table: &str) -> Vec<Arc<Prop>> {
    let mut excludes = Vec::new();
    collect_excludes(raw, table, &mut excludes, 0);
    let mut b = Builder { raw, excludes, out: Vec::new() };
    b.build_hierarchy(table, "", 0, Exclusive::All);
    let mut out = b.out;
    sort_by_priority(&mut out);
    out
}
