use async_trait::async_trait;
use core_crate::error::{RatError, Result};
use core_crate::traits::INetworkService;
use serde::Deserialize;

pub struct NetworkService;

impl Default for NetworkService {
    fn default() -> Self {
        Self::new()
    }
}

impl NetworkService {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Deserialize)]
struct IpApiResponse {
    ip: Option<String>,
    org: Option<String>,
    country_name: Option<String>,
    city: Option<String>,
    timezone: Option<String>,
    country: Option<String>,
}

#[async_trait]
impl INetworkService for NetworkService {
    async fn get_network_info(&self) -> Result<String> {
        let response = reqwest::Client::new()
            .get("https://ipapi.co/json/")
            .header("User-Agent", "Mozilla/5.0")
            .send()
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;

        if response.status().is_success() {
            let data: IpApiResponse = response.json().await
                .map_err(|e| RatError::NetworkError(e.to_string()))?;
                
            let ip = data.ip.unwrap_or_else(|| "Unknown".to_string());
            let isp = data.org.unwrap_or_else(|| "Unknown".to_string());
            let country = data.country_name.unwrap_or_else(|| "Unknown".to_string());
            let city = data.city.unwrap_or_else(|| "Unknown".to_string());
            let timezone = data.timezone.unwrap_or_else(|| "Unknown".to_string());
            let country_code = data.country.unwrap_or_else(|| "Unknown".to_string());

            let info = format!(
                "Network Information:\n\nIP: {}\nISP: {}\nCountry: {}\nCity: {}\nTimezone: {}\nCountry Code: {}",
                ip, isp, country, city, timezone, country_code
            );

            Ok(info)
        } else {
            Err(RatError::NetworkError(format!("Request failed with status: {}", response.status())))
        }
    }
}