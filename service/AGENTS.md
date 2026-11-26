# Agent guide: Zerpto invoicing service

This is `service/`, the Rust service of `srv.invoicing`. Run its commands from here; paths below are relative to this folder. The federated frontend and the extension's `manifest.yaml` are in [`../federation`](../federation) and `../manifest.yaml`, and the CI workflows are in `../.github/`. Paths starting with `../../` point at other repositories checked out next to this one; if one is missing, ask the user where it is.

## What this project is

`com.zerpto.srv.invoicing` is the **invoicing service** of Zerpto. It started as
a copy of the Zerpto service template (`srv.template`). It serves customer invoices
and vendor bills (`/v1/ar/invoices`, `/v1/ap/invoices`), customer invoices from a sales order's
posted deliveries (`POST /v1/sales/orders/{id}/invoice`), publishes `ar_invoice.posted`,
`ar_invoice.voided` and the `amount_due_changed` events, serves `CustomerInvoices` and
`VendorBills` over gRPC, and moves `amount_due` from payment's events; the rest of its scope is
not built yet.

- Language: **Rust**. Framework: **[Loco](https://loco.rs)** ("Rails for Rust").
- Crate `zerpto_invoicing`, binary `invoicing`, service name `invoicing`
  (`SERVICE_NAME`, which names the NATS stream `INVOICING` and the subjects
  `zerpto.invoicing.>`), default database `zerpto_invoicing_development`.
- Source of truth for behavior: the monolith at
  **`/Users/fathur/Codes/com.zerpto.api-rs`**. Read it (read-only) to see how a
  feature currently works, then port it. Do not modify the monolith from here.
- The monolith is being split into **12 services**; this is the invoicing one. It
  owns receivables and payables documents: customer (AR) invoices, vendor bills
  (AP), AP credit notes, purchasing bills and invoice documents, and the AR and AP
  aging reports.
- REST contract: `../../contract.openapi/specs/services/invoicing.yaml`, in the sibling
  `contract.openapi` project (source of truth; change the spec first, then the
  code). Which monolith modules (models, controllers, migrations, workers) belong
  here is not recorded. Ask the user before porting a module.
- Keep anything that is not invoicing out of this repo. Anything every service needs
  belongs in `zerpto-core`.

## The shared crate: `zerpto-core`

Everything every service needs lives in a separate repo/crate,
**`zerpto-core`** (sibling directory `../srv.core`), not in this service. A
service depends on it by git tag and updates by bumping the tag
(`[workspace.dependencies]` in `Cargo.toml`; today it is a `path` dependency for
local development). One crate with feature flags: `events`, `iam`,
`relay` (HTTP, validation, gRPC health, settings and Sentry are always on). This
service enables all four; drop a flag it turns out not to need.

- **In core:** the HTTP contract (`Problem`, envelope, paging, id encoding,
  idempotency, filters, money, `Nullable`, `CurrentSession`), the IAM
  authorization client, the health service and proto, events (outbox, relay,
  consumer, cleanup task and the outbox migration), relay, settings (`CoreSettings`), and the Sentry,
  not-found, authorization, SQL-report and events initializers.
- **In this service:** its `/v1` controllers, requests and responses, models and
  migrations, id prefixes, gRPC server and peer clients, event subscriptions,
  workers, tasks, config and `app.rs` wiring.
- **Never fix shared behavior inside a service.** Change it in core, release a
  tag, bump it here. Never copy core code into a service.
- Core pins the Loco version; this crate's `loco-rs` must be on the same minor.
  Upgrade both together.
- Core's own rules are in its `AGENTS.md`. Paths in "Building blocks" below
  other than `http/v1`, `workers/`, `events/subscriptions.rs`,
  `initializers/grpc.rs` and `grpc/` refer to `zerpto-core`'s `src/`.

## Hard rules

1. **Do not run any `cargo` command in this project.** That covers `cargo
   build`, `check`, `clippy`, `fmt`, `test`, `nextest`, `run`, `loco ...` and
   the rest, in any scope and in the background. Write the code and tell the
   user which commands to run.
2. **Never run tests.** Write and update tests, but leave running them to the
   user.
3. **Ask when unsure.** If a service boundary, data owner or API contract is
   unclear, ask the user. Do not guess.
4. **Never copy secrets.** The monolith's `.env` and `config/*.yaml` contain
   real keys and JWT secrets. This service's config reads everything from env vars
   (`get_env(name=..., default=...)`) with obvious placeholder defaults. Commit
   `.env.example` only, never `.env`.

## Auth in a service

This service has no `users` table, login routes or mailers (only the IAM service
does; Loco's sample auth was removed). It validates the shared JWT with
`zerpto_core::http::session::CurrentSession` (signature and expiry only) and reads
`user_id()` / `tenant_id()`. Authorization (roles, permissions, plans) is not in
the token: ask the IAM service over gRPC. `auth.jwt.secret` comes from
`JWT_SECRET` and must be identical in every service.

## Scaffold status

SQLite is not used. `loco-rs` is built with `default-features = false` and an
explicit feature list (no `db-sqlite`; **`db-postgres` must be in the list**,
or every connection fails with "Postgres support disabled"), and `sea-orm` only
enables `sqlx-postgres`. The lockfile resolves `loco-rs` 1.3, whose default
features differ from 1.2: re-check the feature list when upgrading Loco. Do not add SQLite back, not even for tests: tests run against
Postgres.

The base comes from `srv.template`, which was generated once with `loco new`
(Loco 1.2.0: Postgres, async background workers, no assets; the sample
`users`/auth code was then removed). The shared building blocks were then written
by hand and moved into `zerpto-core`. The crate is `zerpto_invoicing`. The AR
invoice and AP bill models, migrations (`m20261208_*`) and endpoints were
hand-written, not generated, as were the payment ledger, the event subscriptions
and the gRPC server; `workers/downloader.rs` is still Loco's sample worker. Treat the code as unverified until the user has run
the checks at the end of this file. The template's one-off `loco new` run does not
authorize any `cargo`/`loco` execution here: rule 1 applies to everything. Prefer
generated code over hand-written files: when a generator would create something,
ask the user to run it rather than hand-writing it, and hand-write only what no
generator produces.

## Architecture decisions

| Topic | Decision |
|---|---|
| Database | **One Postgres database per service.** The service owns its schema and migrations. No cross-service joins or foreign keys. Reference other services' data by ID (for example `tenant_id`, `user_id`) and treat those IDs as opaque. |
| Internal calls | **gRPC** between services (`tonic` + `prost`; the contracts live in `contract.proto`). See "Building blocks" below. |
| Events | **NATS JetStream** with a transactional outbox. See "Building blocks" below. |
| Queue jobs | Loco `BackgroundQueue` on **Redis**. See "Building blocks" below. |
| External API | REST/JSON via Loco controllers under `/v1/...`, as in the monolith. Expose only what clients or the gateway need. |
| IAM | One JWT scheme shared across services (same claims, validated the same way). The IAM service owns users, sessions and tenants; do not re-implement that logic here. |
| Tenancy | Multi-tenant by `tenant_id`. Every query is scoped by tenant. |
| Config | All environment-specific values come from env vars. Keep `PORT`, `DATABASE_URL`, `GRPC_PORT` and peer service addresses configurable. |

Open items to settle with the user: the git URLs for `zerpto-core` and
`zerpto-proto` (CI cannot build while they are `path` dependencies), gateway or
edge routing, how services discover each other (today: peer URLs from env vars),
the shared JWT secret handling, and authentication on gRPC calls (none yet; add a
tonic interceptor that checks the shared JWT).

## Building blocks

### `/v1` requests and responses (same contract as the monolith)
- Layout: `src/http/<version>/{controllers,requests,response}` in the service.
  Error type, envelope and paging come from `zerpto_core::http`, the `json`
  helper from `zerpto_core::helpers`. A new
  version copies the `v1/` layout, is declared in `http/mod.rs` and mounted in
  `App::routes`.
- Health: use Loco's built-in `/_ping`, `/_health` and `/_readiness` (from
  `AppRoutes::with_default_routes()`, plain `{ok}` body); the service has no
  `/v1/health` of its own.
- Success: `{data, meta}` via `zerpto_core::helpers::json(status, data, meta)`;
  `EmptyMeta` when there is no meta. Lists use `PageListMeta` / `CursorListMeta`
  from `http/envelope.rs`.
- Errors: return `ApiResult<T>` and build a `Problem` (`bad_request`,
  `not_found`, `unprocessable`, ...) with a stable `code` (logged, not
  sent). The body is `{error: {message, request_id}}`, plus `details` on a
  validation failure (`ValidatedJson`, `Problem::validation`); no `code`, no
  `field`.
- Routes are declared in `http/v1/routing.rs`, one `Routes` per controller with
  `.layer(from_fn(with_request_id))`; handlers are `pub async fn` in
  `http/v1/controllers/<name>.rs`. `App::routes` mounts them with
  `add_routes(http::v1::routing::routes())`.
- Request bodies live in `src/http/v1/requests/<area>.rs`: `#[derive(Validate)]`
  with rules on the fields (shared ones in `zerpto_core::validation::rules`, a
  struct-level `schema` rule for cross-field checks), taken in handlers as
  `ValidatedJson<T>`, then an `into_domain()` that trims and parses. Database
  rules (uniqueness, existence) go on the model. Response DTOs live in
  `src/http/v1/response/<area>.rs`. Both derive `ts-rs::TS`.

- Pagination: page-numbered lists take `Query<Paging>` (`?page=`, `?per_page=`,
  default 25, max 100) and respond with
  `PageListMeta { pagination: PagePagination::new(&page.meta, &uri) }`.
  Cursor lists take `Query<CursorPaging>` (`?limit=`, `?cursor=`, default 50,
  max 100) and respond with `CursorListMeta`. Both live in
  `http/paging.rs` and `http/envelope.rs`, as in the monolith.

### Error reporting (Sentry)
- `initializers/sentry.rs` starts Sentry when `SENTRY_DSN` is set; unset, it is
  a no-op. Panics are reported automatically, and `Problem`'s `internal` path
  reports every unexpected `/v1` error with a `request_id` tag.
- Expected errors (`bad_request`, `not_found`, ...) are not reported. Errors in
  workers, gRPC handlers and event consumers are only logged; call
  `sentry::capture_message` / `capture_error` there when one needs alerting.
- Never put secrets or personal data in error messages or tags.

### Shared HTTP helpers (core's `src/http/`)
Ported from the monolith so all services behave identically. Use them; do not
re-implement them per service.
- `idempotency.rs`: `Idempotency-Key` for create endpoints (`IdempotencyKey`:
  `from_headers`, `recall`, `remember`; 24 h, keyed by operation + caller, stores only a
  reference to the result). Needs the Redis cache in production.
- `filters.rs`: `QueryParam` parses `RFC 3339` timestamps and `YYYY-MM-DD`
  dates in query strings into `400` problems.
- `nullable.rs`: `Nullable<T>` for PATCH bodies (missing vs `null` vs value).
- `zerpto_core::helpers` (money): money and quantity are strings, never floats;
  `format_amount`, `format_price`, `format_quantity`, `parse_amount`, `IDR`.
- `initializers/query_log/`: in development only, adds the SQL a request ran
  to `meta.debug` and an `X-Query-Count` header.
- CORS is configured in `config/{development,production}.yaml`
  (`WEB_APP_URL`), with the `idempotency-key` header allowed.

### Permissions (gRPC to the IAM service, no cache)
- Roles change often and must apply at once, so nothing is cached. A handler
  calls `session.require_any(&ctx, &["ar.read", "ar.manage"]).await?`
  (`http/session.rs`), which asks the IAM service's
  `zerpto.iam.v1.Authorization/Authorize` for every request. Any-of
  semantics; `*` grants all.
- Failure modes: `403 permission_denied`, `403 plan_required`,
  `403 account_deactivated`, and **fail closed** `503 iam_unavailable`
  when IAM cannot answer.
- `proto/zerpto/iam/v1/authorization.proto` lives in `contract.proto` and is
  owned by the IAM service. Change it there, additive only, and release a tag.
  Config: `IAM_GRPC_URL`.
- The IAM service implements the server side from `zerpto-proto`; this service is
  only a client.

### Files
- This service stores no files and has no object storage. Only the relay
  service talks to the outside world (R2 included), so a feature that needs
  files goes through relay: agree its contract in `contract.proto` first.

### Relay messages (queue job to the relay service)
- A service never sends email/WhatsApp itself. After its transaction commits it
  calls `RelayMessage { channel, recipient,
  template, tenant_id, data }.send(&ctx).await?`, which pushes a job onto the relay
  service's Redis queue (`RELAY_REDIS_URL`, queue `relay`,
  worker class `RelayWorker`).
