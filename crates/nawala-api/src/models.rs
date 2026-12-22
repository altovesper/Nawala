//! Database enums and the JSON shapes of the API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

pub use crate::state::{ProjectStatus, SignStatus};

macro_rules! db_enum {
    ($(#[$meta:meta])* $name:ident, $pg:literal { $($variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, sqlx::Type)]
        #[sqlx(type_name = $pg, rename_all = "snake_case")]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($variant),+ }
    };
}

db_enum!(Script, "script" { Jawa, Sunda, Bali });
db_enum!(
    /// `owner` may write and review; `maker` is the writer (penulis);
    /// `reviewer` is the language reviewer (peninjau).
    MemberRole, "member_role" { Owner, Maker, Reviewer }
);
db_enum!(SignKind, "sign_kind" { Kantor, Usaha, Jalan, Fasilitas });
db_enum!(SignConfidence, "sign_confidence" { Pasti, PerluCek });
db_enum!(AmbiguityKind, "ambiguity_kind" { VokalE, Murda, Rekan, Gugus, Serapan });
db_enum!(ChoiceSource, "choice_source" { Bawaan, Pengguna, Glosarium });
db_enum!(FindingSeverity, "finding_severity" { Salah, Saran });
db_enum!(ReviewVerdict, "review_verdict" { Setujui, MintaRevisi });
db_enum!(ExportFormat, "export_format" { Pdf, SvgZip, Csv, Json });

impl Script {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Jawa => "Jawa",
            Self::Sunda => "Sunda",
            Self::Bali => "Bali",
        }
    }
}

impl MemberRole {
    #[must_use]
    pub fn can_write(self) -> bool {
        matches!(self, Self::Owner | Self::Maker)
    }

    #[must_use]
    pub fn can_review(self) -> bool {
        matches!(self, Self::Owner | Self::Reviewer)
    }
}

impl SignKind {
    /// Parses the `jenis` column of an uploaded CSV.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "kantor" => Some(Self::Kantor),
            "usaha" => Some(Self::Usaha),
            "jalan" => Some(Self::Jalan),
            "fasilitas" => Some(Self::Fasilitas),
            _ => None,
        }
    }
}

impl AmbiguityKind {
    /// Kinds that must be decided by a person before a sign is "siap".
    #[must_use]
    pub fn needs_decision(self) -> bool {
        matches!(self, Self::VokalE | Self::Serapan)
    }
}

// ---- requests ----

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateProject {
    #[schema(example = "Kantor Kecamatan Sentosa, 12 papan")]
    pub name: String,
    pub client_name: Option<String>,
    /// Defaults to the organisation's script.
    pub script: Option<Script>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProject {
    pub name: Option<String>,
    pub client_name: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateSign {
    /// New Latin text; the aksara and its choices are written again.
    pub latin: Option<String>,
    pub kind: Option<SignKind>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateChoice {
    /// One of the choice's `alternatives`.
    #[schema(example = "taling")]
    pub chosen: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReviewRequest {
    pub verdict: ReviewVerdict,
    /// Required when asking for a revision.
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Page number, from 1.
    pub page: Option<u32>,
    /// Items per page, 1 to 50. Defaults to 5.
    pub per_page: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
pub struct Page {
    pub page: u32,
    pub per_page: u32,
}

impl PageQuery {
    pub const DEFAULT_PER_PAGE: u32 = 5;
    pub const MAX_PER_PAGE: u32 = 50;

    #[must_use]
    pub fn resolve(&self) -> Page {
        Page {
            page: self.page.unwrap_or(1).max(1),
            per_page: self
                .per_page
                .unwrap_or(Self::DEFAULT_PER_PAGE)
                .clamp(1, Self::MAX_PER_PAGE),
        }
    }
}

impl Page {
    #[must_use]
    pub fn limit(self) -> i64 {
        i64::from(self.per_page)
    }

    #[must_use]
    pub fn offset(self) -> i64 {
        i64::from(self.page - 1) * i64::from(self.per_page)
    }
}

// ---- responses ----

#[derive(Debug, Serialize, ToSchema)]
pub struct Paged<T: ToSchema> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectSummary {
    pub id: Uuid,
    pub name: String,
    pub client_name: Option<String>,
    pub script: Script,
    pub status: ProjectStatus,
    /// Indonesian label of `status`, the same on web and mobile.
    pub status_label: &'static str,
    pub sign_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StatusCount {
    pub status: SignStatus,
    pub label: &'static str,
    pub count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectDetail {
    #[serde(flatten)]
    pub project: ProjectSummary,
    pub created_by: Person,
    /// Sign counts per status, in list order.
    pub sign_counts: Vec<StatusCount>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Person {
    pub id: Uuid,
    pub display_name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SignSummary {
    pub id: Uuid,
    pub position: i32,
    pub latin: String,
    pub aksara: String,
    pub kind: SignKind,
    pub status: SignStatus,
    pub status_label: &'static str,
    pub confidence: SignConfidence,
    /// Choices still on their default and waiting for a person.
    pub open_choices: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChoiceView {
    pub id: Uuid,
    pub kind: AmbiguityKind,
    /// Byte range in `latin`, end exclusive.
    pub latin_span: [i32; 2],
    pub chosen: String,
    pub alternatives: Vec<String>,
    pub source: ChoiceSource,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FindingView {
    pub id: Uuid,
    pub rule_code: String,
    pub severity: FindingSeverity,
    pub aksara_span: [i32; 2],
    pub message: String,
    pub fix: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewView {
    pub id: Uuid,
    pub reviewer: Person,
    pub verdict: ReviewVerdict,
    pub note: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RuleSetView {
    pub id: Uuid,
    pub script: Script,
    pub version: String,
    pub guideline: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SignDetail {
    #[serde(flatten)]
    pub sign: SignSummary,
    pub project_id: Uuid,
    pub rule_set: RuleSetView,
    #[schema(value_type = Object)]
    pub origin_map: serde_json::Value,
    pub choices: Vec<ChoiceView>,
    pub findings: Vec<FindingView>,
    pub reviews: Vec<ReviewView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UploadResult {
    pub created: usize,
    pub perlu_cek: usize,
    pub siap: usize,
    pub rule_set: RuleSetView,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EventView {
    pub id: Uuid,
    pub actor: Person,
    pub from_status: Option<ProjectStatus>,
    pub to_status: ProjectStatus,
    pub reason: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewOutcome {
    pub sign: SignSummary,
    pub project_status: ProjectStatus,
    pub project_status_label: &'static str,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Health {
    pub status: &'static str,
    pub core_version: &'static str,
}
