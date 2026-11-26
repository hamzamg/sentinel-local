use sentinel_core::Result;
use sentinel_core::model::AppSettings;
use sentinel_core::time::{now_utc, to_db_time};

use crate::{Storage, db_error, json_string, json_value};

const SETTINGS_KEY: &str = "app.settings";

impl Storage {
    pub fn get_settings(&self) -> Result<AppSettings> {
        let conn = self.conn.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT value FROM application_settings WHERE key = ?1",
                [SETTINGS_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        drop(conn);
        match value {
            Some(json) => Ok(json_value::<AppSettings>(&json)
                .unwrap_or_default()
                .validated()),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings, actor: &str) -> Result<AppSettings> {
        let settings = settings.clone().validated();
        let json = json_string(&settings)?;
        let now = to_db_time(now_utc());
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO application_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
            rusqlite::params![SETTINGS_KEY, json, now],
        )
        .map_err(db_error)?;
        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, ?2, 'settings.update', ?3)",
            rusqlite::params![now, actor, "application settings updated"],
        )
        .map_err(db_error)?;
        Ok(settings)
    }

    pub fn get_setting_raw(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT value FROM application_settings WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_error)
    }

    pub fn set_setting_raw(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO application_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
            rusqlite::params![key, value, to_db_time(now_utc())],
        )
        .map_err(db_error)?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_detection_rule(
        &self,
        id: &str,
        name: &str,
        version: i64,
        severity: &str,
        data_sources_json: &str,
        content_hash: &str,
        enabled: bool,
    ) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO detection_rules
                (id, name, version, severity, data_sources_json, content_hash, enabled, loaded_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                name=excluded.name, version=excluded.version, severity=excluded.severity,
                data_sources_json=excluded.data_sources_json, content_hash=excluded.content_hash,
                enabled=excluded.enabled, loaded_at=excluded.loaded_at",
            rusqlite::params![
                id,
                name,
                version,
                severity,
                data_sources_json,
                content_hash,
                i64::from(enabled),
                to_db_time(now_utc())
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }
}

trait OptionalRow<T> {
    fn optional(self) -> std::result::Result<Option<T>, rusqlite::Error>;
}

impl<T> OptionalRow<T> for std::result::Result<T, rusqlite::Error> {
    fn optional(self) -> std::result::Result<Option<T>, rusqlite::Error> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }
}
