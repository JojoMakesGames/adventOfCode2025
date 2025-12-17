// Automatically discovers and includes all dayXX modules from src/
include!(concat!(env!("OUT_DIR"), "/days.rs"));

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let day = if args.len() > 1 {
        args[1].parse::<usize>().unwrap_or(1)
    } else {
        1
    };

    if let Some(solver) = get_solver(day) {
        solver();
    } else {
        println!("Day {} not implemented yet", day);
    }
}
