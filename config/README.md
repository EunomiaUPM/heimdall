# Configuring heimdall

| File | For | Database | Where it answers |
|---|---|---|---|
| [heimdall.yaml](heimdall.yaml) | The image, and [docker-compose.yaml](../deployment/docker-compose.yaml) | Postgres | `host.docker.internal` |
| [heimdall.dev.yaml](heimdall.dev.yaml) | Running it from its code, with [docker-compose.dev.yaml](../deployment/docker-compose.dev.yaml) | SQLite | `127.0.0.1` |

Both work as they are; this is how to change them.

## Where each value comes from

Three layers, each over the one before:

1. The defaults, in [src/config](../src/config).
2. The YAML given with `--env-file`. What it leaves out keeps its default.
3. The variables `EUNOMIA_HEIMDALL__…`, with `__` between levels: `EUNOMIA_HEIMDALL__DB__PATH` is `db.path`.

Both commands, `setup` and `start`, have to get the same config. They log the result when they begin, and root sees
it in `GET /api/v1/keystore/config`.

**With variables**, for a few values. One that names an option that does not exist stops heimdall, so a typo is seen:

```yaml
environment:
  EUNOMIA_HEIMDALL__ROLE: LegalAuthority
```

**With another YAML**, for many. It replaces the one of the image: what it leaves out takes the default of the tables
below, not the value of the image. An option that does not exist is ignored here, without a warning.

```yaml
volumes:
  - ./my-heimdall.yaml:/app/config/heimdall.yaml:ro
```

## Roles

`role` says which credentials it issues, and with that, what it asks for:

| `role` | It issues | It asks to present, unless `requested_vcs` says |
|---|---|---|
| `EcoAuthority` (default) | Everything below | What `ClearingHouse` asks |
| `LegalAuthority` | Registration numbers: VAT, LEI, EORI, EUID, tax, local and company | Nothing |
| `DataSpaceAuthority` | Membership of the data space | Nothing |
| `ClearingHouse` | Gaia-X labels and compliance | `gx:LegalPerson`, `gx:Issuer` and any registration number |

## Every option