- `relay/message.rs::RelayMessage` must match the relay service's
  worker args. Treat it as that service's contract and only add optional
  fields. Off unless `RELAY_ENABLED=true`.

### Scheduler
- `scheduler:` in `config/*.yaml` runs registered tasks on a cron schedule in a
  separate process: `cargo loco scheduler`. A task is a struct implementing
  `loco_rs::task::Task`, registered in `App::register_tasks`, runnable by hand
  with `cargo loco task <name> key:value`.
- There is one job so far, `outbox:cleanup` (daily 03:00, deletes outbox rows
  published more than 7 days ago). Add invoicing's own jobs beside it. Run
  exactly one scheduler process, or jobs run twice.

### Release build
- `../.github/workflows/ci.yaml` checks `service/` (format, clippy, tests).
- `../.github/workflows/release-build.yaml` runs for the tag that `tag.yaml` pushes (or when a GitHub release is
  published by hand): it builds `../Dockerfile` (backend and frontend in one image) and
  pushes `ghcr.io/<owner>/invoicing`. The tag must be a version (`v1.2.3`).
- The image builds with `--locked` and `--frozen-lockfile`: keep `Cargo.lock` and
  `../federation/pnpm-lock.yaml` up to date.

### Extension manifest
- `../manifest.yaml` is the only copy of the invoicing extension's manifest. A new `invoicing.*` permission
  goes there and in `../federation/remote/permissions.ts`, never in Rust or in IAM.
