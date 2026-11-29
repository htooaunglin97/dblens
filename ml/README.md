# `ml/` — telemetry & anomaly detection (not initialized)

This directory is reserved for the Python workspace described in
[PRD Step 9](../docs/PRD.md#step-9--telemetry--ml-week-14-11-h).

Planned layout:

```text
ml/
├── pyproject.toml
├── src/pglens_ml/
│   ├── telemetry.py      # load sanitized CSV/JSONL exports
│   ├── baseline.py       # rolling median + MAD
│   ├── model.py          # Isolation Forest (optional)
│   └── evaluate.py       # chronological split, precision@k
├── tests/
└── README.md
```

Ground rules:

- Input is **sanitized telemetry only** — no passwords, literal values, or
  result rows.
- Evaluation uses a chronological train/test split grouped by query
  fingerprint.
- A labeled fault-injection harness (drop index, lower `work_mem`, hold a lock)
  provides ground truth; an unsupervised model alone is not evidence.
- The MAD baseline ships even if the Isolation Forest is cut.

No Python code is committed yet; adding it is a separate feature slice.
