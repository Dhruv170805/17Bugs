# Monitoring, Telemetry & Runbooks — 17 Bugs

## 1. Structured Local Telemetry
All events append to `.17bugs/logs/monitor.jsonl` with:
`timestamp`, `level` (`info|warn|error`), `source`, `message`, `metric_ms`, `ram_mb`, `artifact_hash`.

## 2. Health Check (`GET /api/v1/health`)
Reports:
- Rust core status & uptime
- SQLite WAL integrity (`quick_check`)
- Python bridge reachability
- Ollama local status & loaded model
- Current RAM usage vs `12.5 GB` soft ceiling
- Total verified traces & active adapter ID

## 3. Alert Thresholds & Incident Runbooks

| Signal | Threshold | Severity | Runbook Action |
| :--- | :--- | :--- | :--- |
| RAM headroom drops low | `> 13.0 GB` used | `WARN` | Unload idle Ollama model before starting proof/training |
| Repeated proof failures | `3` consecutive repair fails | `ERROR` | Stop loop, restore snapshot, inspect `stderr` tail |
| Malformed JSONL line | `>= 1` parse skip | `WARN` | Run `bugs17 ledger verify` to inspect/quarantine |
| Adapter regression | `eval < baseline` | `INFO` | Auto-rejected; keep baseline active |
| Health check fails after deploy | Non-200 on `/health` | `CRITICAL` | Execute `bugs17 rollback` immediately |
