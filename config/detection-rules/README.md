# Detection rule files

One rule per TOML file. The schema is documented in `docs/DETECTION-RULES.md`.

Safety constraints enforced by the loader:

- No code execution; TOML is parsed into a fixed schema.
- IDs must be unique.
- Severity and confidence must use the documented values.
- `base_score` is 0–100.
- Correlation windows are bounded to 24 hours.
- Unknown data sources are rejected.
- Only `group_by = "entity_key"` is supported.

Rules are explanatory. A hit means "these conditions were observed", not "the host is compromised".
