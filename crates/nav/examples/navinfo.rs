use std::process::ExitCode;

use nav::{NavMesh, ATTRIBUTE_NAMES};

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: navinfo <file.nav>");
        return ExitCode::from(2);
    };
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::from(1);
        }
    };
    let t = std::time::Instant::now();
    let mesh = match NavMesh::from_bytes(&data) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::from(1);
        }
    };
    let parse_ms = t.elapsed().as_secs_f64() * 1000.0;
    let s = mesh.stats();
    println!("file            {path} ({} bytes, parsed in {parse_ms:.2} ms)", data.len());
    println!("version         {} sub {}", mesh.version, mesh.sub_version);
    println!("bsp size        {}", mesh.bsp_size);
    println!("analyzed        {}", mesh.analyzed);
    println!("places          {} (unnamed areas: {})", s.places, mesh.has_unnamed_areas);
    for (i, p) in mesh.places.iter().enumerate().take(32) {
        println!("  [{}] {p}", i + 1);
    }
    println!("areas           {} ({} with place, {} flat, {} degenerate)", s.areas, s.areas_with_place, s.flat_areas, s.degenerate_areas);
    println!("bounds          ({:.1}, {:.1}, {:.1}) .. ({:.1}, {:.1}, {:.1})", s.bounds_min.x, s.bounds_min.y, s.bounds_min.z, s.bounds_max.x, s.bounds_max.y, s.bounds_max.z);
    println!("walkable xy     {:.0} u^2", s.total_area_xy);
    println!(
        "connections     {} (back-opposite {}, back-any {}, one-way {}, self {}, dup {})",
        s.connections, s.connections_back_opposite, s.connections_back_any, s.one_way_connections, s.self_connections, s.duplicate_connections
    );
    println!("components      {} (largest {}, isolated areas {})", s.components, s.largest_component, s.isolated_areas);
    println!("ladders         {} (area->ladder links {}, ladder->area refs {})", s.ladders, s.ladder_links, s.ladder_area_refs);
    println!("hiding spots    {}", s.hiding_spots);
    println!("encounters      {} paths, {} spots", s.encounter_paths, s.encounter_spots);
    println!("approach spots  {}", s.approach_spots);
    println!(
        "visibility      {} refs ({} unresolved), {} inherit",
        s.visible_area_refs, s.unresolved_visibility_refs, s.inherit_visibility_refs
    );
    println!("grid            {}x{} cells, max {} areas/cell", s.grid_size.0, s.grid_size.1, s.max_cell_occupancy);
    println!("custom data     {} trailing bytes", mesh.custom_data.len());
    println!("load report     {:?}", mesh.load_report);
    println!("attributes");
    for (bit, count) in &s.attribute_counts {
        let name = ATTRIBUTE_NAMES.iter().find(|(b, _)| b == bit).map(|(_, n)| *n).unwrap_or("?");
        println!("  {bit:#010x} {name:<14} {count}");
    }
    for (i, l) in mesh.ladders().iter().enumerate().take(16) {
        println!(
            "ladder[{i}] id {} w {:.1} len {:.1} dir {} top ({:.0},{:.0},{:.0}) bottom ({:.0},{:.0},{:.0}) areas {:?}",
            l.id(),
            l.width,
            l.length,
            l.dir,
            l.top.x,
            l.top.y,
            l.top.z,
            l.bottom.x,
            l.bottom.y,
            l.bottom.z,
            l.connected_areas().map(|a| a.map(|a| mesh.area(a).id()))
        );
    }
    match mesh.to_bytes() {
        Ok(out) => println!("round trip      {}", if out == data { "byte-identical" } else { "DIFFERS" }),
        Err(e) => println!("round trip      error: {e}"),
    }
    ExitCode::SUCCESS
}
