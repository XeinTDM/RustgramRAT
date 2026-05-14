pub mod base;
pub mod dispatcher;
pub mod handlers {
    pub mod ping;
    pub mod fs;
    pub mod sys;
    pub mod start;
    pub mod remote;
}

pub use base::{CommandContext, IBotCommand};
pub use dispatcher::CommandDispatcher;

pub fn register_all_commands(dispatcher: &mut CommandDispatcher) {
    use handlers::ping::PingCommand;
    use handlers::start::StartCommand;
    use handlers::fs::{DirCommand, DeleteCommand, CdCommand, DownloadCommand, UploadCommand, MkdirCommand, CopyFileCommand, RenameCommand, RmdirCommand, CurDirCommand};
    use handlers::sys::{InfoCommand, PsCommand, KillCommand, KeylogCommand, ExecCommand, PersistCommand, PowerCommand, DrivesCommand, NetInfoCommand, PyCommand, PyClearScopeCommand, MonitorCommand, WallpaperCommand, WindowCommand, GetIdCommand, RepeatCommand, ClipperCommand};
    use handlers::remote::{ScreenshotCommand, MouseCommand, WebcamCommand, AudioCommand, InputCommand, TextCommand, MessageCommand, OpenUrlCommand};

    dispatcher.register(StartCommand);
    dispatcher.register(PingCommand);
    dispatcher.register(DirCommand);
    dispatcher.register(DeleteCommand);
    dispatcher.register(CdCommand);
    dispatcher.register(DownloadCommand);
    dispatcher.register(UploadCommand);
    dispatcher.register(MkdirCommand);
    dispatcher.register(CopyFileCommand);
    dispatcher.register(RenameCommand);
    dispatcher.register(RmdirCommand);
    dispatcher.register(CurDirCommand);
    dispatcher.register(InfoCommand);
    dispatcher.register(PsCommand);
    dispatcher.register(KillCommand);
    dispatcher.register(KeylogCommand);
    dispatcher.register(ExecCommand);
    dispatcher.register(PersistCommand);
    dispatcher.register(PowerCommand);
    dispatcher.register(DrivesCommand);
    dispatcher.register(NetInfoCommand);
    dispatcher.register(PyCommand);
    dispatcher.register(PyClearScopeCommand);
    dispatcher.register(MonitorCommand);
    dispatcher.register(WallpaperCommand);
    dispatcher.register(WindowCommand);
    dispatcher.register(GetIdCommand);
    dispatcher.register(RepeatCommand);
    dispatcher.register(ClipperCommand);
    dispatcher.register(ScreenshotCommand);
    dispatcher.register(MouseCommand);
    dispatcher.register(WebcamCommand);
    dispatcher.register(AudioCommand);
    dispatcher.register(InputCommand);
    dispatcher.register(TextCommand);
    dispatcher.register(MessageCommand);
    dispatcher.register(OpenUrlCommand);
}
