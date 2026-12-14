use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct MatchReport {
    pub is_it_role: bool,
    pub job_title: String,
    pub match_score: i64,
    pub recommendation: String,
    pub summary: String,
    #[serde(default)]
    pub matched_skills: Vec<String>,
    #[serde(default)]
    pub missing_skills: Vec<String>,
    #[serde(default)]
    pub strengths: Vec<String>,
    #[serde(default)]
    pub improvements: Vec<String>,
}

#[model]
pub struct Analysis {
    pub id: i64,
    pub original_cv: String,
    pub vacancy: String,
    pub report: MatchReport,
    pub optimized_cv: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
