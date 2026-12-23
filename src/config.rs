use config::Config;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub struct SimulationConfig {
    pub resume_table: Option<PathBuf>,
    pub resume_iter_num: Option<i32>,
}

impl SimulationConfig {
    pub fn build_from_config_file<P: AsRef<Path>>(file: P) -> Result<Self, String> {
        let config_obj = Config::builder()
            .add_source(config::File::from(file.as_ref()))
            .build()
            .map_err(|e| format!("Could not get config: {}", e))?;

        let simulation_config: Self = config_obj
            .try_deserialize()
            .map_err(|e| format!("Could not get config: {}", e))?;

        return Ok(simulation_config);
    }
}

impl Debug for SimulationConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimulationConfig")
            .field("resume_table", &self.resume_table)
            .field("resume_iter_num", &self.resume_iter_num)
            .finish()
    }
}
