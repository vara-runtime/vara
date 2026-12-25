use std::{path::Path, sync::Arc};

use crate::{graphics_context::GraphicsContext, log_file_sink::LogFileSink, logger::Logger};

#[derive(mlua::UserData)]
pub struct Application{
    #[lua(get,name = "Name")]
    pub name: String,
    #[lua(get,name = "Version")]
    pub version: String,
    #[lua(skip)]
    pub log_console_enabled: bool,
    #[lua(skip)]
    pub log_file_enabled: bool,
    #[lua(skip)]
    pub log_file_sink: Arc<LogFileSink>
}

#[mlua::userdata_impl]
impl Application {
    #[lua(skip)]
    pub fn new(log_file: &Path) -> Self {
        Self {
            name: String::from("Vara App"),
            version: String::from("v0.1.0"),
            log_console_enabled: false,
            log_file_enabled: false,
            log_file_sink: Arc::from(LogFileSink::new(log_file))
        }
    }
    #[lua(name="Logger")]
    fn new_logger(&self) -> mlua::Result<Logger> {
        let mut logger = Logger::default();

        logger.log_to_console = self.log_console_enabled;
        logger.log_to_file = self.log_file_enabled;

        logger.file_sink = Some(Arc::clone(&self.log_file_sink));

        Ok(logger)
    }
    #[lua(name="GfxContext")]
    fn create_gfx_context(&self,width: i32, height: i32) -> mlua::Result<GraphicsContext> {
        GraphicsContext::new(width,height)
    }
}