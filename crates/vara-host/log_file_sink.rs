use std::{io::{BufWriter, Write}, path::{Path, PathBuf}};

use serde::Serialize;

use crate::Severity;

pub struct LogFileSink{
    file: PathBuf
}

impl LogFileSink {
    pub fn new(file: &Path) -> Self{
        Self{
            file: file.to_path_buf()
        }
    }

    pub fn log(&self,context: &mlua::Lua,severity: Severity, message: &str) -> Result<(),Box<dyn std::error::Error>>{
        let file = std::fs::File::options()
            .append(true)
            .create(true)
            .open(&self.file)
            .map_err(|err| format!("Could not append file at {}: {}", self.file.display(),err))?;

        let timestamp = vara_chrono::now(context, ())?.to_iso8601();

        let log = OtelLog {
            timestamp,
            body: message.to_string(),
            severity_text: severity.label().to_string(),
            severity_number: severity.otel_number()
        };

        let mut writer = BufWriter::new(file);
        serde_json::to_writer(&mut writer, &log)?;

        writer.write_all(b"\n")?;
        writer.flush()?;

        Ok(())
    }
}

#[derive(Serialize)]
struct OtelLog {
    #[serde(rename = "Timestamp")]
    timestamp: String,
    #[serde(rename = "Body")]
    body: String,
    #[serde(rename = "SeverityText")]
    severity_text: String,
    #[serde(rename = "SeverityNumber")]
    severity_number: u8
}
