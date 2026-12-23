use barnes_hut::{
    body::Body, canvas::Canvas, config::SimulationConfig, database::DatabaseHandler, gpu::simulation_runner::{SimulationOptions, SimulationRunner},
};
use barnes_hut::database::*;
use hsv::hsv_to_rgb;
use image::{ImageBuffer, Rgb};
use config::Config;

#[tokio::main]
async fn main() {
    env_logger::init();
    const BODY_COUNT: usize = 500_096;
    const PRE_COMPUTE_FILE_PATH: &'static str =
        "/home/maxwellk/Projects/BarnesHutSimulation/renders/pre_compute.png";
    const POST_COMPUTE_FILE_PATH: &'static str =
        "/home/maxwellk/Projects/BarnesHutSimulation/renders/post_compute.png";
    const DATABASE_PATH: &'static str = "/home/maxwellk/Projects/BarnesHutSimulation/simulations/test_run_500_048.db";
    const CONFIG_PATH: &'static str = "/home/maxwellk/Projects/BarnesHutSimulation/Config.toml";
    const ITERATIONS: usize = 500;
    let simulation_config: SimulationConfig = SimulationConfig::build_from_config_file(CONFIG_PATH).expect("Could not build config");
    println!("{:#?}",simulation_config);
    return;

    let mut db: DatabaseHandler = DatabaseHandler::new(DATABASE_PATH, barnes_hut::database::Config::default()).expect("Couldn't create DB");
    let mut bodies: Vec<Body> = Vec::with_capacity(BODY_COUNT);

    for _ in 0..BODY_COUNT {
        bodies.push(Body::random(0.0, 1000.0));
    }
    let options: SimulationOptions = SimulationOptions {
        shader_location: String::from(
            "/home/maxwellk/Projects/BarnesHutSimulation/shaders/n-body.wgsl",
        ),
        debug: false,
        bodies_per_thread: 2
    };

    db.create_table_if_doesnt_exist().expect("Couldn't create table");
    db.empty_table().expect("Couldn't empty table");
    let mut runner = SimulationRunner::new(options, bodies).await;
    for i in 0..ITERATIONS{
        let computed_bodies = runner.run_one_step().await.unwrap();
       // find_padded_bodies(&computed_bodies);
        db.write_bodies_to_table(&computed_bodies, i as u32).expect("Could not write bodies to table");
    }
}

fn find_padded_bodies(bodies: &Vec<Body>) {
    let mut count: usize = 0;
    let mut over_padded: usize = 0;
    let mut un_padded: usize = 0;
    for body in bodies {
        if body._padding != 0.0 {
            count += 1;
            if body._padding != 1.0 {
                log::warn!("Found body with padding above 1: {:#?}",body);
                over_padded += 1;
            }
        } else {
            un_padded += 1;
        }
    }
    log::debug!("Found {} padded bodies",count);
    log::debug!("Found {} unpadded bodies",un_padded);
    log::debug!("Found {} overpadded bodies",over_padded);
}

fn draw_bodies_to_file(width: u32, height: u32, bodies: &Vec<Body>, file_path: &str) {
    // let mut img
    let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> =
        ImageBuffer::from_pixel(width, height, Rgb([255u8, 255u8, 255u8]));
    let mut canvas = Canvas::new(width, height, (0, 0, 0, 0));
    draw_bodies(&mut canvas, bodies);
    write_canvas_to_file(&mut canvas, &mut img, file_path);
}

fn draw_bodies(canvas: &mut Canvas, bodies: &Vec<Body>) {
    match (bodies.is_empty()) {
        true => {}
        false => {
            for body in bodies {
                update_pixel_heat(canvas, body); //not a fan of this casting
            }
        }
    }
}

fn update_pixel_heat(canvas: &mut Canvas, body: &Body) {
    let x_pos: i32 = body.pos.x.round() as i32;
    let y_pos: i32 = body.pos.y.round() as i32;

    if (!canvas.pos_valid(x_pos, y_pos)) {
        return;
    }

    canvas.increment_huemap(
        body.pos.x as i32,
        body.pos.y as i32,
        (240.0, 1.0, 1.0),
        -1.0,
    );
}

fn write_canvas_to_file(
    canvas: &mut Canvas,
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    file_path: &str,
) {
    for (pixel, hue) in img.pixels_mut().zip(canvas.huemap.iter()) {
        let (h, s, v) = *hue;
        let rgb = hsv_to_rgb(h, s, v);
        *pixel = Rgb([rgb.0 as u8, rgb.1 as u8, rgb.2 as u8]);
    }

    img.save(file_path).expect("Could not write to file");
}
