use std::{sync::mpsc::channel, time::{Duration, Instant}};

use crate::{
    body::Body,
    gpu::pipeline::{ComputePipeline, ComputePipelineBuilder},
};
use log::log;
use wgpu::{Buffer, BufferUsages};
use renderdoc::{RenderDoc, V141};

#[derive(Clone, Debug)]
pub struct SimulationOptions {
    pub shader_location: String,
    pub debug: bool,
    pub bodies_per_thread: usize
}
pub struct SimulationRunner {
    pipeline: ComputePipeline,
    bodies: Vec<Body>,
    options: SimulationOptions,
    byte_count: usize,
    read_buffer: Buffer,
    last_execution_time: Duration,

}

const THREADS_PER_WORKGROUP: usize = 128;
const BODIES_PER_THREAD: usize = 2;

impl SimulationRunner {
    pub async fn new(options: SimulationOptions, bodies: Vec<Body>) -> Self {
        let builder = ComputePipelineBuilder::new(options.debug).await.unwrap();

        // Get a shader module from the given path
        let shader_module =
            builder
                .pipeline
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("Simulation runner shader"),
                    source: wgpu::ShaderSource::Wgsl(
                        std::fs::read_to_string(options.shader_location.clone())
                            .unwrap()
                            .into(),
                    ),
                });

        // Get the bytes of the bodies
        let bodies_bytes: Vec<u8> = bytemuck::cast_slice(bodies.as_slice()).to_vec();
        let byte_count = bodies_bytes.len();
        // Define the usages of the buffer for WGPU
        let input_bodies_usages: BufferUsages = wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::STORAGE;

        let output_bodies_usages: BufferUsages = wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::STORAGE;

        let mut input_builder = builder.build_shader(shader_module).unwrap();

        // Append the input data to the pipeline
        input_builder
            .append_input_data(bodies_bytes.clone(), input_bodies_usages)
            .unwrap();

        let mut output_builder = input_builder.done().unwrap();

        output_builder
            .append_output_data(bodies_bytes, output_bodies_usages)
            .unwrap();

        let pipeline_builder = output_builder.done().unwrap();

        // Let the builder make the pipeline for us, we dont have any options (for now)
        let bindgroup_builder = pipeline_builder.build_pipeline(&[]).unwrap();

        // Build the bindgroup and encoder
        let pipeline = bindgroup_builder
            .build_bindgroup()
            .unwrap()
            .setup_encoder()
            .unwrap()
            .finalize()
            .unwrap();

        // Build the temporary buffer
        let read_buffer = pipeline.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Temporary buffer for output"),
            size: byte_count.clone() as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut doc: Option<RenderDoc<V141>> = None;
        if options.debug {
        doc = match RenderDoc::new() {
            Ok(d) => Some(d),
            Err(e) => {
                log::error!("Could not create renderdoc because: {}",e);
                None
            }
        };
        }
        Self {
            pipeline: pipeline,
            bodies: bodies,
            options: options,
            byte_count: byte_count,
            read_buffer,
            last_execution_time: Duration::ZERO
        }
    }

    pub async fn run_one_step(&mut self) -> Result<Vec<Body>,String> {
        if self.pipeline.encoder.is_none() {
            log::info!("Creating a new encoder...");
            self.pipeline.create_command_encoder().expect("Couldnt build command encoder");
        }

        // Make sure bodies is a multiple of 64
        if self.bodies.len() % THREADS_PER_WORKGROUP != 0 {
            let closest_multiple = THREADS_PER_WORKGROUP * ((self.bodies.len()  / THREADS_PER_WORKGROUP) + 1);
            panic!(
                "Length of bodies must be a multiple of {}, but is not: {}. The closest multiple is {}",
                THREADS_PER_WORKGROUP,
                self.bodies.len(),
                closest_multiple
            );
        }

        // Get WG count
        let wg_count = ((self.bodies.len() / THREADS_PER_WORKGROUP) / self.options.bodies_per_thread) + 1;

        let buffer_byte_size = self.byte_count;

        let start = Instant::now();
        let bodies: Vec<Body> = self.pipeline.queue_and_run_pass(wg_count as u32, buffer_byte_size as u64).expect("Could not queue and run passw");
        let difference = Instant::now() - start;
        self.last_execution_time = difference;
        log::info!("Execution took {:?}",difference);
        Ok(bodies)
    }

    pub async fn get_bodies(&mut self) -> Result<Vec<Body>, String> {
        // Get a slice of that buffer
        let read_buffer_slice = self.read_buffer.slice(..);

        // create an MPSC channel to send
        let (data_sender, data_receiver) = channel();

        log::info!("Creating mapping for the read buffer");
        // Read everything from the read buffer slice and send it through the channel
        read_buffer_slice.map_async(wgpu::MapMode::Read, move |v| {
            data_sender.send(v).expect("Send failed")
        });

        log::info!("Waiting for poll to finish...");
        let _poll_result = self.pipeline.device.poll(wgpu::PollType::Wait);

        // If we recieved okay
        match data_receiver.recv() {
            Ok(Ok(())) => {
                log::info!("Successfully received data");
                // Get a view into the buffer
                let data = read_buffer_slice.get_mapped_range();

                // Cast the buffer view into a vec of bodies
                let result: Vec<Body> = bytemuck::cast_slice(&*data).to_vec();

                drop(data);

                // Unmap the buffer
                self.read_buffer.unmap();
                return Ok(result);


            }
            Ok(Err(e)) => return Err(e.to_string()),
            Err(e) => return Err(e.to_string()),
        }


    }
}
