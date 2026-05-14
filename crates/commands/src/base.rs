use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};
use core_crate::traits::{
    IAntiAnalysisFeature, IBotSession, IClipboardClipperFeature, IFileSystemService,
    IKeyloggerFeature, INetworkService, IPersistenceFeature, IPythonService, IRemoteService,
    ISystemService,
};
use std::sync::Arc;

pub struct CommandContext {
    pub config: Arc<core_crate::Config>,
    pub bot_session: Arc<dyn IBotSession>,
    pub file_service: Arc<dyn IFileSystemService>,
    pub system_service: Arc<dyn ISystemService>,
    pub network_service: Arc<dyn INetworkService>,
    pub remote_service: Arc<dyn IRemoteService>,
    pub python_service: Arc<dyn IPythonService>,
    pub keylogger: Arc<dyn IKeyloggerFeature>,
    pub persistence: Arc<dyn IPersistenceFeature>,
    pub anti_analysis: Arc<dyn IAntiAnalysisFeature>,
    pub clipper: Arc<dyn IClipboardClipperFeature>,
}

#[async_trait]
pub trait IBotCommand: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn example(&self) -> Option<&'static str> {
        None
    }
    fn aliases(&self) -> Vec<&'static str> {
        vec![]
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse>;
}
