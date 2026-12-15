//! Core anatomy, dimensions and case dossier data for OCULUM.
//!
//! All geometry is procedural and expressed in millimetres (1 scene unit = 1 mm). The numeric
//! model follows population-average schematic eye values and is for teaching only.

#![forbid(unsafe_code)]

pub mod anatomy;
pub mod case;
mod case_data;
pub mod ddx;
pub mod dimensions;
pub mod library;

pub use anatomy::{
    AnatomyStructure, AnatomySystem, SystemId, STRUCTURES, STRUCTURE_IDS, SYSTEMS, SYSTEM_IDS,
    search_structures, structure, structures_in_system,
};
pub use case::{
    CASE_DOSSIER, CaseDossier, EvidenceKind, EvidenceTier, Hypothesis, Investigation,
    InvestigationStatus, OpenQuestion, RedFlag, TimelineCategory, TimelineEvent,
};
pub use ddx::{
    DDX_CATEGORIES, DDX_LANES, DdxCategory, DdxDomain, DdxLane, FLASH_MECHANISMS, FlashMechanism,
    ddx_category, flash_mechanism,
};
pub use dimensions::{
    AXIAL_LENGTH, CORNEA_APEX_Y, CORNEA_HALF_ANGLE, CORNEA_SAGITTA, D, LIMBUS_THETA, LIMBUS_Y,
    LENS_THICKNESS, cornea_sag, deg2rad, rad2deg,
};
pub use library::{
    Answer, CASE_QUESTIONS, CONDITIONS, CaseQuestion, Condition, ConditionCategory,
    EMERGENCY_RED_FLAGS, HOME_TEST_DISCLAIMER, HOME_TESTS, HomeTest, PATIENT_CASE_ANALYSIS,
    PatientCaseAnalysis, RankedCause, SignalLevel, Stage, TestResult, Urgency, VISION_SCENARIOS,
    case_question, condition, conditions_in_category, home_test, score_answers,
};
