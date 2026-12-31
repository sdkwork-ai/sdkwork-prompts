# SDKWork Prompts Open SDK

Generated from `sdkwork-prompts-open-api`.

## Contract

- Surface: `open-api`
- Prefix: `/prompts/v3/api`
- Auth: anonymous public reads in the current contract.
- Dependencies: none.

This SDK must not use the application TokenManager for anonymous operations.

## Composed Facade

`PromptsOpenFacade` provides 8 methods:
- `listPublicTopics(siteSlug, params?)` - List public topics
- `listBoards(siteSlug, params?)` - List public boards
- `listBoardTopics(siteSlug, boardId, params?)` - List board topics
- `retrieveTopic(siteSlug, topicId)` - Retrieve public topic
- `retrieveTopicBySlug(siteSlug, topicSlug)` - Retrieve by slug
- `listTopicReplies(siteSlug, topicId, params?)` - List replies
- `listTags(siteSlug, params?)` - List tags
- `search(siteSlug, query, params?)` - Search public content

## API Key Credential

API-key credential provider will be added only if future protected Open API write operations are approved. Current contract is anonymous-only.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=8c0d0b714dc7d95ec62a1d95d1815822551e3a585153c431e255a896059dffe9 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Prompts Open API SDK |
| SDK family | `sdkwork-prompts-sdk` |
| SDK owner | `sdkwork-prompts` |
| API authority | `sdkwork-prompts-open-api` |
| Surface | `open-api` |
| API prefix | `/prompts/v3/api` |
| Protocol | `http-openapi` |
| Auth | anonymous |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `promptsPublic.prompts.catalog` | `list` | `GET /prompts/v3/api/prompts/catalog` | anonymous | `promptsPublic.prompts.catalog.list` | - |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/prompts-sdk` | `npm install @sdkwork/prompts-sdk` | `sdkwork-prompts-sdk-typescript` | materialized |
| Rust | `sdkwork-prompts-sdk` | `cargo add sdkwork-prompts-sdk` | `sdkwork-prompts-sdk-rust` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [prompts-sdk-integration/SKILL.md](skills/prompts-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `generated/server-openapi/README.md`, `generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
