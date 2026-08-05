# Demo video script (~2–3 minutes)

Two terminals side by side: **left** = app, **right** = commands.
Have this file open on a second screen, not in the recording.

## 1. Setup shot (~20s)

Right terminal:

```
docker ps
```

Say: "SQL Server 2022 running in Docker. Now I start the Rust app."

Left terminal:

```
cargo run
```

Point at the log lines: it connects through a bb8 connection pool using Tiberius,
and creates the database and table itself if they are missing.

## 2. CRUD (~40s)

Right terminal:

```
curl http://localhost:8080/health
curl -X POST http://localhost:8080/shipments -H "Content-Type: application/json" -d "{\"reference\":\"SHP-1001\",\"origin\":\"Dhaka\",\"destination\":\"Rotterdam\"}"
curl -X POST http://localhost:8080/shipments -H "Content-Type: application/json" -d "{\"reference\":\"SHP-1002\",\"origin\":\"Chattogram\",\"destination\":\"Singapore\"}"
curl http://localhost:8080/shipments
curl -X PATCH http://localhost:8080/shipments/1/status -H "Content-Type: application/json" -d "{\"status\":\"in_transit\"}"
```

Proof it is really in SQL Server:

```
sqlcmd -S localhost,14333 -U sa -P DemoPass123! -Q "SELECT id, reference, status FROM freight.dbo.shipments"
```

## 3. The reliability moment (~40s)

Say: "The job post asked for reliable communication. So let me kill the database."

```
docker stop mssql-demo
curl http://localhost:8080/shipments
```

Point out: the app did not crash. It returned a clean JSON 503 and logged the failure.

```
docker start mssql-demo
curl http://localhost:8080/shipments
```

(If the first curl after restart still shows 503, SQL Server is still booting —
run it again after a few seconds.)

Point out: same request now succeeds. The app was never restarted — the pool
re-established connections by itself.

## 4. Code close-up (~30s)

Open `src/db.rs`: "All database code in one module — pool setup, schema bootstrap,
queries with proper parameters."

Open `src/error.rs`: "And one place that decides what the client sees when the
database misbehaves."

End.
