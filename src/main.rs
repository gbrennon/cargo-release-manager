fn main() {
    if let Err(error) = cargo_release_manager_cli::run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
