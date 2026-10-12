use crate::body::*;
use rusqlite::{params, Connection, Name};
use std::path::Path;

pub struct DatabaseHandler {
    table_opened: bool,
    connection: Connection,
}

const TABLE_NAME: &'static str = "SIMULATION";
const CREATE_TABLE_QUERY: &'static str = "
    CREATE TABLE SIMULATION (
        iteration INTEGER,
        body_id INTEGER,
        pos_x REAL,
        pos_y REAL,
        acceleration_x REAL,
        acceleration_y REAL,
        velocity_x REAL,
        velocity_y REAL,
        force_x REAL,
        force_y REAL,
        mass REAL
    );
";

impl DatabaseHandler {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, String> {
        let db = Connection::open(path).map_err(|e| e.to_string())?;
        return Ok(Self {
            table_opened: true,
            connection: db,
        });
    }

    pub fn table_exists(&self) -> bool {
        if self
            .connection
            .table_exists(None, TABLE_NAME)
            .unwrap_or(false)
        {
            return true;
        } else {
            return false;
        }
    }

    pub fn create_table_if_doesnt_exist(&self) -> Result<bool, String> {
        if self.table_exists() {
            log::info!("Table already exists, not creating");
            return Ok(false);
        }

        let execution_result = self.connection.execute(CREATE_TABLE_QUERY, ());
        match execution_result {
            Ok(_count) => {}
            Err(e) => return Err(e.to_string()),
        }
        return Ok(true);
    }

    pub fn write_bodies_to_table(
        &mut self,
        bodies: &Vec<Body>,
        iteration_num: i32,
    ) -> Result<usize, String> {
        let mut insert_str = format!("INSERT INTO {} (iteration, body_id, pos_x, pos_y, acceleration_x, acceleration_y, velocity_x, velocity_y, force_x, force_y, mass) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",TABLE_NAME);
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        // Try prepare_cached
        let mut statement = tx.prepare(&insert_str).map_err(|e| e.to_string())?;
        let mut inserted = 0;
        // Try using PRAGMA options:

        let using_pragma: bool = false;
        if using_pragma {
            let setup_execute_result = tx
                .execute_batch(
                    "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA cache_size = -64000; -- Uses roughly 64MB of cache RAM
         PRAGMA locking_mode = EXCLUSIVE;", // Prevents concurrent locks for maximum speed
                )
                .map_err(|e| e.to_string());
        }
        // We use this instead of enumerate to avoid casting everytime;
        let mut index: i32 = 0;
        for body in bodies {
            // if index % BODY_PER_TRANSACTION_COUNT == 0 {
            //     // Remove the last comma and replace it with ;
            //     statement.push(';');
            //     let execute_result = tx.execute(&statement, ());
            //     match execute_result {
            //         Err(e) => log::warn!("Error when executing insert {}", e),
            //         Ok(n) => inserted += n,
            //     }
            // } else {
            //     statement.push(',');
            // }
            let execute_result = statement
                .execute(params![
                    iteration_num,
                    index,
                    body.pos.x,
                    body.pos.y,
                    body.acceleration.x,
                    body.acceleration.y,
                    body.velocity.x,
                    body.velocity.y,
                    body.force.x,
                    body.force.y,
                    body.mass
                ])
                .map_err(|e| e.to_string())?;

            inserted += execute_result;
            index += 1;
        }
        drop(statement);
        // Try commiting every N inserts
        tx.commit().map_err(|e| e.to_string())?;
        return Ok(inserted);
    }

    pub fn empty_table(&mut self) -> Result<bool, String> {
        if !self.table_exists() {
            return Ok(false);
        }

        let sql = format!("DELETE FROM {}", TABLE_NAME);
        self.connection
            .execute(&sql, ())
            .map_err(|e| e.to_string())?;

        return Ok(true);
    }
}
