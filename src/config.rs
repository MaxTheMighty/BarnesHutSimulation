use std::path::{Path, PathBuf};

use config::Config;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SimulationConfig {
    pub resume_path: Option<PathBuf>,
    pub resume_iter: Option<i32>,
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
