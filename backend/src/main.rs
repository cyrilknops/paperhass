//! PaperHass backend. AppLoad starts it with argv[1] = unix socket path.

mod app;
mod config;
mod ha;
mod ipc;
mod protocol;
mod thuis;
mod tls;

#[cfg(test)]
mod tests;

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--version") {
        println!("paperhass-backend {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    tls::init();
    let Some(socket) = args.get(1) else {
        eprintln!("usage: paperhass-backend <appload-socket>");
        std::process::exit(2);
    };
    let fd = match ipc::connect(socket) {
        Ok(fd) => fd,
        Err(e) => {
            eprintln!("[main] {e:#}");
            std::process::exit(1);
        }
    };
    let (sender, rx) = ipc::start(fd);
    let path = config::path();
    eprintln!(
        "[main] paperhass-backend {} config={}",
        env!("CARGO_PKG_VERSION"),
        path.display()
    );
    app::App::new(path, sender).run(rx).await;
    eprintln!("[main] frontend closed, exit");
}
