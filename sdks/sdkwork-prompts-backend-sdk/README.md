# SDKWork Prompts Backend SDK

Generated from `sdkwork-prompts-backend-api`.

## Contract

- Surface: `backend-api`
- Prefix: `/backend/v3/api`
- Auth: SDKWork dual-token in explicit backend-admin contexts.
- Dependency SDKs: appbase backend, Drive backend, search backend, messaging backend.

## Composed Facade

`PromptsBackendFacade` provides 30+ methods:
- Node CRUD, topic prefixes
- Topic CRUD + pin/feature/lock/move
- Moderation queue, cases, decisions
- Sanctions management
- Reputation rules, ledger
- Trust levels, badges
- Board/topic stats
- Search reindex
- Audit actions

## Generation

SDK output will be generated using the canonical SDKWork generator after route manifests and OpenAPI are reviewed.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=95ba87a29f901cee9079b7a1ba8b714432d91d7923b2760dc7726ec8da0c4476 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Prompts Backend API SDK |
| SDK family | `sdkwork-prompts-backend-sdk` |
| SDK owner | `sdkwork-prompts` |
| API authority | `sdkwork-prompts-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `promptsAdmin.prompts.admin.definitions` | `list` | `GET /backend/v3/api/prompts` | dual-token | `promptsAdmin.prompts.admin.definitions.list` | - |
| `promptsAdmin.prompts.admin.definitions` | `create` | `POST /backend/v3/api/prompts` | dual-token | `promptsAdmin.prompts.admin.definitions.create` | - |
| `promptsAdmin.prompts.admin.versions` | `list` | `GET /backend/v3/api/prompts/{promptId}/versions` | dual-token | `promptsAdmin.prompts.admin.versions.list` | - |
| `promptsAdmin.prompts.admin.versions` | `create` | `POST /backend/v3/api/prompts/{promptId}/versions` | dual-token | `promptsAdmin.prompts.admin.versions.create` | - |
| `promptsAdmin.prompts.admin.versions` | `publish` | `POST /backend/v3/api/prompts/versions/{versionId}/publish` | dual-token | `promptsAdmin.prompts.admin.versions.publish` | - |
| `promptsAdmin.prompts.admin.versions` | `render` | `POST /backend/v3/api/prompts/versions/{versionId}/render` | dual-token | `promptsAdmin.prompts.admin.versions.render` | - |
| `promptsAdmin.prompts.admin.bindings` | `list` | `GET /backend/v3/api/prompts/{promptId}/bindings` | dual-token | `promptsAdmin.prompts.admin.bindings.list` | - |
| `promptsAdmin.prompts.admin.bindings` | `create` | `POST /backend/v3/api/prompts/{promptId}/bindings` | dual-token | `promptsAdmin.prompts.admin.bindings.create` | - |
| `promptsAdmin.prompts.admin.bindings` | `update` | `PUT /backend/v3/api/prompts/bindings/{bindingId}` | dual-token | `promptsAdmin.prompts.admin.bindings.update` | - |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/prompts-backend-sdk` | `npm install @sdkwork/prompts-backend-sdk` | `sdkwork-prompts-backend-sdk-typescript` | materialized |
| Rust | `sdkwork-prompts-backend-sdk` | `cargo add sdkwork-prompts-backend-sdk` | `sdkwork-prompts-backend-sdk-rust` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | rust: sdkwork-iam-backend-sdk; typescript: @sdkwork/iam-backend-sdk |
| `../sdkwork-drive/sdks/sdkwork-drive-backend-sdk` | drive-backend-capability | `sdkwork-drive.backend` | `/backend/v3/api` | rust: sdkwork-drive-backend-sdk-generated; typescript: @sdkwork-internal/drive-backend-sdk-generated |
| `../sdkwork-search/sdks/sdkwork-search-backend-sdk` | search-backend-capability | `sdkwork-search-backend-api` | `/backend/v3/api` | typescript: @sdkwork/search-backend-sdk |
| `../sdkwork-messaging/sdks/sdkwork-messaging-backend-sdk` | messaging-backend-capability | `sdkwork-messaging-backend-api` | `/backend/v3/api` | typescript: @sdkwork/messaging-backend-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [prompts-backend-sdk-integration/SKILL.md](skills/prompts-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-prompts-backend-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-prompts-backend-sdk-rust/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
