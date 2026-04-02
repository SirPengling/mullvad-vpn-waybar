use std::{thread, time};
use serde::{Serialize, Deserialize};

#[derive(Serialize)]
struct Out {
    text: String,
    alt: String,
    tooltip: String,
    class: String,
    percentage: f32,
}

#[derive(Deserialize)]
struct Blacklisted {
  blacklisted: bool,
  results: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct MullvadConnectionStatus {
    ip: String,
    country: String,
    city: String,
    longitude: f32,
    latitude: f32,
    mullvad_exit_ip: bool,
    #[serde(default)]
    mullvad_exit_ip_hostname: Option<String>,
    #[serde(default)]
    mullvad_server_type: Option<String>,
    blacklisted: Blacklisted,
    organization: String,
}

fn is_connected() -> Result<MullvadConnectionStatus, Box<dyn std::error::Error>> {
    let json: String = reqwest::blocking::get("https://am.i.mullvad.net/json")?.text()?;
    Ok(serde_json::from_str(&json)?)
}

fn update() {
    let mullvad_status = match is_connected() {
        Ok(status) => status,
        Err(_) => {
            println!("Failed to get Mullvad connection status");
            return;
        }
    };

    let output = Out {
        text: if mullvad_status.mullvad_exit_ip {
            "connected".to_string()
        } else {
            "disconnected".to_string()
        },
        alt: "Hello, World!".to_string(),
        tooltip: "This is a tooltip".to_string(),
        class: "my-class".to_string(),
        percentage: 0.5,
    };

    println!("{}", serde_json::to_string(&output).expect("failed to serialise json"));
}


fn main() {
    loop {
        update();
        thread::sleep(time::Duration::from_secs(1));
    }
}
