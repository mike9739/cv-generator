use laravel::config::Section;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::config::services::DeepSeek;
use crate::models::Analysis;
use crate::services;

#[laravel::input]
#[validate(anyone)]
pub struct StoreAnalysis {
    #[validate(extensions("pdf", "md", "markdown", "txt"), max_kilobytes(10_240))]
    pub cv_file: Option<UploadedFile>,
    #[validate(max_length(60_000))]
    pub cv_text: Option<String>,
    #[validate(required, max_length(60_000))]
    pub vacancy: String,
}

pub async fn index() -> laravel::Result<Page> {
    let analyses = Analysis::query()
        .order_by(Analysis::created_at.desc())
        .limit(10)
        .get()
        .await?;

    Ok(inertia::render("Analyses/Index", props! { analyses }))
}

pub async fn show(analysis: Analysis) -> Page {
    inertia::render("Analyses/Show", props! { analysis })
}

pub async fn store(config: Section<DeepSeek>, Valid(input): Valid<StoreAnalysis>) -> laravel::Result<Redirect> {
    let StoreAnalysis {
        cv_file,
        cv_text,
        vacancy,
    } = input;

    let cv = if let Some(file) = cv_file {
        services::files::extract_text(&file).await?
    } else if let Some(text) = cv_text.filter(|text| !text.trim().is_empty()) {
        text
    } else {
        invalid!("cv_file" => "Upload a CV file or paste your CV text.");
    };

    let report = services::deepseek::analyze_match(&config, &cv, &vacancy).await?;

    let analysis = create!(Analysis {
        original_cv: cv,
        vacancy,
        report,
    })
    .await?;

    Ok(redirect!(show, &analysis))
}
