use antena_core::examples::{EXAMPLES, report};
use antena_core::{half_wave_dipole_m, parse_gw};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["--version"] => println!("antena {}", env!("CARGO_PKG_VERSION")),
        ["dipole", mhz] => match mhz.parse::<f64>() {
            Ok(f) if f > 0.0 => println!("{:.3} m", half_wave_dipole_m(f)),
            _ => usage(),
        },
        ["gw", card] => match parse_gw(card) {
            Ok(w) => println!(
                "length {:.4} m, segment {:.4} m",
                w.length(),
                w.segment_length()
            ),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        ["example", name, mhz] => example(name, mhz, None),
        ["example", name, mhz, "--svg", file] => example(name, mhz, Some(file)),
        _ => usage(),
    }
}

/// Print the report of a classic example; optionally write the polar diagrams as SVG.
fn example(name: &str, mhz: &str, svg: Option<&str>) {
    let Ok(f) = mhz.parse::<f64>() else { usage() };
    if f <= 0.0 {
        usage();
    }
    let Some(r) = report(name, f) else { usage() };
    print!("{}", r.text);
    if let Some(path) = svg {
        if let Err(e) = std::fs::write(path, r.svg) {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        }
        println!("pattern written to {path}");
    }
}

fn usage() -> ! {
    eprintln!(
        "usage: antena dipole MHZ | gw \"GW ...\" | example {} MHZ [--svg FILE] | --version",
        EXAMPLES.join("|")
    );
    std::process::exit(2);
}
