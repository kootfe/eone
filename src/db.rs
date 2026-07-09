use std::path::Path;

use rusqlite::Connection;
use rusqlite::Result;


pub fn open_db(path: &Path) -> Result<Connection>{
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "forgein_keys", true)?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS brands (
            id   INTEGER PRIMARY KEY,
            name TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS models (
            id       INTEGER NOT NULL,
            brand_id INTEGER NOT NULL,
            name     TEXT NOT NULL,
            PRIMARY KEY (id, brand_id),
            FOREIGN KEY (brand_id) REFERENCES brands(id)
        );
        CREATE TABLE IF NOT EXISTS orgs (
            id   INTEGER PRIMARY KEY,
            name TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS projects (
            id   INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            pos  TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS devices (
            id         INTEGER PRIMARY KEY,
            ty         TEXT NOT NULL,
            brand_id   INTEGER NOT NULL,
            model_id   INTEGER NOT NULL,
            project_id INTEGER NOT NULL,
            serial     TEXT NOT NULL,
            asset_no   TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS device_events (
            id            INTEGER PRIMARY KEY AUTOINCREMENT,
            device_id     INTEGER NOT NULL,
            time          TEXT NOT NULL,
            kind          TEXT NOT NULL,
            from_status   TEXT,
            to_status     TEXT,
            from_label    TEXT,
            to_label      TEXT,
            FOREIGN KEY (device_id) REFERENCES devices(id)
        );
        "
    )?;
    Ok(conn)
}
