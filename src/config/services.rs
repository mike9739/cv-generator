use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct DeepSeek {
    #[env("DEEPSEEK_API_KEY")]
    pub api_key: Option<String>,

    #[env("DEEPSEEK_MODEL", default = "deepseek-flash")]
    pub model: String,
}
