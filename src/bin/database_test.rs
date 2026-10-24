use barnes_hut::database::Config;
use barnes_hut::database::DatabaseHandler;

fn main() {
    let database_path = "/home/maxwellk/Projects/BarnesHutSimulation/simulations/dev.db";
    let db: DatabaseHandler =
        DatabaseHandler::new(database_path, Config::default()).expect("Couldn't create database");
    db.create_table_if_doesnt_exist()
        .expect("Couldn't create table");
}
