use vara_util::table_builder::TableBuilder;

mod app_builder;
mod app_obj;
mod logger;
mod log_file_sink;
mod graphics_context;

pub(crate) enum Severity {
    DEBUG,
    INFO,
    WARNING,
    ERROR,
    CRITICAL
}

impl Severity {
    fn label(&self) -> &'static str {
        match self {
            Self::DEBUG => "DEBUG",
            Self::INFO => "INFO",
            Self::WARNING => "WARNING",
            Self::ERROR => "ERROR",
            Self::CRITICAL => "CRITICAL",
        }
    }
    fn otel_number(&self) -> u8 {
        match self {
            Self::DEBUG => 5,
            Self::INFO => 9,
            Self::WARNING => 13,
            Self::ERROR => 17,
            Self::CRITICAL => 21,
        }
    }
}

pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {
    TableBuilder::new(context.clone())?
        .add_function("ApplicationBuilder", |_: &mlua::Lua, () : () | {
            Ok(app_builder::ApplicationBuilder::new())
        })?
        .build_readonly()
}
