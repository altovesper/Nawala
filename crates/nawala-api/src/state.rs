//! Status machines for signs and projects.
//!
//! Pure functions: the handlers ask these before writing a status and its
//! event row, so an invalid move never reaches the database.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// `sign_status` in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "sign_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum SignStatus {
    PerluCek,
    Siap,
    Diajukan,
    Disetujui,
    Revisi,
}

/// `project_status` in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "project_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Draft,
    Submitted,
    InReview,
    Approved,
    Exported,
}

/// What happened to a sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignAction {
    /// Every open choice now has a decision.
    Resolve,
    /// A choice still waits for a decision.
    LeaveOpen,
    Submit,
    Approve,
    RequestChanges,
}

/// What happened to a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectAction {
    Submit,
    /// The first review arrived.
    StartReview,
    /// Every sign is approved.
    Approve,
    /// Every sign was reviewed and at least one needs revision.
    ReturnForRevision,
    Export,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{action:?} is not allowed from {from:?}")]
pub struct InvalidTransition<S: std::fmt::Debug, A: std::fmt::Debug> {
    pub from: S,
    pub action: A,
}

/// Next status of a sign, or why the action is refused.
///
/// # Errors
/// When the action does not apply to the current status.
pub fn next_sign_status(
    from: SignStatus,
    action: SignAction,
) -> Result<SignStatus, InvalidTransition<SignStatus, SignAction>> {
    use SignAction as A;
    use SignStatus as S;
    match (from, action) {
        (S::PerluCek | S::Siap | S::Revisi, A::Resolve) => Ok(S::Siap),
        (S::PerluCek | S::Siap | S::Revisi, A::LeaveOpen) => Ok(S::PerluCek),
        (S::Siap, A::Submit) => Ok(S::Diajukan),
        (S::Diajukan, A::Approve) => Ok(S::Disetujui),
        (S::Diajukan, A::RequestChanges) => Ok(S::Revisi),
        _ => Err(InvalidTransition { from, action }),
    }
}

/// Next status of a project, or why the action is refused.
///
/// # Errors
/// When the action does not apply to the current status.
pub fn next_project_status(
    from: ProjectStatus,
    action: ProjectAction,
) -> Result<ProjectStatus, InvalidTransition<ProjectStatus, ProjectAction>> {
    use ProjectAction as A;
    use ProjectStatus as P;
    match (from, action) {
        (P::Draft, A::Submit) => Ok(P::Submitted),
        (P::Submitted, A::StartReview) => Ok(P::InReview),
        (P::InReview, A::Approve) => Ok(P::Approved),
        (P::InReview, A::ReturnForRevision) => Ok(P::Draft),
        (P::Approved | P::Exported, A::Export) => Ok(P::Exported),
        _ => Err(InvalidTransition { from, action }),
    }
}

impl SignStatus {
    /// Writers may still change choices.
    #[must_use]
    pub fn is_editable(self) -> bool {
        matches!(self, Self::PerluCek | Self::Siap | Self::Revisi)
    }

    /// Order in lists: what needs attention first.
    #[must_use]
    pub fn priority(self) -> u8 {
        match self {
            Self::PerluCek => 0,
            Self::Revisi => 1,
            Self::Siap => 2,
            Self::Diajukan => 3,
            Self::Disetujui => 4,
        }
    }

    /// Label shown in the web and mobile clients.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::PerluCek => "Perlu cek",
            Self::Siap => "Siap",
            Self::Diajukan => "Diajukan",
            Self::Disetujui => "Disetujui",
            Self::Revisi => "Revisi",
        }
    }
}

impl ProjectStatus {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draf",
            Self::Submitted => "Diajukan",
            Self::InReview => "Ditinjau",
            Self::Approved => "Disetujui",
            Self::Exported => "Diekspor",
        }
    }
}

