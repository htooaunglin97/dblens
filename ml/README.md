# `ml/` (not initialized)

Reserved for the Python workspace described in
[PRD Step 9](../docs/PRD.md#step-9-telemetry-and-ml-week-14-about-11-h).

Planned layout:

```text
ml/
├── pyproject.toml
├── src/pglens_ml/
│   ├── telemetry.py      # load sanitized CSV/JSONL exports
│   ├── baseline.py       # rolling median and MAD
│   ├── model.py          # Isolation Forest (optional)
│   └── evaluate.py       # chronological split, precision@k
├── tests/
└── README.md
```

Rules for this workspace:

- Input is sanitized telemetry only. No passwords, literal values, or result
  rows.
- Evaluation uses a chronological train/test split, grouped by query
  fingerprint.
- Ground truth comes from the fault-injection harness: drop an index, lower
  `work_mem`, hold a lock. An unsupervised model without labels is not evidence.
- The MAD baseline ships even if the Isolation Forest is cut.

No Python code is committed yet. Adding it is a separate feature slice.
