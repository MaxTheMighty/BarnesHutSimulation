use std::path::PathBuf;
use barnes_hut::body::Body;
use barnes_hut::database::{DatabaseHandler,Config};
use barnes_hut::canvas::Canvas;
use image::{ImageBuffer, Rgb};
use clap::Parser;
use hsv::hsv_to_rgb;

#[derive(Parser,Debug)]
#[command(version, about, long_about=None)]
struct Args {
    #[arg(short,long)]
    db: PathBuf
}

#[tokio::main]
async fn main() {
    env_logger::init();
    let args = Args::parse();
    let iter = 499;
    let image_path= PathBuf::from("/home/maxwellk/Projects/BarnesHutSimulation/renders/render_testing.png");
    println!("hello from renderer");
    println!("Entered database file: {:#?}",args.db);
    let mut database_handler: DatabaseHandler = DatabaseHandler::new(args.db, Config::default()).expect("Could not create db handler");
    let first_iter = database_handler.read_bodies_from_table(iter).expect("Could not read bodies");
    println!("DB has {:#?} bodies per iter",first_iter.len());
    render_bodies_to_image(&first_iter, &image_path);
}


// WILL PANIC!
fn render_bodies_to_image(bodies: &Vec<Body>, image_path: &PathBuf) {
    draw_bodies_to_file(1000, 1000, bodies, image_path);
}

fn draw_bodies_to_file(width: u32, height: u32, bodies: &Vec<Body>, file_path: &PathBuf) {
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
    file_path: &PathBuf,
) {
    for (pixel, hue) in img.pixels_mut().zip(canvas.huemap.iter()) {
        let (h, s, v) = *hue;
        let rgb = hsv_to_rgb(h, s, v);
        *pixel = Rgb([rgb.0 as u8, rgb.1 as u8, rgb.2 as u8]);
    }

    std::fs::File::create(dbg!(file_path)).expect("Could not create file");
    img.save(file_path).expect("Could not write to file");
}
