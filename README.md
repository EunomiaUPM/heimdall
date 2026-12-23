# heimdall

> The authority of an EUNOMIA data space: it decides who gets in, and issues and revokes its credentials.

- **Issues credentials** to the agents of the participants, over GNAP and OpenID4VCI 1.0: registration numbers,
  membership of the data space and Gaia-X labels. Which ones, its [role](config/README.md#roles) says.
- **Asks for others first**, over OpenID4VP 1.0, or takes the client certificate. An operator can decide instead.
- **Publishes** the status lists, where its credentials are revoked or suspended, and the participants whose
  membership is in force.
- **Has a console**, at `/admin/`, for requests, issued credentials, participants, events and settings.

It signs with the keys of its own wallet, a [fafnir](https://github.com/EunomiaUPM/fafnir-wallet).

## Running it

```bash
docker compose -f deployment/docker-compose.yaml up -d
```

It builds the image the first time. It starts heimdall, its Postgres and its wallet; the console is at
<http://localhost:1500/admin/>, and the other containers reach heimdall at `host.docker.internal:1500`.

- **Another role:** `HEIMDALL_ROLE=LegalAuthority docker compose -f deployment/docker-compose.yaml up -d`.
- **A published image:** `HEIMDALL_IMAGE=<image>`, in the same way.
- **Its key and certificate** are the examples of `vault/secrets`, which are public. For your own, put them there
  without `.example`; they are not committed.
- **Its volumes go together:** the identity is in all of them. Back them up, and delete them, at the same time.

**Configuration:** every option, SQLite, HashiCorp Vault, Keycloak and production are in
[config/README.md](config/README.md).

## Security

**As it comes, the console has no login:** whoever reaches port 1500 is root. It is for a trusted network; for anything
else, put [Keycloak and a proxy](config/README.md#production) in front. The protocols (`gate`, `issuer`, `verifier`)
authenticate their own calls.

## Developing

With Rust, Node 20 and Docker:

```bash
scripts/run/run-dev.sh
```

It starts the wallet in Docker and heimdall from its code at `127.0.0.1:1500`, with SQLite in `./data`. With `--react`,
also the console with hot reload at <http://localhost:5176/admin/>. By hand:

```bash
docker compose -f deployment/docker-compose.dev.yaml up -d
cargo run -- setup --env-file config/heimdall.dev.yaml
cargo run -- start --env-file config/heimdall.dev.yaml
```

To serve the console from heimdall itself, build it first with `scripts/run/compile.sh`. To start from zero, delete
`./data` and the volumes of the wallet (`docker compose -f deployment/docker-compose.dev.yaml down -v`) together.

## Tests

```bash
cargo test
```

They start heimdall itself with its wallet, and a participant with its own, each test on its own SQLite, in
[tests/e2e](tests/e2e). The wallets are the debug build of `../fafnir-wallet` (`cargo build` there first), or the binary
in `FAFNIR_BIN`. On Postgres, `E2E_POSTGRES=postgres://user:password@host:port`: each test makes its database there, so
not on one that you use.

## API

The OpenAPI document is [static/specs/openapi/openapi.json](static/specs/openapi/openapi.json), and heimdall shows it at
`/api/v1/docs/openapi`.

| Path | For | What it is |
|---|---|---|
| `/.well-known/…` | Anyone | Its DID document, the metadata of the issuer and, in `participants`, who is in the data space |
| `/api/v1/gate` | Agents | GNAP: asking for credentials |
| `/api/v1/issuer`, `/api/v1/verifier` | Wallets | OpenID4VCI and OpenID4VP |
| `/api/v1/gaia/compliance` | Wallets | A Gaia-X label by plain POST, if [it is on](config/README.md#every-option) |
| `/api/v1/status-lists` | Anyone | The status of what it issued |
| `/api/v1/approver`, `issued`, `minions`, `wallet`, `keystore`, `events`, `me` | The console | Behind the login |

Also `/health`, `/liveness` and `/readiness`.

## Code

| Folder | What it holds |
|---|---|
| `src/setup` | The start, with `ymir-boot`, and how the authority is put together |
| `src/config` | Its config: what every agent has, its role, and the sections that change while it runs |
| `src/http` | One router per module, and every path in `routes.rs` |
| `src/modules` | What it does, one trait per capability; what several share, in `shared` |
| `src/services` | What the modules use: repositories, GNAP, the credentials to issue, events |
| `src/data` | Its own table, the status of each credential. The others come from ymir |
| `react` | The console |

The protocols, the stored models and the shared modules come from [ymir](https://github.com/EunomiaUPM/ymir).

## Limits

- Only JWT credentials (`jwt_vc_json`), and one per request.

## License

GPL-3.0-or-later.
