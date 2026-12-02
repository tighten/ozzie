use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Organization {
    /// The GitHub organization whose repositories Ozzie tracks.
    #[env("APP_ORG", default = "tighten")]
    pub name: String,
}

#[derive(Debug, Clone, Section)]
pub struct GitHub {
    #[env("GITHUB_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("GITHUB_CLIENT_SECRET")]
    pub client_secret: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Slack {
    /// Where the weekly stats are posted.
    #[env("SLACK_WEBHOOK_URL")]
    pub webhook_url: Option<String>,
    /// Where operational alerts, such as failed GitHub fetches, are posted.
    #[env("SLACK_OPS_WEBHOOK_URL")]
    pub ops_webhook_url: Option<String>,
}