- This service serves it at `/manifest.yaml` (`src/http/manifest.rs`). `../scripts/version.py` keeps its version
  in step with `Cargo.toml`.
- `invoicing` is first-party, not core: it is registered in IAM and enabled per company. Nothing registers it yet.

### Extension manifest
- `../manifest.yaml` is the only copy of the invoicing extension's manifest. A new permission goes there, never in Rust or in IAM.
- This service serves it at `/manifest.yaml` (`src/http/manifest.rs`). `../scripts/version.py` keeps its version
  in step with `Cargo.toml`.
- `invoicing` is first-party, not core: it is registered in IAM and enabled per company. Nothing registers it yet.

### Queue jobs (Redis)
- Workers go in `src/workers/`, are registered in `App::connect_workers`, and
  are enqueued with `Worker::perform_later(&ctx, args)`. Args carry IDs, not
  models. Return `Err` to retry; never hand-roll retry loops.
- `config/{development,production}.yaml` use `BackgroundQueue` with
  `queue.kind: Redis` (`REDIS_URL`). Jobs only run in a worker process:
  `cargo loco start --server-and-worker` (or `--worker` separately).
  `config/test.yaml` stays `ForegroundBlocking`.

### gRPC
- Contracts between services live in `contract.proto` (crate `zerpto-proto`, one
  feature per package), not in this repo; see `proto/README.md`. The health
  contract is in `zerpto-core`. Invoicing owns `zerpto.invoicing.v1` and serves
  `CustomerInvoices` and `VendorBills` (`OpenDocuments` is not served yet).
