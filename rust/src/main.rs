mod capture;
mod cursor;
mod encoder;
mod input;
mod server;
mod virtual_display;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let password = std::env::var("SM_PASSWORD")
        .unwrap_or_else(|_| generate_password());

    let frame_rx  = capture::start_capture(0)?;
    let input_tx  = input::start(0)?;
    let _display  = virtual_display::VirtualDisplay::setup();

    print_server_info(5000, &password);

    tokio::select! {
        result = server::run(5000, password, frame_rx, input_tx) => result?,
        _ = tokio::signal::ctrl_c() => {
            println!("\n  Encerrando...");
        }
    }

    Ok(())
}

fn generate_password() -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..6)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

fn get_local_ip() -> Option<String> {
    use std::net::UdpSocket;
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

fn print_server_info(port: u16, password: &str) {
    println!();
    println!("╔══════════════════════════════════════╗");
    println!("║     Second Monitor — Rust Rewrite    ║");
    println!("╚══════════════════════════════════════╝");
    println!();

    if let Some(ip) = get_local_ip() {
        println!("  Acesse no browser:");
        println!("  → http://{}:{}", ip, port);
        println!("  → http://localhost:{}", port);
    } else {
        println!("  → http://localhost:{}", port);
    }

    println!();
    println!("  Senha: {}", password);
    println!("  (ou defina SM_PASSWORD=suasenha para usar senha fixa)");
    println!();
    println!("  Pressione Ctrl+C para encerrar");
    println!();
}
