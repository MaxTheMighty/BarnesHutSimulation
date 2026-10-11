use crate::body::*;
use rusqlite::{Connection, Name};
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
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;

        // One giant insert? or multiple inserts?
        // Benchmark!
        let mut statement = format!("INSERT INTO {} (iteration, body_id, pos_x, pos_y, acceleration_x, acceleration_y, velocity_x, velocity_y, force_x, force_y, mass) ",TABLE_NAME);
        statement.push_str("VALUES ");

        dbg!(&statement);

        for (index, body) in bodies.iter().enumerate() {
            statement.push_str(&format!(
                "({}, {}, {}, {}, {} ,{}, {}, {}, {}, {}, {}), ",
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
            ));
        }
        statement.push_str(";");

        let execute_result = tx.execute(&statement, ());
        return execute_result.map_err(|e| e.to_string());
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
