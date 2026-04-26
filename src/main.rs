mod args;
mod mac;
use args::Args;
use clap::Parser;
use mac::mac::{generate_random_mac, print_new_address, set_mac_address};

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    if let Some(i) = args.interface {
        let interface = i;
        if args.is_random {
            let mac = generate_random_mac();
            let _ = set_mac_address(&mac, &interface);
            print_new_address(&mac);
            return Ok(());
        } else if let Some(m) = args.mac_address {
            let mac = m;
            let _ = set_mac_address(&mac, &interface);
            print_new_address(&mac);
            return Ok(());
        }
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "No interface specified",
        ))
    }
}
