fn main() {
    if let Err(error) = bankai_cli::run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
