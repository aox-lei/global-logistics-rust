use global_logistics_rust::{detect_domestic, detect_global};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [number] => detect_global(number),
        [flag, number] if flag == "--domestic" => detect_domestic(number),
        _ => {
            eprintln!("用法：detect [--domestic] <运单号>");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "{:?}  允许自动填写：{}",
        result.status,
        result.can_auto_fill()
    );
    for carrier in result.candidates {
        println!("{} ({}) {:?}", carrier.name, carrier.code, carrier.channel);
    }
    ExitCode::SUCCESS
}
