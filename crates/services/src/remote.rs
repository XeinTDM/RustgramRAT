use async_trait::async_trait;
use core_crate::error::{RatError, Result};
use core_crate::traits::IRemoteService;
use image::ImageEncoder;
use rdev::{simulate, Button, EventType};
use screenshots::Screen;
use std::time::Duration;
use tokio::time::sleep;

pub struct RemoteService;

impl Default for RemoteService {
    fn default() -> Self {
        Self::new()
    }
}

impl RemoteService {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IRemoteService for RemoteService {
    async fn take_screenshot(&self) -> Result<Vec<u8>> {
        let image_bytes = tokio::task::spawn_blocking(|| {
            let screens = Screen::all().map_err(|e| RatError::CommandFailed(e.to_string()))?;
            if screens.is_empty() {
                return Err(RatError::CommandFailed("No screens found".to_string()));
            }

            let screen = screens[0];
            let image = screen
                .capture()
                .map_err(|e| RatError::CommandFailed(e.to_string()))?;

            let mut buffer = std::io::Cursor::new(Vec::new());
            let (width, height) = (image.width(), image.height());
            let raw_pixels = image.into_raw();

            image::codecs::png::PngEncoder::new(&mut buffer)
                .write_image(&raw_pixels, width, height, image::ColorType::Rgba8)
                .map_err(|e| RatError::CommandFailed(e.to_string()))?;

            Ok(buffer.into_inner())
        })
        .await
        .map_err(|e| RatError::CommandFailed(e.to_string()))??;

        Ok(image_bytes)
    }

    async fn take_webcam_photo(&self) -> Result<Vec<u8>> {
        use nokhwa::{
            utils::{RequestedFormat, RequestedFormatType},
            Camera,
        };

        let image_bytes = tokio::task::spawn_blocking(|| {
            let mut camera = Camera::new(
                nokhwa::utils::CameraIndex::Index(0),
                RequestedFormat::new::<nokhwa::pixel_format::RgbFormat>(
                    RequestedFormatType::AbsoluteHighestFrameRate,
                ),
            )
            .map_err(|e| RatError::CommandFailed(format!("Failed to init camera: {}", e)))?;

            camera.open_stream().map_err(|e| {
                RatError::CommandFailed(format!("Failed to open camera stream: {}", e))
            })?;

            for _ in 0..5 {
                let _ = camera.frame();
            }

            let frame = camera
                .frame()
                .map_err(|e| RatError::CommandFailed(format!("Failed to capture frame: {}", e)))?;
            let decoded = frame
                .decode_image::<nokhwa::pixel_format::RgbFormat>()
                .map_err(|e| RatError::CommandFailed(e.to_string()))?;

            let (width, height) = decoded.dimensions();
            let raw_pixels = decoded.into_raw();
            let mut buffer = std::io::Cursor::new(Vec::new());

            image::codecs::png::PngEncoder::new(&mut buffer)
                .write_image(&raw_pixels, width, height, image::ColorType::Rgb8)
                .map_err(|e| RatError::CommandFailed(e.to_string()))?;

            Ok::<Vec<u8>, RatError>(buffer.into_inner())
        })
        .await
        .map_err(|e| RatError::CommandFailed(e.to_string()))??;

        Ok(image_bytes)
    }

    async fn record_audio(&self, duration_secs: u32) -> Result<Vec<u8>> {
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
        let (start_tx, start_rx) = tokio::sync::oneshot::channel();

        let handle = std::thread::spawn(move || {
            use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
            use std::io::{Seek, SeekFrom, Write};
            use std::sync::{Arc, Mutex};

            #[derive(Clone)]
            struct CursorProxy(Arc<Mutex<std::io::Cursor<Vec<u8>>>>);

            impl Write for CursorProxy {
                fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                    self.0.lock().unwrap_or_else(|e| e.into_inner()).write(buf)
                }
                fn flush(&mut self) -> std::io::Result<()> {
                    self.0.lock().unwrap_or_else(|e| e.into_inner()).flush()
                }
            }

            impl Seek for CursorProxy {
                fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
                    self.0.lock().unwrap_or_else(|e| e.into_inner()).seek(pos)
                }
            }

            let host = cpal::default_host();
            let device = host
                .default_input_device()
                .ok_or_else(|| RatError::CommandFailed("No audio input device found".into()))?;

            let config = device.default_input_config().map_err(|e| {
                RatError::CommandFailed(format!("Failed to get audio config: {}", e))
            })?;

            let sample_rate = config.sample_rate().0;
            let channels = config.channels() as u16;

            let spec = hound::WavSpec {
                channels,
                sample_rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };

            let shared_cursor = Arc::new(Mutex::new(std::io::Cursor::new(Vec::new())));
            let proxy = CursorProxy(shared_cursor.clone());

            let writer = Arc::new(Mutex::new(Some(
                hound::WavWriter::new(proxy, spec)
                    .map_err(|e| RatError::CommandFailed(e.to_string()))?,
            )));
            let writer_clone = writer.clone();

            let err_fn = |err| tracing::error!("an error occurred on stream: {}", err);

            let stream = match config.sample_format() {
                cpal::SampleFormat::F32 => device.build_input_stream(
                    &config.into(),
                    move |data: &[f32], _: &_| {
                        if let Some(w) = writer_clone.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                            for &sample in data.iter() {
                                let amplitude = (sample * i16::MAX as f32) as i16;
                                w.write_sample(amplitude).ok();
                            }
                        }
                    },
                    err_fn,
                    None,
                ),
                cpal::SampleFormat::I16 => device.build_input_stream(
                    &config.into(),
                    move |data: &[i16], _: &_| {
                        if let Some(w) = writer_clone.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                            for &sample in data.iter() {
                                w.write_sample(sample).ok();
                            }
                        }
                    },
                    err_fn,
                    None,
                ),
                _ => return Err(RatError::CommandFailed("Unsupported sample format".into())),
            }
            .map_err(|e| RatError::CommandFailed(format!("Failed to build audio stream: {}", e)))?;

