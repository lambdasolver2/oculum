//! Structured case dossier for the patient eye narrative.
//!
//! The dossier deliberately separates what is documented, what the patient reports, what is
//! inferred and what is speculative. Nothing here is a diagnosis or medical advice.

#![allow(clippy::struct_excessive_bools)]

pub use super::case_data::CASE_DOSSIER;

/// Evidence tier used for hypotheses and scenario badges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EvidenceTier {
    Case,
    Plausible,
    Speculative,
    Comparator,
}

impl EvidenceTier {
    pub const ALL: [EvidenceTier; 4] = [
        EvidenceTier::Case,
        EvidenceTier::Plausible,
        EvidenceTier::Speculative,
        EvidenceTier::Comparator,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            EvidenceTier::Case => "case",
            EvidenceTier::Plausible => "plausible",
            EvidenceTier::Speculative => "speculative",
            EvidenceTier::Comparator => "comparator",
        }
    }

    /// Human label used on dossier badges (`case-reported` for narrative evidence).
    pub const fn label(self) -> &'static str {
        match self {
            EvidenceTier::Case => "case-reported",
            EvidenceTier::Plausible => "plausible",
            EvidenceTier::Speculative => "speculative",
            EvidenceTier::Comparator => "comparator",
        }
    }

    pub const fn color(self) -> &'static str {
        match self {
            EvidenceTier::Case => "#f6b45b",
            EvidenceTier::Plausible => "#67e8f9",
            EvidenceTier::Speculative => "#c4a1ff",
            EvidenceTier::Comparator => "#94a3b8",
        }
    }
}

/// How a timeline item is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EvidenceKind {
    Documented,
    Reported,
    Inference,
    Model,
    Unknown,
}

