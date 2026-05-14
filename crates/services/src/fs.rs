use core_crate::traits::IFileSystemService;
use core_crate::error::{RatError, Result};
use async_trait::async_trait;
use tokio::fs;
use std::path::Path;

pub struct FileSystemService;

impl Default for FileSystemService {
    fn default() -> Self {
        Self::new()
    }
}

impl FileSystemService {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IFileSystemService for FileSystemService {
    async fn list_directory(&self, path: &str) -> Result<Vec<String>> {
        let mut entries = Vec::new();
        let dir_path = Path::new(path);

        if !tokio::fs::metadata(dir_path).await.map(|m| m.is_dir()).unwrap_or(false) {
            return Err(RatError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Path is not a directory",
            )));
        }

        let mut read_dir = fs::read_dir(dir_path).await?;
        while let Some(entry) = read_dir.next_entry().await? {
            if let Some(name) = entry.file_name().to_str() {
                entries.push(name.to_string());
            }
        }

        Ok(entries)
    }

    async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        let content = fs::read(path).await?;
        Ok(content)
    }

    async fn delete_file(&self, path: &str) -> Result<()> {
        let file_path = Path::new(path);
        if tokio::fs::metadata(file_path).await.map(|m| m.is_dir()).unwrap_or(false) {
            fs::remove_dir_all(file_path).await?;
        } else {
            fs::remove_file(file_path).await?;
        }
        Ok(())
    }

    async fn write_file(&self, path: &str, content: &[u8]) -> Result<()> {
        fs::write(path, content).await?;
        Ok(())
    }

    async fn create_directory(&self, path: &str) -> Result<()> {
        fs::create_dir_all(path).await?;
        Ok(())
    }

    async fn copy_file(&self, source: &str, destination: &str) -> Result<()> {
        fs::copy(source, destination).await?;
        Ok(())
    }

    async fn rename(&self, old_path: &str, new_path: &str) -> Result<()> {
        fs::rename(old_path, new_path).await?;
        Ok(())
    }

    async fn get_current_directory(&self) -> Result<String> {
        let dir = tokio::task::spawn_blocking(std::env::current_dir)
            .await
            .map_err(|e| RatError::CommandFailed(e.to_string()))??;
        Ok(dir.to_string_lossy().into_owned())
    }
}
