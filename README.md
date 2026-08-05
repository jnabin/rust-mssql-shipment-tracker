# Shipment Tracker — Rust + SQL Server demo

![Demo: add a shipment, kill the database, watch it recover](shipment-tracker-demo.gif)

A small Axum REST API that stores freight shipments in Microsoft SQL Server.
It demonstrates a production-style MSSQL integration in Rust:

- **Tiberius** — the standard MSSQL (TDS) driver for Rust
- **bb8** connection pooling on top (Tiberius has no built-in pool)
- Database code isolated in one small module ([src/db.rs](src/db.rs))
- Clean error mapping ([src/error.rs](src/error.rs)): if the database goes down,
  the API returns a JSON `503` instead of crashing, and recovers automatically
  when the database comes back — no app restart needed.

## Run it

1. Start SQL Server (Docker):

```bash
docker run -d --name mssql-demo -e ACCEPT_EULA=Y -e MSSQL_SA_PASSWORD=DemoPass123! -p 14333:1433 mcr.microsoft.com/mssql/server:2022-latest
```

2. Run the app (it creates the `freight` database and `shipments` table itself):

```bash
cargo run
```

3. Try it:

```bash
curl http://localhost:8080/health
curl -X POST http://localhost:8080/shipments -H "Content-Type: application/json" -d "{\"reference\":\"SHP-1001\",\"origin\":\"Dhaka\",\"destination\":\"Rotterdam\"}"
curl http://localhost:8080/shipments
curl -X PATCH http://localhost:8080/shipments/1/status -H "Content-Type: application/json" -d "{\"status\":\"in_transit\"}"
```

## Resilience demo

```bash
docker stop mssql-demo
curl http://localhost:8080/shipments   # clean JSON 503, app stays up
docker start mssql-demo
curl http://localhost:8080/shipments   # works again, no app restart
```

## Endpoints

| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | Runs `SELECT 1` through the pool |
| GET | `/shipments` | List all shipments |
| POST | `/shipments` | Create (`reference`, `origin`, `destination`) |
| GET | `/shipments/{id}` | Get one |
| PATCH | `/shipments/{id}/status` | Update status (`created`, `in_transit`, `delivered`, `delayed`) |

## Connection notes

Connection settings live in `build_pool()` in [src/db.rs](src/db.rs): host `localhost`,
port `14333` (mapped from the container's 1433), SQL auth, `trust_cert()` for the
container's self-signed TLS certificate. In production these would come from
environment variables.
