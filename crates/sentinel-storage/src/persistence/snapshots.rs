use super::*;

impl Storage {
    pub fn save_latest_snapshot<T: serde::Serialize>(&self, kind: &str, value: &T) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO latest_snapshots (kind, payload, collected_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(kind) DO UPDATE SET payload=excluded.payload, collected_at=excluded.collected_at",
            params![
                kind,
                json_string(value)?,
                to_db_time(now_utc())
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn get_latest_snapshot<T: serde::de::DeserializeOwned>(
        &self,
        kind: &str,
    ) -> Result<Option<T>> {
        let conn = self.conn.lock();
        let payload: Option<String> = conn
            .query_row(
                "SELECT payload FROM latest_snapshots WHERE kind = ?1",
                [kind],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        match payload {
            Some(json) => Ok(Some(json_value(&json)?)),
            None => Ok(None),
        }
    }

    pub fn snapshot_collected_at(&self, kind: &str) -> Result<Option<DateTime<Utc>>> {
        let conn = self.conn.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT collected_at FROM latest_snapshots WHERE kind = ?1",
                [kind],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        Ok(value.as_deref().and_then(parse_db_time))
    }
}
