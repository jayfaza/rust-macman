use clap::Parser;

#[derive(Parser)]
#[command(name = "rmac", about = "Random mac generator")]
pub struct Args {
    #[arg(short = 'r', long = "random")]
    pub is_random: bool,

    #[arg(short = 'c', long = "concrete")]
    pub mac_address: Option<String>,

    #[arg(short = 'i', long = "interface")]
    pub interface: Option<String>,
}
