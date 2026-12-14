use laravel::config::Section;
use laravel::model::update;
use laravel::prelude::*;

use crate::config::services::DeepSeek;
use crate::models::Analysis;
use crate::services;

use super::analyses;

pub async fn store(config: Section<DeepSeek>, mut analysis: Analysis) -> laravel::Result<Redirect> {
    if !analysis.report.is_it_role {
        return Ok(Redirect::back());
    }

    let generated =
        services::deepseek::generate_cv(&config, &analysis.original_cv, &analysis.vacancy, &analysis.report).await?;

    update!(analysis {
        optimized_cv: Some(generated)
    })
    .await?;

    Ok(redirect!(analyses::show, &analysis))
}
