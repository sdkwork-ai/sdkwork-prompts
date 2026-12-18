use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use sdkwork_intelligence_prompts_ai_contract::commands::{
    ListPromptBindingsQuery, ListPromptVersionsQuery, ListPromptsQuery, PromptAiSubject,
};
use sdkwork_intelligence_prompts_ai_contract::ports::PromptAiRepository;
use sdkwork_intelligence_prompts_ai_repository_sqlx::SqlxPromptAiRepository;

const BASELINE: &str =
    include_str!("../../../database/ddl/baseline/postgres/0001_prompts_baseline.sql");

fn postgres_url() -> Option<String> {
    std::env::var("SDKWORK_PROMPTS_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
}

async fn connect(url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect(url)
        .await
        .expect("connect prompts test database")
}

fn subject() -> PromptAiSubject {
    PromptAiSubject {
        tenant_id: 100001,
        organization_id: 0,
        operator_id: 1,
    }
}

/// Prepares one isolated schema holding the prompts baseline.
async fn prepare_schema() -> Option<(PgPool, PgPool, String)> {
    let url = postgres_url()?;
    let admin = connect(&url).await;
    let schema = format!(
        "prompts_list_order_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA \"{schema}\"")))
        .execute(&admin)
        .await
        .expect("create prompts test schema");
    let pool = connect(&url).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SET search_path TO \"{schema}\""
    )))
    .execute(&pool)
    .await
    .expect("set prompts test search path");
    sqlx::raw_sql(BASELINE)
        .execute(&pool)
        .await
        .expect("apply prompts baseline");
    Some((admin, pool, schema))
}

async fn drop_schema(admin: &PgPool, pool: PgPool, schema: &str) {
    pool.close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP SCHEMA \"{schema}\" CASCADE"
    )))
    .execute(admin)
    .await
    .expect("drop prompts test schema");
    admin.close().await;
}

/// `prompts.admin.definitions.list`: without an explicit sort, the newest
/// definition (by creation) comes first and a same-timestamp tie uses id DESC.
/// An updated older record must not jump ahead of a newer created one.
#[tokio::test]
async fn admin_definitions_default_to_newest_created_first() {
    let Some((admin, pool, schema)) = prepare_schema().await else {
        return;
    };
    sqlx::raw_sql(
        r#"
        INSERT INTO ai_prompt
            (id, uuid, tenant_id, organization_id, prompt_key, name, prompt_type, visibility,
             created_at, updated_at)
        VALUES
            (1001, 'prompt.order.1', 100001, 0, 'aaa-old-but-recently-updated', 'Old updated',
             'general', 'private', '2024-01-01T00:00:00Z', '2024-06-01T00:00:00Z'),
            (1002, 'prompt.order.2', 100001, 0, 'newest-created-low-id', 'Newest low id',
             'general', 'private', '2024-03-01T00:00:00Z', '2024-03-01T00:00:00Z'),
            (1003, 'prompt.order.3', 100001, 0, 'newest-created-high-id', 'Newest high id',
             'general', 'private', '2024-03-01T00:00:00Z', '2024-03-01T00:00:00Z');
        "#,
    )
    .execute(&pool)
    .await
    .expect("insert ordered prompts");

    let repository = SqlxPromptAiRepository::new(pool.clone());
    let items = repository
        .list_prompts(ListPromptsQuery {
            subject: subject(),
            keyword: None,
            prompt_type: None,
            visibility: None,
            status: None,
            category_id: None,
            page_no: 1,
            page_size: 50,
            offset: 0,
        })
        .await
        .expect("list prompts");
    assert_eq!(
        items.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![1003, 1002, 1001],
        "definitions default to created_at DESC, id DESC"
    );

    drop_schema(&admin, pool, &schema).await;
}

/// `prompts.admin.versions.list`: the newest version by creation comes first
/// even when its version number sorts below an older one.
#[tokio::test]
async fn admin_versions_default_to_newest_created_first() {
    let Some((admin, pool, schema)) = prepare_schema().await else {
        return;
    };
    sqlx::raw_sql(
        r#"
        INSERT INTO ai_prompt
            (id, uuid, tenant_id, organization_id, prompt_key, name, prompt_type, visibility)
        VALUES
            (2001, 'prompt.version.host', 100001, 0, 'version-host', 'Version host',
             'general', 'private');
        INSERT INTO ai_prompt_version
            (id, uuid, tenant_id, organization_id, prompt_id, version_no, title, content,
             lifecycle_status, created_at, updated_at)
        VALUES
            (2101, 'prompt.version.1', 100001, 0, 2001, 'v9.0.0-old', 'Old version', 'old',
             'published', '2024-01-01T00:00:00Z', '2024-06-01T00:00:00Z'),
            (2102, 'prompt.version.2', 100001, 0, 2001, 'v1.0.0-new-low-id', 'New low id',
             'new low', 'draft', '2024-03-01T00:00:00Z', '2024-03-01T00:00:00Z'),
            (2103, 'prompt.version.3', 100001, 0, 2001, 'v2.0.0-new-high-id', 'New high id',
             'new high', 'draft', '2024-03-01T00:00:00Z', '2024-03-01T00:00:00Z');
        "#,
    )
    .execute(&pool)
    .await
    .expect("insert ordered prompt versions");

    let repository = SqlxPromptAiRepository::new(pool.clone());
    let items = repository
        .list_versions(ListPromptVersionsQuery {
            subject: subject(),
            prompt_id: 2001,
        })
        .await
        .expect("list prompt versions");
    assert_eq!(
        items.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![2103, 2102, 2101],
        "versions default to created_at DESC, id DESC"
    );

    drop_schema(&admin, pool, &schema).await;
}

/// `prompts.admin.bindings.list`: the newest binding by creation comes first;
/// `priority` is not an implicit list order.
#[tokio::test]
async fn admin_bindings_default_to_newest_created_first() {
    let Some((admin, pool, schema)) = prepare_schema().await else {
        return;
    };
    sqlx::raw_sql(
        r#"
        INSERT INTO ai_prompt
            (id, uuid, tenant_id, organization_id, prompt_key, name, prompt_type, visibility)
        VALUES
            (3001, 'prompt.binding.host', 100001, 0, 'binding-host', 'Binding host',
             'general', 'private');
        INSERT INTO ai_prompt_binding
            (id, uuid, tenant_id, organization_id, prompt_id, owner_type, owner_id,
             binding_role, priority, created_at)
        VALUES
            (3101, 'prompt.binding.1', 100001, 0, 3001, 'agent', 1, 'system', 1,
             '2024-01-01T00:00:00Z'),
            (3102, 'prompt.binding.2', 100001, 0, 3001, 'agent', 2, 'system', 999,
             '2024-03-01T00:00:00Z'),
            (3103, 'prompt.binding.3', 100001, 0, 3001, 'agent', 3, 'system', 999,
             '2024-03-01T00:00:00Z');
        "#,
    )
    .execute(&pool)
    .await
    .expect("insert ordered prompt bindings");

    let repository = SqlxPromptAiRepository::new(pool.clone());
    let items = repository
        .list_bindings(ListPromptBindingsQuery {
            subject: subject(),
            prompt_id: 3001,
        })
        .await
        .expect("list prompt bindings");
    assert_eq!(
        items.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![3103, 3102, 3101],
        "bindings default to created_at DESC, id DESC, not priority ASC"
    );

    drop_schema(&admin, pool, &schema).await;
}