            stream.play().map_err(|e| {
                RatError::CommandFailed(format!("Failed to start recording: {}", e))
            })?;
            
            let _ = start_tx.send(());
            let _ = stop_rx.blocking_recv();
            stream
                .pause()
                .map_err(|e| RatError::CommandFailed(format!("Failed to stop recording: {}", e)))?;

            {
                let mut guard = writer.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(w) = guard.take() {
                    w.finalize()
                        .map_err(|e| RatError::CommandFailed(e.to_string()))?;
                }
            }

            let vec_data = shared_cursor.lock().unwrap_or_else(|e| e.into_inner()).clone().into_inner();
            Ok::<Vec<u8>, RatError>(vec_data)
        });

        if start_rx.await.is_ok() {
            tokio::time::sleep(tokio::time::Duration::from_secs(duration_secs as u64)).await;
            let _ = stop_tx.send(());
        }

        let buffer = tokio::task::spawn_blocking(move || {
            handle
                .join()
                .map_err(|e| RatError::CommandFailed(format!("Thread panicked: {:?}", e)))?
        })
        .await
        .map_err(|e| RatError::CommandFailed(e.to_string()))??;

        Ok(buffer)
    }
    async fn mouse_move_to(&self, x: f64, y: f64) -> Result<()> {
        simulate(&EventType::MouseMove { x, y })
            .map_err(|e| RatError::CommandFailed(format!("Failed to move mouse: {:?}", e)))?;
        Ok(())
    }

    async fn mouse_move_by(&self, dx: f64, dy: f64) -> Result<()> {
        use enigo::{Coordinate, Enigo, Mouse, Settings};
        let mut enigo =
            Enigo::new(&Settings::default()).map_err(|e| RatError::CommandFailed(e.to_string()))?;
        enigo
            .move_mouse(dx as i32, dy as i32, Coordinate::Rel)
            .map_err(|e| RatError::CommandFailed(format!("Failed to move mouse relatively: {:?}", e)))?;
        Ok(())
    }

    async fn mouse_click(&self, button: &str, double: bool) -> Result<()> {
        let btn = match button.to_lowercase().as_str() {
            "r" | "right" => Button::Right,
            "m" | "middle" => Button::Middle,
            _ => Button::Left,
        };

        simulate(&EventType::ButtonPress(btn))
            .map_err(|e| RatError::CommandFailed(format!("Failed to click down: {:?}", e)))?;
        sleep(Duration::from_millis(50)).await;
        simulate(&EventType::ButtonRelease(btn))
            .map_err(|e| RatError::CommandFailed(format!("Failed to click up: {:?}", e)))?;

        if double {
            sleep(Duration::from_millis(50)).await;
            simulate(&EventType::ButtonPress(btn))
                .map_err(|e| RatError::CommandFailed(format!("Failed to click down: {:?}", e)))?;
            sleep(Duration::from_millis(50)).await;
            simulate(&EventType::ButtonRelease(btn))
                .map_err(|e| RatError::CommandFailed(format!("Failed to click up: {:?}", e)))?;
        }

        Ok(())
    }

    async fn mouse_down(&self, button: &str) -> Result<()> {
        let btn = match button.to_lowercase().as_str() {
            "r" | "right" => Button::Right,
            "m" | "middle" => Button::Middle,
            _ => Button::Left,
        };

        simulate(&EventType::ButtonPress(btn))
            .map_err(|e| RatError::CommandFailed(format!("Failed to click down: {:?}", e)))?;
        Ok(())
    }

    async fn mouse_up(&self, button: &str) -> Result<()> {
        let btn = match button.to_lowercase().as_str() {
            "r" | "right" => Button::Right,
            "m" | "middle" => Button::Middle,
            _ => Button::Left,
        };

        simulate(&EventType::ButtonRelease(btn))
            .map_err(|e| RatError::CommandFailed(format!("Failed to click up: {:?}", e)))?;
        Ok(())
    }

    async fn mouse_scroll(&self, v: i32, h: i32) -> Result<()> {
        if v != 0 {
            simulate(&EventType::Wheel {
                delta_x: 0,
                delta_y: v as i64,
            })
            .map_err(|e| {
                RatError::CommandFailed(format!("Failed to scroll vertically: {:?}", e))
            })?;
        }
        if h != 0 {
            simulate(&EventType::Wheel {
                delta_x: h as i64,
                delta_y: 0,
            })
            .map_err(|e| {
                RatError::CommandFailed(format!("Failed to scroll horizontally: {:?}", e))
            })?;
        }
        Ok(())
    }

    async fn send_text(&self, text: &str) -> Result<()> {
        use enigo::{Enigo, Keyboard, Settings};
        let mut enigo =
            Enigo::new(&Settings::default()).map_err(|e| RatError::CommandFailed(e.to_string()))?;
        enigo
            .text(text)
            .map_err(|e| RatError::CommandFailed(e.to_string()))?;
        Ok(())
    }

    async fn send_keys(&self, keys: &[u16]) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
            };

            unsafe {
                let mut inputs = Vec::new();

                for &k in keys {
                    let mut input = INPUT {
                        r#type: INPUT_KEYBOARD,
                        ..Default::default()
                    };
                    input.Anonymous.ki = KEYBDINPUT {
                        wVk: VIRTUAL_KEY(k),
                        wScan: 0,
                        dwFlags: Default::default(),
                        time: 0,
                        dwExtraInfo: 0,
                    };
                    inputs.push(input);
                }

                for &k in keys.iter().rev() {
                    let mut input = INPUT {
                        r#type: INPUT_KEYBOARD,
                        ..Default::default()
                    };
                    input.Anonymous.ki = KEYBDINPUT {
                        wVk: VIRTUAL_KEY(k),
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    };
                    inputs.push(input);
                }

                if !inputs.is_empty() {
                    SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            use enigo::{Enigo, Keyboard, Key, Settings, Direction};
            let mut enigo =
                Enigo::new(&Settings::default()).map_err(|e| RatError::CommandFailed(e.to_string()))?;

            let mut enigo_keys = Vec::new();
            for &k in keys {
                let key = match k {
                    0x08 => Key::Backspace,
                    0x09 => Key::Tab,
                    0x0D => Key::Return,
                    0x10 => Key::Shift,
                    0x11 => Key::Control,
                    0x12 => Key::Alt,
                    0x14 => Key::CapsLock,
                    0x1B => Key::Escape,
                    0x20 => Key::Space,
                    0x21 => Key::PageUp,
                    0x22 => Key::PageDown,
                    0x23 => Key::End,
                    0x24 => Key::Home,
                    0x25 => Key::LeftArrow,
                    0x26 => Key::UpArrow,
                    0x27 => Key::RightArrow,
                    0x28 => Key::DownArrow,
                    0x2E => Key::Delete,
                    0x5B => Key::Meta, // Windows key
                    // Alphanumerics
                    c @ 0x30..=0x39 => Key::Unicode((c as u8) as char),
                    c @ 0x41..=0x5A => Key::Unicode((c as u8).to_ascii_lowercase() as char),
                    // F-keys
                    0x70 => Key::F1,
                    0x71 => Key::F2,
                    0x72 => Key::F3,
                    0x73 => Key::F4,
                    0x74 => Key::F5,
                    0x75 => Key::F6,
                    0x76 => Key::F7,
                    0x77 => Key::F8,
                    0x78 => Key::F9,
                    0x79 => Key::F10,
                    0x7A => Key::F11,
                    0x7B => Key::F12,
                    _ => continue, // Ignore unmapped keys
                };
                enigo_keys.push(key);
            }

            for key in &enigo_keys {
                enigo.key(*key, Direction::Press).map_err(|e| RatError::CommandFailed(e.to_string()))?;
            }
            
            for key in enigo_keys.iter().rev() {
                enigo.key(*key, Direction::Release).map_err(|e| RatError::CommandFailed(e.to_string()))?;
            }
        }

        Ok(())
    }

    async fn show_message_box(&self, message: &str) -> Result<()> {
        let msg = message.to_string();
        tokio::task::spawn_blocking(move || {
            let _ = msgbox::create("Message", &msg, msgbox::IconType::Info);
        })
        .await
        .map_err(|e| RatError::CommandFailed(e.to_string()))?;
        Ok(())
    }

    async fn open_url(&self, url: &str) -> Result<()> {
        open::that(url)
            .map_err(|e| RatError::CommandFailed(format!("Failed to open URL: {}", e)))?;
        Ok(())
    }
}
