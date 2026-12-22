//! Export of approved projects.
//!
//! The handler builds one [`ExportDocument`], with every sign's SVG already
//! drawn by `nawala-render`, and hands it to a [`Renderer`] for the file
//! format. JSON is built in; PDF or a ZIP of SVGs plug in as more renderers
//! without touching the handler or the database code.

use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::{ExportFormat, Script, SignKind};

/// Everything needed to print a project.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExportDocument {
    pub export_id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub client_name: Option<String>,
    pub organisation: String,
    pub script: Script,
    #[serde(with = "time::serde::rfc3339")]
    pub exported_at: OffsetDateTime,
    pub core_version: String,
    pub signs: Vec<ExportSign>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExportSign {
    pub position: i32,
    pub latin: String,
    pub aksara: String,
    pub kind: SignKind,
    /// Rule set version the aksara was written with.
    pub rule_version: String,
    pub guideline: String,
    pub approved_by: String,
    #[serde(with = "time::serde::rfc3339")]
    pub approved_at: OffsetDateTime,
    /// Print preview from the sign renderer: aksara above Latin.
    pub svg: String,
}

/// Bytes of a rendered export.
#[derive(Debug, Clone)]
pub struct Rendered {
    pub content_type: &'static str,
    pub file_extension: &'static str,
    pub bytes: Vec<u8>,
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("could not serialise the export: {0}")]
    Serialise(#[from] serde_json::Error),
}

/// Turns an export document into a file.
pub trait Renderer: Send + Sync {
    fn format(&self) -> ExportFormat;

    /// # Errors
    /// When the document cannot be rendered.
    fn render(&self, doc: &ExportDocument) -> Result<Rendered, RenderError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct JsonRenderer;

impl Renderer for JsonRenderer {
    fn format(&self) -> ExportFormat {
        ExportFormat::Json
    }

    fn render(&self, doc: &ExportDocument) -> Result<Rendered, RenderError> {
        Ok(Rendered {
            content_type: "application/json",
            file_extension: "json",
            bytes: serde_json::to_vec_pretty(doc)?,
        })
    }
}

/// The renderer for a format, or `None` when this build has none.
#[must_use]
pub fn renderer_for(format: ExportFormat) -> Option<Box<dyn Renderer>> {
    match format {
        ExportFormat::Json => Some(Box::new(JsonRenderer)),
        ExportFormat::Pdf | ExportFormat::SvgZip | ExportFormat::Csv => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_renderer_writes_every_sign() {
        let doc = ExportDocument {
            export_id: Uuid::nil(),
            project_id: Uuid::nil(),
            project_name: "Uji".into(),
            client_name: None,
            organisation: "Dinas Contoh".into(),
            script: Script::Jawa,
            exported_at: OffsetDateTime::UNIX_EPOCH,
            core_version: "0.1.0".into(),
            signs: vec![ExportSign {
                position: 1,
                latin: "Pasar".into(),
                aksara: "x".into(),
                kind: SignKind::Fasilitas,
                rule_version: "0.1.0".into(),
                guideline: "Pedoman".into(),
                approved_by: "Peninjau".into(),
                approved_at: OffsetDateTime::UNIX_EPOCH,
                svg: "<svg/>".into(),
            }],
        };
        let out = renderer_for(ExportFormat::Json).unwrap().render(&doc).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&out.bytes).unwrap();
        assert_eq!(value["signs"][0]["latin"], "Pasar");
        assert_eq!(value["exported_at"], "1970-01-01T00:00:00Z");
    }

    #[test]
    fn other_formats_wait_for_their_renderer() {
        assert!(renderer_for(ExportFormat::Pdf).is_none());
        assert!(renderer_for(ExportFormat::SvgZip).is_none());
    }
}
