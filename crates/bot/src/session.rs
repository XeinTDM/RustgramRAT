use async_trait::async_trait;
use core_crate::error::{RatError, Result};
use core_crate::traits::IBotSession;
use std::path::Path;
use teloxide::net::Download;
use teloxide::prelude::*;
use teloxide::requests::Requester;
use teloxide::types::InputFile;
use tokio::fs::File;

pub struct TelegramSession {
    bot: Bot,
}

impl TelegramSession {
    pub fn new(token: String) -> Self {
        Self {
            bot: Bot::new(token),
        }
    }

    pub fn get_bot(&self) -> Bot {
        self.bot.clone()
    }
}

#[async_trait]
impl IBotSession for TelegramSession {
    async fn send_message(&self, chat_id: u64, text: &str) -> Result<()> {
        let chat_id = teloxide::types::ChatId(chat_id as i64);
        self.bot
            .send_message(chat_id, text)
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;
        Ok(())
    }

    async fn send_document(&self, chat_id: u64, file_path: &str) -> Result<()> {
        let chat_id = teloxide::types::ChatId(chat_id as i64);
        let path = Path::new(file_path);

        if !path.is_file() {
            return Err(RatError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "File not found or is not a file",
            )));
        }

        let input_file = InputFile::file(path);
        self.bot
            .send_document(chat_id, input_file)
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;
        Ok(())
    }

    async fn send_photo(&self, chat_id: u64, image_bytes: Vec<u8>) -> Result<()> {
        let chat_id = teloxide::types::ChatId(chat_id as i64);
        let input_file = InputFile::memory(image_bytes).file_name("screenshot.png");
        self.bot
            .send_photo(chat_id, input_file)
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;
        Ok(())
    }

    async fn send_voice(&self, chat_id: u64, audio_bytes: Vec<u8>) -> Result<()> {
        let chat_id = teloxide::types::ChatId(chat_id as i64);
        let input_file = InputFile::memory(audio_bytes).file_name("record.wav");
        self.bot
            .send_voice(chat_id, input_file)
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;
        Ok(())
    }

    async fn download_file(&self, file_id: &str, dest_path: &str) -> Result<()> {
        let file = self
            .bot
            .get_file(file_id)
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;
        let mut dst = File::create(dest_path).await.map_err(RatError::IoError)?;
        self.bot
            .download_file(&file.path, &mut dst)
            .await
            .map_err(|e| RatError::NetworkError(e.to_string()))?;
        Ok(())
    }
}
