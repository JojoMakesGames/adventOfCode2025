use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    let src_dir = Path::new("src");
    let mut days = Vec::new();

    // Find all dayXX directories
    if let Ok(entries) = fs::read_dir(src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with("day") && name.len() >= 5 {
                        if let Ok(day_num) = name[3..].parse::<u32>() {
                            days.push((day_num, name.to_string()));
                        }
                    }
                }
            }
        }
    }

    days.sort_by_key(|(num, _)| *num);

    // Generate the days.rs file
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("days.rs");
    let mut f = fs::File::create(&dest_path).unwrap();

    // Write module declarations with explicit absolute paths
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    for (_, name) in &days {
        writeln!(f, "#[path = \"{}/src/{}/mod.rs\"]", manifest_dir, name).unwrap();
        writeln!(f, "mod {};", name).unwrap();
    }
    writeln!(f).unwrap();

    // Write the get_solver function
    writeln!(f, "pub fn get_solver(day: usize) -> Option<fn()> {{").unwrap();
    writeln!(f, "    match day {{").unwrap();
    for (num, name) in &days {
        writeln!(f, "        {} => Some({}::solve),", num, name).unwrap();
    }
    writeln!(f, "        _ => None,").unwrap();
    writeln!(f, "    }}").unwrap();
    writeln!(f, "}}").unwrap();

    println!("cargo:rerun-if-changed=src");
}
