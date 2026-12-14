use laravel::http::client;
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::DeepSeek;
use crate::models::MatchReport;

const ENDPOINT: &str = "https://api.deepseek.com/chat/completions";

const ANALYZE_SYSTEM: &str = r#"You are an expert technical recruiter and career coach for the IT industry. You compare a candidate's CV against a job vacancy and produce an honest, structured match assessment.

Respond with a single JSON object and nothing else: no markdown fences, no commentary. The object must have exactly this shape:

{
  "is_it_role": boolean,
  "job_title": string,
  "match_score": integer,
  "recommendation": "strong_match" | "partial_match" | "weak_match",
  "summary": string,
  "matched_skills": string[],
  "missing_skills": string[],
  "strengths": string[],
  "improvements": string[]
}

Rules:
- "is_it_role": true only if the vacancy is for an IT, software, or technology role. Set it to false for any other industry.
- "match_score": an integer from 0 to 100 rating the overall fit.
- "recommendation": "strong_match" when the score is 75 or more, "partial_match" when 50 to 74, and "weak_match" when under 50.
- "summary": two or three sentences explaining the fit.
- "matched_skills": skills from the CV that the vacancy asks for.
- "missing_skills": skills the vacancy asks for that the CV does not show.
- "strengths": the candidate's strongest relevant qualifications.
- "improvements": concrete, honest ways to strengthen the CV for this vacancy."#;

const GENERATE_SYSTEM: &str = r#"You are an expert IT resume writer. Rewrite a candidate's CV into a polished resume that follows the Harvard resume format and is tailored to a specific job vacancy, optimized to pass applicant tracking systems (ATS).

Rules:
- Only use information that appears in the candidate's original CV. Never invent jobs, employers, dates, skills, certifications, or achievements.
- For skills the candidate genuinely has, use the exact terminology from the vacancy (for example, write "React" when the vacancy says "React" and the CV says "React.js").
- Lead with the skills and experience most relevant to the vacancy, and trim or de-emphasize unrelated detail.
- Do not add hidden text, invisible keywords, or anything not present in the candidate's CV.

Output the resume in Markdown, structured exactly like this:

# Firstname Lastname

City, State · phone · email · LinkedIn · GitHub

## Experience

### **Company** — Location
*Job Title* — Month Year – Month Year
- Start every bullet with a strong action verb in the past tense.
- Quantify achievements wherever possible (for example, "Reduced deploy time by 40%").
- Describe impact and results, not just duties.

## Education

### **Institution** — Location
*Degree, Major* — Graduation Year
- Include honors, GPA, or relevant coursework only when it is strong and relevant.

## Skills & Interests

- **Languages & Frameworks:** the languages, frameworks, and libraries the candidate knows.
- **Tools & Platforms:** databases, cloud platforms, and tooling.
- **Certifications / Interests:** as applicable.

Formatting rules:
- Lead with Experience unless the candidate is a recent graduate or student, in which case lead with Education.
- Reverse-chronological order within each section.
- Keep the resume to a single page when possible.
- Use clean, simple Markdown only — no tables, no images, no HTML."#;

pub async fn analyze_match(config: &DeepSeek, cv: &str, vacancy: &str) -> laravel::Result<MatchReport> {
    let user = format!("## Job vacancy\n\n{vacancy}\n\n## Candidate CV\n\n{cv}");
    let content = chat(config, ANALYZE_SYSTEM, &user, true).await?;

    Ok(serde_json::from_str(&content)?)
}

pub async fn generate_cv(config: &DeepSeek, cv: &str, vacancy: &str, report: &MatchReport) -> laravel::Result<String> {
    let user = format!(
        "## Job vacancy\n\n{vacancy}\n\n## Candidate's original CV\n\n{cv}\n\n## Match assessment\n\nMatch score: {}/100\nMatched skills: {}\nMissing skills: {}\nStrengths: {}\n\nRewrite the CV as an ATS-optimized resume for this vacancy.",
        report.match_score,
        report.matched_skills.join(", "),
        report.missing_skills.join(", "),
        report.strengths.join(", "),
    );

    chat(config, GENERATE_SYSTEM, &user, false).await
}

async fn chat(config: &DeepSeek, system: &str, user: &str, json_mode: bool) -> laravel::Result<String> {
    let api_key = config
        .api_key
        .as_deref()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("DEEPSEEK_API_KEY is not set. Add it to your .env file."))?;

    let mut body = json!({
        "model": &config.model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
        "thinking": { "type": "disabled" },
        "temperature": 0.3,
    });

    if json_mode {
        body["response_format"] = json!({ "type": "json_object" });
    }

    let response = client::post(ENDPOINT)
        .token(api_key)
        .json(body)
        .timeout(180.seconds())
        .ensure_successful()
        .await?;

    let content = response
        .json::<serde_json::Value>()?
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();

    if content.is_empty() {
        return Err(laravel::Error::msg("DeepSeek returned an empty response."));
    }

    Ok(content)
}