- The owning service changes its package, additive only (never renumber or reuse
  fields; breaking changes go in a new `v2` package). Hand a contract change to
  the `contract.proto` owner.
- Implement servers in `src/grpc/<name>.rs` and register them in
  `src/grpc/server.rs`. Call peers with `zerpto_core::helpers::channel(url)`; the
  URL comes from config, never a literal.
- The server starts from `initializers/grpc.rs` on `GRPC_PORT` (default 5011).

### Events (NATS JetStream)
- Subjects: `zerpto.<service>.<entity>.<event>`. Each service owns the stream
  named after it (`settings.service` upper-cased) covering `zerpto.<service>.>`.
- **Publish** by calling `outbox_events::Model::enqueue(&txn, subject, &event)`
  inside the same DB transaction as the change. Never publish to NATS directly
  from a handler. The relay (`events/relay.rs`) publishes outbox rows, and the
  event id doubles as `Nats-Msg-Id` for de-duplication.
- **Consume** by implementing `events::consumer::EventHandler` and adding a
  `Subscription` in `events/subscriptions.rs`. Delivery is at-least-once, so
  handlers must be idempotent (key on `event.id`). A durable name is
  `<this-service>-<purpose>`.
- The event body (`EventEnvelope.data`) is a contract: add fields, never change
  or remove them.
