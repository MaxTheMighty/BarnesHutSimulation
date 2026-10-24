use crate::body::*;

use glam::Vec2;
use rusqlite::{params, Connection, Name};
use std::path::Path;

#[derive(Clone, Copy)]
pub struct Config {
    pub name: &'static str,
    pub synchronous: &'static str,
    pub journal_mode: &'static str,
    pub locking_mode: &'static str,
    pub cache_size: i64, // in KiB
}

impl Default for Config {
    fn default() -> Self {
        return Self {
            name: "DEFAULT",
            synchronous: "OFF",
            journal_mode: "OFF",
            locking_mode: "EXCLUSIVE",
            cache_size: -64000,
        };
    }
}

pub struct DatabaseHandler {
    table_opened: bool,
    connection: Connection,
    config: Config,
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
    pub fn new(path: impl AsRef<Path>, config: Config) -> Result<Self, String> {
        let db = Connection::open(path).map_err(|e| e.to_string())?;

        // Build config statement and execute
        // journal_mode returns a row so we have to do this nonsense
        let _: String = db
            .query_row(
                &format!("PRAGMA journal_mode = {}", config.journal_mode),
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;

        db.execute_batch(&format!(
            "PRAGMA synchronous = {};
             PRAGMA locking_mode = {};
             PRAGMA cache_size = {};",
            config.synchronous, config.locking_mode, config.cache_size
        ))
        .map_err(|e| e.to_string())?;

        return Ok(Self {
            table_opened: true,
            connection: db,
            config,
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
        log::info!("Created table");
        return Ok(true);
    }

    pub fn write_bodies_to_table(
        &mut self,
        bodies: &Vec<Body>,
        iteration_num: u32,
    ) -> Result<usize, String> {
        let insert_str = format!("INSERT INTO {} (iteration, body_id, pos_x, pos_y, acceleration_x, acceleration_y, velocity_x, velocity_y, force_x, force_y, mass) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",TABLE_NAME);
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let mut statement = tx.prepare_cached(&insert_str).map_err(|e| e.to_string())?;
        let mut inserted = 0;
        // We use this instead of enumerate to avoid casting everytime;
        let mut index: i32 = 0;
        for body in bodies {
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
        tx.commit().map_err(|e| e.to_string())?;
        log::info!("Finished writing {} bodies", bodies.len());
        return Ok(inserted);
    }

    pub fn read_bodies_from_table(&mut self, iter: u32) -> Result<Vec<Body>, String> {
        let mut statement = self.connection.prepare(&format!("SELECT iteration,body_id,pos_x,pos_y,acceleration_x,acceleration_y,velocity_x,velocity_y,force_x,force_y,mass from {} where ITERATION = ?1",TABLE_NAME)).map_err(|e| e.to_string())?;
        let iter = statement
            .query_map([iter], |row| {
                // TODO remove unwrap
                Ok(Body {
                    pos: Vec2::new(row.get(2).unwrap(), row.get(3).unwrap()),
                    acceleration: Vec2::new(row.get(4).unwrap(), row.get(5).unwrap()),
                    velocity: Vec2::new(row.get(6).unwrap(), row.get(7).unwrap()),
                    force: Vec2::new(row.get(8).unwrap(), row.get(9).unwrap()),
                    mass: row.get(10).unwrap(),
                    _padding: 0.0,
                })
            })
            .map_err(|e| e.to_string())?;

        let vec: Result<Vec<Body>, rusqlite::Error> = iter.collect();
        return vec.map_err(|e| e.to_string());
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

#[cfg(test)]
mod tests {
    use crate::body::Body;

    use super::Config;
    use super::DatabaseHandler;

    #[test]
    fn read_and_write_perserve_data() {
        let mut bodies: Vec<Body> = Vec::with_capacity(100_000);
        let iteration_num: u32 = 0;

        for _ in (0..bodies.capacity()) {
            bodies.push(Body::random(250.0, 1000.0))
        }

        let test_db_path = "/home/maxwellk/Projects/BarnesHutSimulation/benches/test_data.db";
        let mut db: DatabaseHandler =
            DatabaseHandler::new(test_db_path, Config::default()).expect("Couldn't build db");

        db.create_table_if_doesnt_exist()
            .expect("Couldn't create table");
        db.empty_table().expect("Couldn't empty table");
        db.write_bodies_to_table(&bodies, iteration_num)
            .expect("Couldn't write bodies");

        let read_bodies = db
            .read_bodies_from_table(iteration_num)
            .expect("Couldn't read bodies");

        assert_eq!(bodies, read_bodies);
    }
}
