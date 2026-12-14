use laravel::http::client::{self, Attachment};
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Analysis, MatchReport};

fn match_report() -> MatchReport {
    MatchReport {
        is_it_role: true,
        job_title: "Backend Engineer".into(),
        match_score: 82,
        recommendation: "strong_match".into(),
        summary: "Strong Rust background.".into(),
        matched_skills: vec!["Rust".into(), "PostgreSQL".into()],
        missing_skills: vec!["Kubernetes".into()],
        strengths: vec!["Six years of Rust".into()],
        improvements: vec!["Add cloud experience".into()],
    }
}

fn analyze_response() -> serde_json::Value {
    json!({
        "choices": [{
            "message": {
                "content": serde_json::to_string(&json!({
                    "is_it_role": true,
                    "job_title": "Backend Engineer",
                    "match_score": 82,
                    "recommendation": "strong_match",
                    "summary": "Strong Rust background.",
                    "matched_skills": ["Rust", "PostgreSQL"],
                    "missing_skills": ["Kubernetes"],
                    "strengths": ["Six years of Rust"],
                    "improvements": ["Add cloud experience"]
                })).unwrap()
            }
        }]
    })
}

fn generate_response() -> serde_json::Value {
    json!({
        "choices": [{
            "message": { "content": "# Backend Engineer\n\nOptimized CV." }
        }]
    })
}

#[laravel::test]
async fn the_form_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn an_analysis_is_created_from_pasted_text(app: Application) {
    let _http = client::fake().with("api.deepseek.com/*", analyze_response());

    app.post("/analyses")
        .form([
            ("cv_text", "I am a Rust developer."),
            ("vacancy", "Backend Engineer with Rust."),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("analyses", json!({ "original_cv": "I am a Rust developer." }))
        .await;
}

#[laravel::test]
async fn an_analysis_is_created_from_an_uploaded_file(app: Application) {
    let _http = client::fake().with("api.deepseek.com/*", analyze_response());

    app.post("/analyses")
        .attach(
            "cv_file",
            Attachment::from_data("# CV\nI am a Rust developer.".to_string(), "cv.md"),
        )
        .form([("vacancy", "Backend Engineer with Rust.")])
        .await
        .assert_redirect();

    app.assert_database_has("analyses", json!({ "original_cv": "# CV\nI am a Rust developer." }))
        .await;
}

#[laravel::test]
async fn an_analysis_is_created_from_a_pdf_file(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.deepseek.com/*", analyze_response());

    app.post("/analyses")
        .attach("cv_file", Attachment::from_path("tests/fixtures/cv.pdf"))
        .form([("vacancy", "Backend Engineer with Rust.")])
        .await
        .assert_redirect();

    let analyses = Analysis::query().get().await?;
    assert_eq!(analyses.len(), 1);
    assert!(analyses[0].original_cv.contains("Hello PDF, I am a Rust developer"));

    Ok(())
}

#[laravel::test]
async fn a_cv_requires_a_file_or_pasted_text(app: Application) {
    app.post("/analyses")
        .from("/")
        .form([("vacancy", "Backend Engineer with Rust.")])
        .await
        .assert_redirect_back_with_errors(&["cv_file"]);
}

#[laravel::test]
async fn an_analysis_shows_its_report(app: Application) -> laravel::Result<()> {
    let report = match_report();
    let analysis = create!(Analysis {
        original_cv: "I am a Rust developer.",
        vacancy: "Backend Engineer with Rust.",
        report,
    })
    .await?;

    app.get(format!("/analyses/{}", analysis.id))
        .await
        .assert_inertia()
        .component("Analyses/Show")
        .equals("analysis.report.job_title", "Backend Engineer")
        .equals("analysis.report.match_score", 82);

    Ok(())
}

#[laravel::test]
async fn a_cv_is_generated_for_an_analysis(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.deepseek.com/*", generate_response());

    let report = match_report();
    let analysis = create!(Analysis {
        original_cv: "I am a Rust developer.",
        vacancy: "Backend Engineer with Rust.",
        report,
    })
    .await?;

    app.post(format!("/analyses/{}/cv", analysis.id))
        .await
        .assert_redirect();

    app.assert_database_has(
        "analyses",
        json!({ "id": analysis.id, "optimized_cv": "# Backend Engineer\n\nOptimized CV." }),
    )
    .await;

    Ok(())
}
