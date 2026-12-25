# Deployment & Rollback Guide — 17 Bugs

## 1. Local Release Targets
1. **Local Binary (`bugs17`):** `cargo build --release` → `~/.local/bin/bugs17` via atomic symlink.
2. **Local Workbench Server:** Loopback daemon bound strictly to `127.0.0.1:7170`.
3. **Optional Local Docker:** Single self-contained offline container image with mounted `.17bugs/` volume.

## 2. Release Manifest Gate
No release can be staged without:
- Valid `proof_run_id` (`exit_code == 0`)
- Valid `council_run_id` (`overall_verdict == APPROVED`)
- SHA-256 checksums for the built binary, Python lockfile, and `Modelfile.17bugs`

## 3. Atomic Deploy & Instant Rollback
```text
.17bugs/releases/
  ├── rel_<prev_hash>/
  ├── rel_<curr_hash>/
  └── current -> rel_<curr_hash>   # Atomic symlink swap
```
- **Rollback:** `bugs17 rollback` switches `current` back to `rel_<prev_hash>` and re-runs `GET /api/v1/health`.
- **Backup:** `bugs17 backup` writes a timestamped SHA-256 archive of `ledger.db`, `logs/`, and `adapters/`.
- **Restore:** `bugs17 restore <archive>` verifies archive checksum before restoring.
