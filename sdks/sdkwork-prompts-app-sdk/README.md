# SDKWork Prompts App SDK

Generated from `sdkwork-prompts-app-api`.

## Contract

- Surface: `app-api`
- Prefix: `/app/v3/api`
- Auth: SDKWork dual-token through the application global TokenManager.
- Dependency SDKs: appbase app, Drive app, search app, messaging app.

## Composed Facade

`PromptsAppFacade` provides 22 methods:
- Node tree listing
- Topic CRUD + revisions
- Reply CRUD + revisions
- Accepted reply (Q&A)
- Poll votes, reactions, votes
- Bookmarks, read state
- Reports, feed, search

## Generation

SDK output will be generated using the canonical SDKWork generator after OpenAPI review.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=fad2ded2aa6c43daf12ae3d57ef5bb6142aed66c038f4417ceb287108913aa0b template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Prompts App API SDK |
| SDK family | `sdkwork-prompts-app-sdk` |
| SDK owner | `sdkwork-prompts` |
| API authority | `sdkwork-prompts-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `prompts.templates` | `list` | `GET /app/v3/api/prompts/templates` | dual-token | `prompts.templates.list` | List prompt templates. |
| `prompts.templates` | `create` | `POST /app/v3/api/prompts/templates` | dual-token | `prompts.templates.create` | Create prompt template. |
| `prompts.templates` | `retrieve` | `GET /app/v3/api/prompts/templates/{templateId}` | dual-token | `prompts.templates.retrieve` | Get prompt template. |
| `prompts.templates` | `update` | `PATCH /app/v3/api/prompts/templates/{templateId}` | dual-token | `prompts.templates.update` | Update prompt template metadata. |
| `prompts.templateVersions` | `list` | `GET /app/v3/api/prompts/templates/{templateId}/versions` | dual-token | `prompts.templateVersions.list` | List template versions. |
| `prompts.templateVersions` | `create` | `POST /app/v3/api/prompts/templates/{templateId}/versions` | dual-token | `prompts.templateVersions.create` | Create template version. |
| `prompts.agentTemplates` | `list` | `GET /app/v3/api/prompts/agent_templates` | dual-token | `prompts.agentTemplates.list` | List agent prompt templates. |
| `prompts.agentTemplates` | `retrieve` | `GET /app/v3/api/prompts/agent_templates/{templateId}` | dual-token | `prompts.agentTemplates.retrieve` | Get agent prompt template. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/prompts-app-sdk` | `npm install @sdkwork/prompts-app-sdk` | `sdkwork-prompts-app-sdk-typescript` | materialized |
| Rust | `sdkwork-prompts-app-sdk` | `cargo add sdkwork-prompts-app-sdk` | `sdkwork-prompts-app-sdk-rust` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-app-capability | `sdkwork-iam-app-api` | `/app/v3/api` | rust: sdkwork-iam-app-sdk; typescript: @sdkwork/iam-app-sdk |
| `../sdkwork-drive/sdks/sdkwork-drive-app-sdk` | drive-app-capability | `sdkwork-drive.app` | `/app/v3/api` | rust: sdkwork-drive-app-sdk-generated; typescript: @sdkwork-internal/drive-app-sdk-generated |
| `../sdkwork-search/sdks/sdkwork-search-app-sdk` | search-app-capability | `sdkwork-search-app-api` | `/app/v3/api` | typescript: @sdkwork/search-app-sdk |
| `../sdkwork-messaging/sdks/sdkwork-messaging-app-sdk` | messaging-app-capability | `sdkwork-messaging-app-api` | `/app/v3/api` | typescript: @sdkwork/messaging-app-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [prompts-app-sdk-integration/SKILL.md](skills/prompts-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-prompts-app-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-prompts-app-sdk-rust/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
