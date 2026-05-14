pub mod screenshot;
pub mod mouse;
pub mod webcam;
pub mod audio;
pub mod input;
pub mod text;
pub mod message;
pub mod openurl;

pub use screenshot::ScreenshotCommand;
pub use mouse::MouseCommand;
pub use webcam::WebcamCommand;
pub use audio::AudioCommand;
pub use input::InputCommand;
pub use text::TextCommand;
pub use message::MessageCommand;
pub use openurl::OpenUrlCommand;