- Off by default (`EVENTS_ENABLED=false` in development). `docker compose up -d`
  starts Postgres, Redis and NATS for local work.

## Target layout

Mirror the monolith so porting is mechanical:

```
src/
  app.rs            # Hooks impl: routes, workers, tasks, initializers
  bin/main.rs
  lib.rs
  http/             # this service's HTTP API (shared parts: zerpto-core)
    v1/ (v2/, ...)  # one directory per API version:
      controllers/  #   REST handlers: parse, call model, render
      requests/     #   request bodies with validate()
      response/     #   {data, meta} DTOs
  models/           # SeaORM entities (_entities) + domain logic (fat model)
  grpc/             # this service's tonic server and peer clients
  events/           # event subscriptions (outbox/relay: zerpto-core)
  workers/ tasks/ mailers/   # only if the service needs them
migration/          # this service's migrations only
proto/              # README only: contracts live in contract.proto
config/             # development.yaml, test.yaml, production.yaml (env-driven)
tests/
```

Only include a directory when the service uses it.

## Adding invoicing domain code

1. Read the operations and schemas in
   `../../contract.openapi/specs/services/invoicing.yaml`.
2. Confirm with the user which monolith modules to port.
3. Port only the models, migrations, controllers and workers that belong to
   invoicing. Re-number or rewrite migrations so the service owns a clean,
   self-contained history.
4. Replace every cross-module dependency from the monolith (a model join, a
   direct function call) with either a stored ID plus a gRPC call or event, or
   data the caller passes in.
5. Get missing gRPC contracts into `contract.proto` first, then implement server
   and client.
6. Publish invoicing's domain events through the outbox and subscribe to the
   events it needs from peers.
7. Update the `Service dependencies` tables in the README.
8. Write tests next to the code. Do not run them.

## Coding conventions (inherited from the monolith)

### Models and primary keys
- Every table has a single primary key named **`id`**, a **UUIDv7**
  (`uuid::Uuid::now_v7()`). No auto-increment or serial integers, no composite
  keys, and no second public id column (no `pid`).
