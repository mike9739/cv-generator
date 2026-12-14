export type MatchReport = {
    is_it_role: boolean;
    job_title: string;
    match_score: number;
    recommendation: string;
    summary: string;
    matched_skills: string[];
    missing_skills: string[];
    strengths: string[];
    improvements: string[];
};

export type Analysis = {
    id: number;
    original_cv: string;
    vacancy: string;
    report: MatchReport;
    optimized_cv: string | null;
    created_at: string;
    updated_at: string;
};
