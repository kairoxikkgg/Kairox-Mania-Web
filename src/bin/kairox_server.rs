use kairox_mania::relay;
use std::{env, io, net::TcpListener};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let address = match args.next().as_deref() {
        None => "127.0.0.1:8765".into(),
        Some("--bind") => args
            .next()
            .ok_or_else(|| io::Error::other("Podaj IP:PORT po --bind"))?,
        Some("--help" | "-h") => {
            println!(
                "KAIROX MANIA WebSocket\nUżycie: kairox_server [--bind IP:PORT]\nDomyślnie: 127.0.0.1:8765"
            );
            return Ok(());
        }
        _ => return Err(io::Error::other("Użycie: kairox_server [--bind IP:PORT]")),
    };
    if args.next().is_some() {
        return Err(io::Error::other("Zbyt wiele argumentów"));
    }
    let listener = TcpListener::bind(address)?;
    println!(
        "KAIROX MANIA WebSocket nasłuchuje na ws://{}/race",
        listener.local_addr()?
    );
    relay::serve(listener)
}