impl EvidenceKind {
    pub const fn id(self) -> &'static str {
        match self {
            EvidenceKind::Documented => "documented",
            EvidenceKind::Reported => "reported",
            EvidenceKind::Inference => "inference",
            EvidenceKind::Model => "model",
            EvidenceKind::Unknown => "unknown",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            EvidenceKind::Documented => "documented",
            EvidenceKind::Reported => "patient-reported",
            EvidenceKind::Inference => "inference",
            EvidenceKind::Model => "model",
            EvidenceKind::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimelineCategory {
    Exposure,
    Eye,
    Surgery,
    Infection,
    PostCovid,
    Acute,
    Context,
}

impl TimelineCategory {
    pub const fn id(self) -> &'static str {
        match self {
            TimelineCategory::Exposure => "exposure",
            TimelineCategory::Eye => "eye",
            TimelineCategory::Surgery => "surgery",
            TimelineCategory::Infection => "infection",
            TimelineCategory::PostCovid => "post-covid",
            TimelineCategory::Acute => "acute",
            TimelineCategory::Context => "context",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InvestigationStatus {
    ReportedNormal,
    Unknown,
    NotDone,
    ReportedPositive,
}

impl InvestigationStatus {
    pub const fn id(self) -> &'static str {
        match self {
            InvestigationStatus::ReportedNormal => "reported-normal",
            InvestigationStatus::Unknown => "unknown",
            InvestigationStatus::NotDone => "not-done",
            InvestigationStatus::ReportedPositive => "reported-positive",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            InvestigationStatus::ReportedNormal => "reported normal",
            InvestigationStatus::Unknown => "unknown",
            InvestigationStatus::NotDone => "not done",
            InvestigationStatus::ReportedPositive => "reported positive",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Patient {
    pub identifier: &'static str,
    pub age_years: u8,
    pub sex: &'static str,
    pub ethnicity: &'static str,
    pub context: &'static str,
    pub demographics_note: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct SnapshotChip {
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TimelineEvent {
    pub id: &'static str,
    pub sort_key: &'static str,
    pub date_label: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub evidence: EvidenceKind,
    pub category: TimelineCategory,
    pub highlight: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Hypothesis {
    pub id: &'static str,
    pub title: &'static str,
    pub short_title: &'static str,
    pub tier: EvidenceTier,
    pub summary: &'static str,
    pub fit: &'static [&'static str],
    pub gaps: &'static [&'static str],
    pub tests: &'static [&'static str],
    pub scenario_id: Option<&'static str>,
    pub tags: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct Investigation {
    pub name: &'static str,
    pub status: InvestigationStatus,
    pub note: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct RedFlag {
    pub sign: &'static str,
    pub action: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct OpenQuestion {
    pub id: &'static str,
    pub category: &'static str,
    pub question: &'static str,
    pub why: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct SymptomCluster {
    pub title: &'static str,
    pub items: &'static [&'static str],
    pub interpretation: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct AnalysisCard {
    pub label: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct ExposureAnalysis {
    pub intro: &'static str,
    pub scenarios: &'static [AnalysisCard],
    pub unknowns: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct VzvAnalysis {
    pub intro: &'static str,
    pub possibilities: &'static [AnalysisCard],
    pub unknowns: &'static [&'static str],
    pub bottom_line: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Oct2026 {
    pub summary: &'static str,
    pub considerations: &'static [&'static str],
}

/// Complete structured dossier rendered in the Case tab.
#[derive(Clone, Copy, Debug)]
pub struct CaseDossier {
    pub patient: Patient,
    pub summary: &'static str,
    pub disclaimer: &'static str,
    pub snapshot_chips: &'static [SnapshotChip],
    pub timeline: &'static [TimelineEvent],
    pub hypotheses: &'static [Hypothesis],
    pub investigations: &'static [Investigation],
    pub red_flags: &'static [RedFlag],
    pub open_questions: &'static [OpenQuestion],
    pub symptom_clusters: &'static [SymptomCluster],
    pub exposure_analysis: ExposureAnalysis,
    pub vzv_analysis: VzvAnalysis,
    pub oct_2026: Oct2026,
}

/// The single validated dossier.
#[must_use]
pub fn dossier() -> &'static CaseDossier {
    &CASE_DOSSIER
}

/// Hypotheses matching a tier, or all hypotheses for `None`.
#[must_use]
pub fn hypotheses_by_tier(tier: Option<EvidenceTier>) -> Vec<&'static Hypothesis> {
    CASE_DOSSIER
        .hypotheses
        .iter()
        .filter(|h| tier.is_none_or(|t| h.tier == t))
        .collect()
}

/// Look up a hypothesis by identifier (e.g. `"H1"`).
#[must_use]
pub fn hypothesis_by_id(id: &str) -> Option<&'static Hypothesis> {
    CASE_DOSSIER.hypotheses.iter().find(|h| h.id == id)
}

/// Timeline sorted lexicographically by its ISO-like `sort_key`.
#[must_use]
pub fn sorted_timeline() -> Vec<&'static TimelineEvent> {
    let mut items: Vec<_> = CASE_DOSSIER.timeline.iter().collect();
    items.sort_by(|a, b| a.sort_key.cmp(b.sort_key));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dossier_counts_and_timeline_order_are_consistent() {
        let d = dossier();
        assert_eq!(d.patient.identifier, "Patient");
        assert_eq!(d.patient.age_years, 30);
        assert!(d.timeline.len() >= 10);
        let sorted = sorted_timeline();
        for pair in sorted.windows(2) {
            assert!(pair[0].sort_key <= pair[1].sort_key);
        }
        assert!(d.hypotheses.len() >= 12);
        assert!(hypotheses_by_tier(Some(EvidenceTier::Plausible)).len() >= 3);
        assert!(hypotheses_by_tier(Some(EvidenceTier::Speculative)).len() >= 2);
        assert_eq!(d.hypotheses.len(), hypotheses_by_tier(None).len());
        for h in d.hypotheses {
            assert!(EvidenceTier::ALL.iter().any(|t| t.id() == h.tier.id()));
            assert!(!h.fit.is_empty(), "{} lacks fit", h.id);
            assert!(!h.gaps.is_empty(), "{} lacks gaps", h.id);
            assert!(!h.tests.is_empty(), "{} lacks tests", h.id);
        }
        assert_eq!(hypothesis_by_id("H1").unwrap().scenario_id, Some("vasospasm"));
        assert!(hypothesis_by_id("H99").is_none());
        assert!(d.red_flags.len() >= 5);
        assert!(!d.disclaimer.is_empty());
    }
}
