# Pune flat tracker (phase 1)

MahaRERA project data for Pune: projects, buildings and apartment inventory (total vs booked).
Rust ingester -> Postgres (Aiven) + raw payloads in MinIO -> Spring Boot read API -> UI (next).

Phase 1 holds **no buyer or seller names and no per-flat sales**. MahaRERA project pages do not
carry them; per-flat transactions would come from registered deeds (IGR) in a later phase.

## Status
| Part | State |
|---|---|
| `db/schema.sql` | Run against a real local Postgres 16 |
| `ingester` | 5 unit tests pass; loaded the sample files into Postgres twice (idempotent); bad data rejected. The MinIO upload is only unit-tested (SigV4 key vector), not run against a live MinIO |
| `api` (Spring Boot) | **Not compiled or run** (no Maven Central access where it was written). Its SQL was run by hand in psql |
| MahaRERA page parser | **Not written.** The ingester reads normalized JSON (`ingester/src/model.rs`); a parser has to be written against real saved pages |
| UI | Not started |

## Run it
1. Aiven: create a free Postgres service, then `psql "<service URI>" -f db/schema.sql`.
2. `docker compose up -d` (MinIO on :9000, console :9001, bucket `flat-raw`).
3. Ingest the synthetic samples:
   ```
   export DATABASE_URL="postgres://USER:PASS@HOST:PORT/defaultdb"
   export MINIO_ENDPOINT=http://localhost:9000 MINIO_ACCESS_KEY=minioadmin MINIO_SECRET_KEY=minioadmin MINIO_BUCKET=flat-raw
   cd ingester && cargo run -- samples          # add --no-minio to skip MinIO
   ```
   Aiven requires TLS, and the ingester currently connects with `NoTls`. Before using Aiven, add
   `tokio-postgres-rustls` (or `postgres-native-tls`) and swap `NoTls`; until then test locally.
4. API: `cd api && DATABASE_JDBC_URL='jdbc:postgresql://HOST:PORT/defaultdb?sslmode=require' DATABASE_USER=... DATABASE_PASSWORD=... mvn spring-boot:run`

## API
- `GET /api/areas`
- `GET /api/projects?area=Baner&developer=&status=UNDER_CONSTRUCTION&page=0&size=20`
- `GET /api/projects/{reraNumber}` (project, buildings, inventory)

The sample files are **synthetic** (names start with SYNTHETIC, URLs use example.invalid).