/// After a review of a project in review, where it goes given its signs'
/// statuses. `None` means it stays in review: some signs still wait.
#[must_use]
pub fn project_action_after_review(signs: &[SignStatus]) -> Option<ProjectAction> {
    if signs.is_empty() || signs.contains(&SignStatus::Diajukan) {
        return None;
    }
    if signs.iter().all(|s| *s == SignStatus::Disetujui) {
        Some(ProjectAction::Approve)
    } else {
        Some(ProjectAction::ReturnForRevision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ProjectAction as PA;
    use ProjectStatus as P;
    use SignAction as A;
    use SignStatus as S;

    const SIGN_STATUSES: [S; 5] = [S::PerluCek, S::Siap, S::Diajukan, S::Disetujui, S::Revisi];
    const SIGN_ACTIONS: [A; 5] = [A::Resolve, A::LeaveOpen, A::Submit, A::Approve, A::RequestChanges];
    const PROJECT_STATUSES: [P; 5] = [P::Draft, P::Submitted, P::InReview, P::Approved, P::Exported];
    const PROJECT_ACTIONS: [PA; 5] = [
        PA::Submit,
        PA::StartReview,
        PA::Approve,
        PA::ReturnForRevision,
        PA::Export,
    ];

    #[test]
    fn sign_happy_path() {
        let s = next_sign_status(S::PerluCek, A::Resolve).unwrap();
        let s = next_sign_status(s, A::Submit).unwrap();
        assert_eq!(next_sign_status(s, A::Approve), Ok(S::Disetujui));
    }

    #[test]
    fn sign_revision_loop() {
        let s = next_sign_status(S::Diajukan, A::RequestChanges).unwrap();
        assert_eq!(s, S::Revisi);
        let s = next_sign_status(s, A::Resolve).unwrap();
        assert_eq!(next_sign_status(s, A::Submit), Ok(S::Diajukan));
    }

    #[test]
    fn unresolved_sign_cannot_be_submitted() {
        assert!(next_sign_status(S::PerluCek, A::Submit).is_err());
        assert!(next_sign_status(S::Revisi, A::Submit).is_err());
    }

    #[test]
    fn only_submitted_signs_are_reviewed() {
        for from in SIGN_STATUSES {
            for action in [A::Approve, A::RequestChanges] {
                assert_eq!(
                    next_sign_status(from, action).is_ok(),
                    from == S::Diajukan,
                    "{from:?} {action:?}"
                );
            }
        }
    }

    #[test]
    fn approved_sign_is_final() {
        for action in SIGN_ACTIONS {
            assert!(next_sign_status(S::Disetujui, action).is_err());
        }
    }

    #[test]
    fn editable_matches_resolve() {
        for from in SIGN_STATUSES {
            assert_eq!(from.is_editable(), next_sign_status(from, A::Resolve).is_ok());
        }
    }

    #[test]
    fn project_happy_path() {
        let p = next_project_status(P::Draft, PA::Submit).unwrap();
        let p = next_project_status(p, PA::StartReview).unwrap();
        let p = next_project_status(p, PA::Approve).unwrap();
        let p = next_project_status(p, PA::Export).unwrap();
        assert_eq!(p, P::Exported);
        assert_eq!(next_project_status(p, PA::Export), Ok(P::Exported));
    }

    #[test]
    fn draft_cannot_be_exported_or_approved() {
        assert!(next_project_status(P::Draft, PA::Export).is_err());
        assert!(next_project_status(P::Draft, PA::Approve).is_err());
        assert!(next_project_status(P::InReview, PA::Export).is_err());
        assert!(next_project_status(P::Submitted, PA::Approve).is_err());
    }

    #[test]
    fn approved_project_cannot_go_back() {
        for action in [PA::Submit, PA::StartReview, PA::ReturnForRevision] {
            assert!(next_project_status(P::Approved, action).is_err());
            assert!(next_project_status(P::Exported, action).is_err());
        }
    }

    #[test]
    fn every_project_transition_is_known() {
        let allowed = PROJECT_STATUSES
            .iter()
            .flat_map(|f| PROJECT_ACTIONS.iter().map(move |a| (*f, *a)))
            .filter(|(f, a)| next_project_status(*f, *a).is_ok())
            .count();
        assert_eq!(allowed, 6);
    }

    #[test]
    fn review_outcome() {
        use S::{Diajukan, Disetujui, Revisi};
        assert_eq!(project_action_after_review(&[Diajukan, Disetujui]), None);
        assert_eq!(project_action_after_review(&[]), None);
        assert_eq!(
            project_action_after_review(&[Disetujui, Disetujui]),
            Some(PA::Approve)
        );
        assert_eq!(
            project_action_after_review(&[Disetujui, Revisi]),
            Some(PA::ReturnForRevision)
        );
    }

    #[test]
    fn labels_are_indonesian() {
        assert_eq!(S::PerluCek.label(), "Perlu cek");
        assert_eq!(P::InReview.label(), "Ditinjau");
    }

    #[test]
    fn priority_puts_open_work_first() {
        let mut all = SIGN_STATUSES;
        all.sort_by_key(|s| s.priority());
        assert_eq!(all[0], S::PerluCek);
        assert_eq!(all[4], S::Disetujui);
    }
}