- Migration: `("id", ColType::PkUuid)`. There is no database default; the app
  generates the id. Foreign keys are `<entity>_id` columns of type `Uuid`.
- Entity: `#[sea_orm(primary_key, auto_increment = false)] pub id: Uuid`.
- Model: generate the id in `ActiveModelBehavior::before_save` when
  `insert && self.id.is_not_set()`, exactly as core's `events/outbox/model.rs` does
  (with its `entity.rs` and migration beside it). Copy that pattern for each new
  model.
- UUIDv7 sorts by creation time; use it for stable ordering and keyset paging
  (`id` as the cursor), with `created_at` as the tiebreaker where it matters.
- **API ids are prefixed**: `<prefix>-<uuid>` (e.g. `inv-0191a3c2-...`), same
  format as the monolith. The database, gRPC and events carry the plain UUID;
  only HTTP bodies, paths and queries use the prefixed form. Encode with
  `ApiIds::new(PREFIX).encode(&model.id)`, decode with `.parse(..)`, or
  `.require(..)` in a handler (wrong prefix or bad uuid -> `404 not_found`).
- `zerpto-core` registers no prefixes: this service defines its own consts. A
  prefix names one kind of record and is never reused for another across all
  services, so check the OpenAPI spec (`contract.openapi`) and the monolith's
  `models/ids.rs` before adding one (the monolith already had to rename `trf` to
  `ctf`). Keep the shared ones (`usr`, `ten`) identical everywhere.
- Prefixes of invoicing's records, as the spec's examples write them: `inv` (AR
  invoice), `invl` (its line), `bil` (vendor bill), `bll` (bill line), `doc`
  (invoice document), `acn` (AP credit note), `acl` (its line), `acr` (its
  refund). The first five match the monolith.

- **Fat model, slim controller.** Domain logic lives on the model. Handlers
  parse, call a model method and render.
- **Use the batteries.** Loco already provides the ORM, queue, scheduler,
  mailer, tasks, storage, cache and test harness. Do not add a crate for
  something Loco already does.
- **Generate, then edit** (`cargo loco generate model|migration|controller|
  worker|task|scheduler|...`). If a generator covers what you need, never
  hand-write it: give the user the exact command, wait for them to run it (you
  never run cargo), then edit the generated files. Hand-write only what no
  generator produces, and wire it completely (`mod` declarations, `app.rs`
  routes, the migrator list): a handler that exists but is not routed will 404.
- **`mod.rs` only declares and re-exports.** It holds `mod` / `pub mod`,
  `pub use` and a `//!` doc comment, nothing else. Give every struct, enum,
  trait, function, const and test its own file.
- DTOs derive TypeScript bindings with `ts-rs`, as in the monolith.
- Follow `.rustfmt.toml` and keep clippy clean (`-D warnings`).
- Use `zerpto-core` for pagination, filters, problem-details errors,
  idempotency keys and the session extractor instead of inventing new ones.

## Reference

- Monolith agent guide: `/Users/fathur/Codes/com.zerpto.api-rs/AGENTS.md`
- Loco skill shipped in this repo (matched to its `loco-rs` version):
  `.claude/skills/loco/`. Start with `SKILL.md`, read `doctrine.md` before
  writing code, and check `api-index.md` before guessing an API name. Recipes
  for models, endpoints, workers, tasks, mailers and tests are in `recipes/`.
- Loco docs: <https://loco.rs/docs/> and <https://loco.rs/AGENTS.md>

## Service dependencies in the README

The README has a `Service dependencies` section with two tables: the services that
depend on this service, and the services this service depends on. Whoever builds or
changes this service fills them and keeps them current in the same change: add, change
or remove a row whenever a call to or from another service (gRPC, event, queue job,
external API) appears, with an honest status (Wired, Stub, Not built). Replace the
`_TBD_` rows once the content is known; if it is not known, leave the placeholder
instead of guessing.

## Before you call a change done

Do not run these yourself (rule 1). Tell the user to run:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```