| Option | Default | What it is |
|---|---|---|
| `role` | `EcoAuthority` | See [Roles](#roles) |
| `gaia_compliance` | `open` | Who may use `POST /gaia/compliance`, if the role issues labels: `off`, `participants` (those heimdall knows) or `open`. The DID document announces it, as it was when the wallet registered the DID |
| `address.http.protocol`, `host`, `port` | `http`, `localhost`, `1500` | The public address: it goes into the credentials, the offers and the DID document |
| `address.http.internal_port` | | The port to listen on, when it is not `port` |
| `address.version` | `v1` | The API is under `/api/<version>` |
| `did.type` | `Jwk` | `Jwk`, or `Web` with `did.domain`, `did.port` and `did.path` |
| `wallet.api.http.protocol`, `host`, `port` | `http`, `localhost`, `7001` | Its wallet, a [fafnir](https://github.com/EunomiaUPM/fafnir-wallet) only for it |
| `db.engine` | `postgres` | `postgres` or `sqlite` |
| `db.host`, `db.port`, `db.name` | `localhost`, `5432`, `postgres` | Postgres: the server and the database |
| `db.path` | | SQLite: the file, created if it is missing. Its folder has to exist |
| `vault.backend` | `file` | `file` or `hashicorp` |
| `vault.dir` | `/app/vault/store` | `file`: the folder of the secrets |
| `vault.mount` | | `hashicorp`: the KV v2 mount; `setup` creates it if it is missing |
| `vault.seed_dir` | `/app/vault` | Where `setup` reads the [secrets](#secrets) to put in the vault |
| `oauth.provider` | `static` | Who the users of the console are: `static`, all of them root, or `keycloak`. See [Production](#production) |
| `connection.is_prod` | `false` | Refuses what is only for development. Heimdall serves HTTPS itself unless `has_proxy` |
| `connection.has_proxy` | `false` | Another server puts the HTTPS in front |
| `request_passing` | `ByReference` | How a presentation request reaches the wallet: signed, or `ByValue`, whole in the URI and unsigned |
| `openapi_path` | `./static/specs/openapi/openapi.json` | The document that `/api/v1/docs/openapi` shows |
| `host_aliases` | none; the two YAMLs have theirs | Hosts heimdall calls by another name. See [Host aliases](#host-aliases) |
| `events` | stored, not sent | Where the events go besides its database: OpenTelemetry, the log or another bus |

## The sections that change while it runs

Root edits them in the console, or with `PUT /api/v1/keystore/live/<section>`. Once edited, what was saved wins over
the file; `start --overwrite-config` goes back to the file.

| Option | Default | What it is |
|---|---|---|
| `cert.is_cert_allowed` | `false` | A client certificate is enough to ask for credentials, without presenting others |
| `cert.auto_approve_cert` | `false` | It gets them at once. Without it, an operator decides |
| `cert.mode` | `light` | `strict` only accepts a qualified certificate of an organisation, up to a trust anchor. `light` takes any, and says why it is not trusted |
| `cert.revocation_unknown` | `refuse` | In `strict`, when the revocation cannot be checked: `refuse` or `accept` |
| `requested_vcs.vcs_requested` | by role | What has to be presented. Each entry: a type, `[A, B]` for any one, or `one_of: [[A, B], C]` for options |
| `clearing_house.label_level` | `SC` | What the labels say, with `engine_version`, `rules_version` and `validated_criteria`. Only for the roles that issue them |
| `trust_list.enabled` | `true` | Takes the trust anchors from the EU trusted lists, with `lotl_url`, `countries` (`[ES]`), `providers` and `service_types` (`[CA/QC]`) |

## Secrets

`setup` copies them from `seed_dir` into the vault, and `start` reads them from there. It writes only those that are
missing; `setup --overwrite-secrets` writes them all again. Without a file, it takes the one with `.example`.

| File | What it is |
|---|---|
| `secrets/private_key.pem`, `secrets/public_key.pem` | The key of its identity, PKCS#8: it signs every credential |
| `secrets/cert.pem` | The certificate of that key |
| `secrets/db.json` | `{"user": …, "password": …}`, only for Postgres |
| `config/tls-fullchain.pem`, `config/tls-key.pem` | Only to serve HTTPS itself, with `is_prod` and without `has_proxy` |

**The examples of the repository are public:** whoever has them can sign as that heimdall. Use your own for anything
that is not a test.

## Host aliases

An agent on the same machine says it is at `127.0.0.1` if it runs from its code, and at `host.docker.internal` if it runs
in Docker. The aliases let heimdall call both, wherever it runs:

| File | Calls to | Go to |
|---|---|---|
| `heimdall.yaml` | `127.0.0.1`, `localhost` | `host.docker.internal` |
| `heimdall.dev.yaml` | `host.docker.internal` | `127.0.0.1` |

They only change where heimdall connects: what it signs and publishes keeps the name of `address`. So an agent always has
to know heimdall by that name, because it signs the URL it calls and heimdall checks it against its own.

For other hosts, the variable replaces the whole list, and `'{}'` leaves none:

```yaml
environment:
  EUNOMIA_HEIMDALL__HOST_ALIASES: '{"127.0.0.1": "host.docker.internal", "agent.test": "agent"}'
```

On Linux, `host.docker.internal` also needs `extra_hosts: ["host.docker.internal:host-gateway"]`.

## HashiCorp Vault

With `file` the private key is in clear in its volume. To keep it in a HashiCorp Vault:

```yaml
environment:
  EUNOMIA_HEIMDALL__VAULT__BACKEND: hashicorp
  EUNOMIA_HEIMDALL__VAULT__MOUNT: heimdall
  VAULT_ADDR: http://vault:8200
  VAULT_TOKEN: ...
```

The connection uses HashiCorp's own variables (`VAULT_CACERT` for its TLS). The token needs to list and create mounts
for `setup`, and to read, write and delete in the mount.

## Production

The whole deployment, with its Vault, its Keycloak and its proxy, is in
[eunomia-deployment](https://github.com/EunomiaUPM/eunomia-deployment). What heimdall needs for it:

```yaml
address: { http: { protocol: https, host: heimdall.example.org, port: null, internal_port: 1500 } }
did: { type: Web, domain: heimdall.example.org }
connection: { is_prod: true, has_proxy: true }
oauth: { provider: keycloak }
vault: { backend: hashicorp, mount: heimdall }
```

- **The users.** An authenticating proxy (oauth2-proxy) goes in front of heimdall and forwards the token of the user in
  `x-eunomia-user-token` (`oauth.user_header` changes the name). Heimdall takes the user and the role from it. By default it trusts
  the proxy, so nothing else may reach its port; with `oauth.strict: true` and `oauth.issuer`, the URL of the realm, it
  checks the token itself.
- **What the proxy has to let through without a session**, because the agents and the wallets use it:
  `/.well-known/`, `/api/v1/gate/`, `/api/v1/issuer/`, `/api/v1/verifier/`, `/api/v1/status-lists/` and, if it is on,
  `/api/v1/gaia/`.
- **Everything else needs a user.** Without `oauth`, every request acts as root: never publish it like that.

## Logs and telemetry

They are plain variables, without the prefix:

| Variable | What it does |
|---|---|
| `RUST_LOG` | Level, `info` by default: `debug`, `info,heimdall=debug` |
| `LOG_FORMAT=json` | Logs in JSON |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | Sends traces, metrics and logs to an OpenTelemetry collector, over gRPC |
| `DSP_CRAWL_INTERVAL_SECS` | Seconds between visits to the participants, to list where they speak DSP, `300` by default |

## Adding a new section

In [src/config](../src/config): a struct with `#[serde(default)]` and its `Default`, a field in `CoreConfig`, and its
value in `CoreConfig::default()`. The YAML and the variables read it without anything else. If ymir already has the
section, implement its trait (`impl XConfigTrait for CoreConfig`) instead of writing another struct. If it can change
while heimdall runs, wrap it in `Live` and add it in `HeimdallBoot::sections`. Then add it to the tables above.
