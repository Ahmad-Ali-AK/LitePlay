mod ffi;
mod player;
mod playlist;
mod state_store;
mod ui;

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|a| a == "--version" || a == "-v") {
        println!("liteplay {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "LitePlay {} — Lightweight VLC-like media player (Rust + GTK4 + libmpv)\n\
             Usage: liteplay [FILE|FOLDER|URL|PLAYLIST]...\n\
             \n\
             Options:\n\
               -h, --help       Show this help message\n\
               -v, --version    Show version information",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }

    let code = ui::app::run(args);
    std::process::exit(code);
}
