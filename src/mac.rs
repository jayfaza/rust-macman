pub mod mac {
    use colored::Colorize;
    use rand::RngExt;
    use std::{io::Result, process::Command};
    pub fn generate_random_mac() -> String {
        let mut random = rand::rng();
        let first: u8 = (random.random_range(0u8..=127) & 0xFE) | 0x02;
        format!(
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            first,
            random.random_range(0..=255u8),
            random.random_range(0..=255u8),
            random.random_range(0..=255u8),
            random.random_range(0..=255u8),
            random.random_range(0..=255u8)
        )
    }
    pub fn set_mac_address(mac: &str, interface: &str) -> Result<()> {
        let _output = Command::new("sudo")
            .arg("ip")
            .arg("link")
            .arg("set")
            .arg(interface)
            .arg("down")
            .output()?;
        let _output = Command::new("sudo")
            .arg("ip")
            .arg("link")
            .arg("set")
            .arg(interface)
            .arg("address")
            .arg(mac)
            .output()?;
        let _output = Command::new("sudo")
            .arg("ip")
            .arg("link")
            .arg("set")
            .arg(interface)
            .arg("up")
            .output()?;
        Ok(())
    }
    pub fn print_new_address(mac: &str) {
        let mac = mac.to_string().green().bold();
        let text = "Mac address".to_string().yellow().bold();
        println!("{}: {}", text, mac);
    }
}
