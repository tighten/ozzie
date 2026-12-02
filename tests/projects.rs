use app::models::{GitHubUser, Issue, Label, Maintainer, Project, PullRequest};
use app::seeders;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn days_ago(days: i64) -> Timestamp {
    laravel::now().minus(days.days()).timestamp()
}

fn issue(number: u64, created_at: Timestamp, labels: &[&str]) -> Issue {
    Issue {
        number,
        title: format!("Issue {number}"),
        body: None,
        html_url: format!("https://github.com/tighten/ozzie/issues/{number}"),
        created_at,
        labels: labels
            .iter()
            .map(|name| Label {
                name: name.to_string(),
                color: "ededed".into(),
            })
            .collect(),
        user: GitHubUser {
            login: "octocat".into(),
            html_url: "https://github.com/octocat".into(),
        },
    }
}

fn pull_request(number: u64, created_at: Timestamp, head_ref: &str) -> PullRequest {
    PullRequest {
        number,
        node_id: format!("PR_{number}"),
        title: format!("Pull request {number}"),
        body: None,
        html_url: format!("https://github.com/tighten/ozzie/pull/{number}"),
        created_at,
        draft: false,
        head_ref: Some(head_ref.into()),
        labels: Vec::new(),
        user: GitHubUser {
            login: "octocat".into(),
            html_url: "https://github.com/octocat".into(),
        },
    }
}

#[laravel::test]
async fn debt_score_weighs_old_and_open_issues_and_pull_requests(_app: Application) -> laravel::Result<()> {
    let issues = vec![issue(1, days_ago(45), &[]), issue(2, days_ago(2), &[])];
    let pull_requests = vec![
        pull_request(3, days_ago(31), "fix-typo"),
        pull_request(4, days_ago(1), "feature"),
    ];

    let project = create!(Project::factory() {
        issues_count: 2,
        pull_requests_count: 2,
        issues: db::Json(issues),
        pull_requests: db::Json(pull_requests),
    })
    .await?;

    assert_eq!(project.old_issues().count(), 1);
    assert_eq!(project.old_pull_requests().count(), 1);
    // 1 old issue (5) + 2 issues (2) + 1 old pull request (25) + 2 pull requests (26)...
    assert_eq!(project.debt_score(), 0.58);

    Ok(())
}

#[laravel::test]
async fn it_finds_shift_pull_requests_and_hacktoberfest_issues(_app: Application) -> laravel::Result<()> {
    let project = create!(Project::factory() {
        issues: db::Json(vec![issue(1, days_ago(1), &["hacktoberfest"]), issue(2, days_ago(1), &["bug"])]),
        pull_requests: db::Json(vec![
            pull_request(3, days_ago(1), "shift-12345"),
            pull_request(4, days_ago(1), "add-feature"),
        ]),
    })
    .await?;

    assert_eq!(
        project
            .hacktoberfest_issues()
            .map(|issue| issue.number)
            .collect::<Vec<_>>(),
        [1]
    );
    assert_eq!(
        project
            .shift_pull_requests()
            .map(|pull| pull.number)
            .collect::<Vec<_>>(),
        [3]
    );

    Ok(())
}

#[laravel::test]
async fn it_reads_projects_written_by_the_php_app(_app: Application) -> laravel::Result<()> {
    // Laravel PHP escaped slashes, kept GitHub's extra fields, and wrote dates with microseconds...
    let issues = r#"[{"created_at":"2026-02-13T16:23:11.000000Z","html_url":"https:\/\/github.com\/tighten\/jigsaw\/issues\/763","pull_request":null,"title":"Deprecation warnings","number":763,"body":null,"labels":[{"id":1,"name":"bug","color":"d73a4a","default":true}],"user":{"login":"CicerBro","id":177757655,"html_url":"https:\/\/github.com\/CicerBro","type":"User"}}]"#;
    let pull_requests = r#"[{"body":"Caches the manifest.","created_at":"2026-02-24T20:28:30.000000Z","draft":false,"html_url":"https:\/\/github.com\/tighten\/jigsaw\/pull\/769","node_id":"PR_kwDOAikiBs7GCNCc","number":769,"title":"Optimize manifest loading.","labels":[],"user":{"login":"midnight-wonderer","html_url":"https:\/\/github.com\/midnight-wonderer"},"head_ref":"patch-1"}]"#;

    let id = db::query!(
        "insert into projects (namespace, name, issues_count, pull_requests_count, issues, pull_requests, created_at, updated_at)
         values ('tighten', 'jigsaw', 1, 1, {issues}, {pull_requests}, now(), now())"
    )
    .insert_returning_id()
    .await?
    .expect("MySQL returns the inserted ID");

    let project = Project::find_or_fail(id).await?;

    let issue = &project.issue_list()[0];
    assert_eq!(issue.number, 763);
    assert_eq!(issue.html_url, "https://github.com/tighten/jigsaw/issues/763");
    assert_eq!(issue.labels[0].name, "bug");
    assert_eq!(issue.user.login, "CicerBro");
    assert_eq!(project.pull_request_list()[0].head_ref.as_deref(), Some("patch-1"));
    assert_eq!(project.issues_count, Some(1));

    Ok(())
}

#[laravel::test]
async fn it_attaches_maintainers_with_timestamps(_app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let maintainer = Maintainer::factory().create().await?;

    project.maintainers().attach(&maintainer).await?;

    let project = Project::query()
        .with(Project::maintainers)
        .find_or_fail(project.id)
        .await?;
    assert_eq!(project.maintainers[0].github_username, maintainer.github_username);

    assert!(project.maintainers[0].join.created_at.is_some());
    assert!(project.maintainers[0].join.updated_at.is_some());

    Ok(())
}

#[laravel::test]
async fn seeding_projects_twice_does_not_duplicate_them(app: Application) -> laravel::Result<()> {
    app.seed(seeders::projects).await;
    let mut project = Project::query().first_or_fail().await?;
    update!(project { issues_count: 7 }).await?;

    app.seed(seeders::projects).await;

    let count = Project::query().count().await?;
    assert!(count > 0);
    assert_eq!(
        Project::query().filter(Project::name.eq(&project.name)).count().await?,
        1
    );
    assert_eq!(Project::find_or_fail(project.id).await?.issues_count, Some(7));

    Ok(())
}
