use std::env;

pub mod day01;

use day01::day01;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("Please specify a solution name, e.g. 'day01'")
    }
    let input: &str = &args[1];
    match input {
        "day01" => day01(),
        &_ => todo!(),
    }
}
