use super::*;

impl Storage {
    pub fn count_services(&self) -> Result<i64> {
        self.count_table("service_snapshots", "present = 1")
    }

    pub fn count_startup(&self) -> Result<i64> {
        self.count_table("startup_entries", "present = 1")
    }

    pub fn count_tasks(&self) -> Result<i64> {
        self.count_table("scheduled_task_snapshots", "present = 1")
    }

    pub fn count_drivers(&self) -> Result<i64> {
        self.count_table("driver_observations", "present = 1")
    }

    pub fn count_new_entities(&self) -> Result<(i64, i64, i64, i64)> {
        let conn = self.conn.lock();
        let services = count_where(&conn, "service_snapshots", "present = 1 AND is_new = 1")?;
        let startup = count_where(&conn, "startup_entries", "present = 1 AND is_new = 1")?;
        let tasks = count_where(
            &conn,
            "scheduled_task_snapshots",
            "present = 1 AND is_new = 1",
        )?;
        let drivers = count_where(&conn, "driver_observations", "present = 1 AND is_new = 1")?;
        Ok((services, startup, tasks, drivers))
    }

    fn count_table(&self, table: &str, condition: &str) -> Result<i64> {
        let conn = self.conn.lock();
        count_where(&conn, table, condition)
    }
}

fn count_where(conn: &Connection, table: &str, condition: &str) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE {condition}");
    conn.query_row(&sql, [], |row| row.get(0)).map_err(db_error)
}
