use async_trait::async_trait;
use base64::Engine;
use core_crate::error::{RatError, Result};
use core_crate::traits::IPythonService;
use std::process::Stdio;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

pub struct PythonService {
    process_info: Mutex<Option<(Child, ChildStdin, BufReader<ChildStdout>)>>,
}

impl Default for PythonService {
    fn default() -> Self {
        Self::new()
    }
}

impl PythonService {
    pub fn new() -> Self {
        Self {
            process_info: Mutex::new(None),
        }
    }

    async fn ensure_started(&self) -> Result<()> {
        let mut guard = self.process_info.lock().await;
        if guard.is_none() {
            let mut child = Command::new("python")
                .arg("-i")
                .arg("-q")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| RatError::CommandFailed(format!("Failed to start python: {}", e)))?;

            let stdin = child.stdin.take().ok_or_else(|| RatError::CommandFailed("Failed to capture python stdin".into()))?;
            let stdout = BufReader::new(
                child
                    .stdout
                    .take()
                    .ok_or_else(|| RatError::CommandFailed("Failed to capture python stdout".into()))?,
            );

            *guard = Some((child, stdin, stdout));
        }
        Ok(())
    }
}

#[async_trait]
impl IPythonService for PythonService {
    async fn execute(&self, code: &str) -> Result<String> {
        self.ensure_started().await?;

        let mut guard = self.process_info.lock().await;

        let mut timed_out = false;
        let mut final_result = Err(RatError::CommandFailed(
            "Python process not available".into(),
        ));

        if let Some((_, ref mut stdin, ref mut stdout)) = *guard {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let exec_id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let marker = format!("---DONE_{}---", exec_id);

            let wrapped_code = format!(
                "import sys, io, base64, json\n\
                _old_stdout = sys.stdout\n\
                _old_stderr = sys.stderr\n\
                _capture = io.StringIO()\n\
                sys.stdout = _capture\n\
                sys.stderr = _capture\n\
                _err = None\n\
                try:\n\
                    exec({:?})\n\
                except Exception as e:\n\
                    _err = str(e)\n\
                finally:\n\
                    sys.stdout = _old_stdout\n\
                    sys.stderr = _old_stderr\n\
                    _out = _capture.getvalue()\n\
                    _res = {{'output': _out, 'error': _err}}\n\
                    _encoded = base64.b64encode(json.dumps(_res).encode('utf-8')).decode('utf-8')\n\
                    print(_encoded)\n\
                    print({:?})\n",
                code, marker
            );

            let exec_future = async {
                stdin
                    .write_all(wrapped_code.as_bytes())
                    .await
                    .map_err(|e| RatError::CommandFailed(e.to_string()))?;
                stdin
                    .flush()
                    .await
                    .map_err(|e| RatError::CommandFailed(e.to_string()))?;

                let mut output = String::new();
                let mut recent_data = String::new();
                let mut buf = [0u8; 8192];

                loop {
                    use tokio::io::AsyncReadExt;
                    let bytes_read = stdout
                        .read(&mut buf)
                        .await
                        .map_err(|e| RatError::CommandFailed(e.to_string()))?;

                    if bytes_read == 0 {
                        break;
                    }

                    let chunk_str = String::from_utf8_lossy(&buf[..bytes_read]);
                    
                    if output.len() < 5 * 1024 * 1024 {
                        output.push_str(&chunk_str);
                    } else if !output.ends_with("[WARNING: Output truncated due to exceeding 5MB limit]") {
                        output.push_str("\n[WARNING: Output truncated due to exceeding 5MB limit]");
                    }

                    recent_data.push_str(&chunk_str);
                    if recent_data.contains(&marker) {
                        break;
                    }

                    if recent_data.len() > marker.len() + 1024 {
                        let keep = marker.len() + 1024;
                        let truncate_at = recent_data.len() - keep;
                        recent_data.drain(..truncate_at);
                    }
                }
                
                let output = output.replace(">>> ", "").replace("... ", "");

                let trimmed_output = output.replace("\r", "").replace("\n", "");
                let decoded_bytes =
                    match base64::engine::general_purpose::STANDARD.decode(&trimmed_output) {
                        Ok(b) => b,
                        Err(_) => {
                            return Ok(output.trim().to_string());
                        }
                    };

                let decoded_str = String::from_utf8_lossy(&decoded_bytes);

                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&decoded_str) {
                    let mut final_out = String::new();
                    if let Some(out) = parsed.get("output").and_then(|v| v.as_str()) {
                        final_out.push_str(out);
                    }
                    if let Some(err) = parsed.get("error").and_then(|v| v.as_str()) {
                        if !final_out.is_empty() {
                            final_out.push('\n');
                        }
                        final_out.push_str("ERROR: ");
                        final_out.push_str(err);
                    }
                    Ok(final_out.trim().to_string())
                } else {
                    Ok(decoded_str.trim().to_string())
                }
            };

            match tokio::time::timeout(std::time::Duration::from_secs(30), exec_future).await {
                Ok(result) => {
                    final_result = result;
                }
                Err(_) => {
                    timed_out = true;
                    final_result = Err(RatError::CommandFailed(
                        "Python script execution timed out (30s limit)".into(),
                    ));
                }
            }
        }

        if timed_out {
            if let Some((mut child, _, _)) = guard.take() {
                let _ = child.kill().await;
            }
        }

        final_result
    }

    async fn execute_file(&self, file_path: &str) -> Result<String> {
        let code = tokio::fs::read_to_string(file_path)
            .await
            .map_err(RatError::IoError)?;
        self.execute(&code).await
    }

    async fn clear_scope(&self) -> Result<()> {
        let mut guard = self.process_info.lock().await;
        if let Some((mut child, _, _)) = guard.take() {
            let _ = child.kill().await;
        }
        Ok(())
    }
}
