use arboard::Clipboard;
use async_trait::async_trait;
use core_crate::error::Result;
use core_crate::traits::IClipboardClipperFeature;
use regex::Regex;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

pub struct ClipboardClipperFeature {
    is_running: Arc<Mutex<bool>>,
    btc_address: String,
    eth_address: String,
    ltc_address: String,
}

impl ClipboardClipperFeature {
    pub fn new(btc_address: String, eth_address: String, ltc_address: String) -> Self {
        Self {
            is_running: Arc::new(Mutex::new(false)),
            btc_address,
            eth_address,
            ltc_address,
        }
    }

    fn replace_addresses(text: &str, btc: &str, eth: &str, ltc: &str) -> Option<String> {
        let btc_regex = Regex::new(r"^(bc1|[13])[a-zA-HJ-NP-Z0-9]{25,39}$").unwrap();
        let eth_regex = Regex::new(r"^0x[a-fA-F0-9]{40}$").unwrap();
        let ltc_regex = Regex::new(r"^[LM3][a-km-zA-HJ-NP-Z1-9]{26,33}$").unwrap();

        let mut replaced = false;
        let mut new_text = text.to_string();

        if btc_regex.is_match(text) && text != btc {
            new_text = btc.to_string();
            replaced = true;
        } else if eth_regex.is_match(text) && text != eth {
            new_text = eth.to_string();
            replaced = true;
        } else if ltc_regex.is_match(text) && text != ltc {
            new_text = ltc.to_string();
            replaced = true;
        }

        if replaced {
            Some(new_text)
        } else {
            None
        }
    }

    async fn run_loop(is_running: Arc<Mutex<bool>>, btc: String, eth: String, ltc: String) {
        let mut clipboard = match Clipboard::new() {
            Ok(cb) => cb,
            Err(e) => {
                tracing::error!("Failed to initialize clipboard for clipper: {}", e);
                let mut running = is_running.lock().await;
                *running = false;
                return;
            }
        };

        let mut last_clipboard_content = String::new();

        loop {
            let running = *is_running.lock().await;
            if !running {
                break;
            }

            if let Ok(current_text) = clipboard.get_text() {
                if current_text != last_clipboard_content {
                    if let Some(new_content) =
                        Self::replace_addresses(&current_text, &btc, &eth, &ltc)
                    {
                        if let Err(e) = clipboard.set_text(new_content.clone()) {
                            tracing::error!("Failed to set clipboard text: {}", e);
                        } else {
                            last_clipboard_content = new_content;
                        }
                    } else {
                        last_clipboard_content = current_text;
                    }
                }
            }

            sleep(Duration::from_millis(500)).await;
        }
    }
}

#[async_trait]
impl IClipboardClipperFeature for ClipboardClipperFeature {
    async fn start(&self) -> Result<()> {
        let mut running = self.is_running.lock().await;
        if *running {
            return Ok(());
        }

        *running = true;
        let is_running_clone = self.is_running.clone();
        let btc = self.btc_address.clone();
        let eth = self.eth_address.clone();
        let ltc = self.ltc_address.clone();

        tokio::spawn(async move {
            Self::run_loop(is_running_clone, btc, eth, ltc).await;
        });

        Ok(())
    }

    async fn stop(&self) -> Result<()> {
        let mut running = self.is_running.lock().await;
        *running = false;
        Ok(())
    }

    async fn is_running(&self) -> Result<bool> {
        let running = self.is_running.lock().await;
        Ok(*running)
    }
}
