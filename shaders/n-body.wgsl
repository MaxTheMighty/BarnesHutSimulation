
struct Body {
  pos : vec2<f32>,
        acceleration : vec2<f32>,
                       velocity : vec2<f32>,
                                  force : vec2<f32>,
                                          mass : f32,
                                                 padding
      : f32 // body must be aligned by a multiple of the largest variable, so 8
            // bytes in this case
} const EPSILON : f32 = 0.001;
const G : f32 = 1.00;
const DT : f32 = 0.001;

@group(0) @binding(0) var<storage, read> bodies : array<Body>;
@group(0) @binding(1) var<storage, read_write> bodies_out : array<Body>;
const WORKGROUP_SIZE_X : u32 = 128;
const BODIES_PER_THREAD : u32 = 2u;
const WORKGROUP_SIZE_Y : u32 = 1;
const WORKGROUP_SIZE_Z : u32 = 1;
const WORKGROUP_SIZE = WORKGROUP_SIZE_X * WORKGROUP_SIZE_Y * WORKGROUP_SIZE_Z;
@compute @workgroup_size(WORKGROUP_SIZE_X, WORKGROUP_SIZE_Y, WORKGROUP_SIZE_Z)

    fn main(@builtin(global_invocation_id) global_invocation_id : vec3<u32>,
            @builtin(workgroup_id) workgroup_id : vec3<u32>,
            @builtin(local_invocation_index) local_invocation_index : u32,
            @builtin(num_workgroups) num_workgroups : vec3<u32>) {

  // Get current workgroup index
  var workgroup_index = workgroup_id.x;

  // Global index
  var global_invocation_index = global_invocation_id.x;

  // // Get start and end
  if global_invocation_index
    *BODIES_PER_THREAD >= arrayLength(&bodies) { return; }
  // Go through the slice of bodies we have
  // For each body we do the following
  // 1. Get the current body from the body array using the calculated index
  // (current_body_index)
  // 2. Iterate through ALL of the other bodies in the input (other_body)
  // 3. Calculate the force between the current body and the other body
  // 4. Apply the force to the current body

  // Right now we get one body per thread
  // Lets try changing the code so its N bodies per thread
  //
  // The idea is that every thread reads (bodies_per_thread) * (current_index)
  // up to bodies_per_thread past its start And it will apply the force
  // calculations for each body to each other body (skipping self)
  //

  // Assume we pass in 128 bodies

  // global_ invoc = 0, BODIES_PER_THREAD = 2,
  // start = 0
  // end = 1
  // global_invoc = 1, BODIES_PER_THREAD = 2,
  // start = 2
  // end = 3
  // global_invoc = 2, BODIES_PER_THREAD = 2
  // start = 4
  // end = 5
  // ...
  //
  // global_invoc = 64, BODIES_PER_THREAD = 2
  // start = 128
  var start_current_thread_index = global_invocation_index * BODIES_PER_THREAD;
  var end_current_thread_index = start_current_thread_index + BODIES_PER_THREAD;

  // Collect all the bodies that thiss thread is responsible for
  var thread_local_bodies = array<Body, BODIES_PER_THREAD>();
  // Iterate over the bodies in the current thread and collect them
  var thread_local_index = 0;
  for (var current_thread_body_index = start_current_thread_index;
       current_thread_body_index < end_current_thread_index;
       current_thread_body_index++) {

    thread_local_bodies[thread_local_index] = bodies[current_thread_body_index];
    thread_local_index += 1;
  }

  // Now that theyre collected, iterate over all the bodies
  // The idea is that we collect all of the bodies this thread is responsible
  // for, and for every body we iterate over in the global array, only access
  // them once
  for (var other_body_index = u32(0); other_body_index < arrayLength(&bodies);
       other_body_index++) {

    // Get the other body
    var other_body : Body = bodies[other_body_index];

    for (var collected_body_index = u32(0);
         collected_body_index < BODIES_PER_THREAD; collected_body_index++) {

      // The index of THIS collected body in the entire list
      let global_collected_body_index =
          start_current_thread_index + collected_body_index;
      // Skip if we iterate over ourselves
      if global_collected_body_index
        == other_body_index { continue; }

      // Get this loop iterations current local body and work on it compared to
      // the outer body
      var current_body = thread_local_bodies[collected_body_index];
      var diff_x = (current_body.pos.x - other_body.pos.x);
      var diff_y = (current_body.pos.y - other_body.pos.y);
      // if (diff_x > current_body.padding) {
      //     current_body.padding = diff_x;
      // }
      var r2 = ((diff_x * diff_x) + (diff_y * diff_y)) + EPSILON;
      var inv_r = inverseSqrt(r2);
      var inv_r3 = inv_r * inv_r * inv_r;
      var mi = current_body.mass;
      var mj = other_body.mass;
      var current_force_x = ((G * mi * mj) * inv_r3) * diff_x;
      var current_force_y = ((G * mi * mj) * inv_r3) * diff_y;
      current_body.force.x -= (current_force_x);
      current_body.force.y -= (current_force_y);

      thread_local_bodies[collected_body_index] = current_body;
    }

    // make all bodies wait till calculations are done
    // commented out because we are writing into output_body
    // workgroupBarrier();
  }

  // Once we have accumulated the force, integrate each body and write out
  for (var thread_local_accum_index = 0u;
       thread_local_accum_index < BODIES_PER_THREAD;
       thread_local_accum_index++) {
    var thread_local_body = thread_local_bodies[thread_local_accum_index];
    let global_collected_body_index =
        start_current_thread_index + thread_local_accum_index;

    thread_local_body.acceleration =
        thread_local_body.force / thread_local_body.mass;
    thread_local_body.velocity += thread_local_body.acceleration * DT;
    thread_local_body.pos += thread_local_body.velocity * DT;
    thread_local_body.force.x = 0.0;
    thread_local_body.force.y = 0.0;
    thread_local_body.padding += 1.0f;
    // Reassig
    bodies_out[global_collected_body_index] = thread_local_body;
  }

  // For each body this thread is responsible for, compare it to every
  // other body in the input array
  //
  // How do we avoid making the same comparison multiple times?
  // Well if we are responsible for body 5 in this iter
  // And we compare 5 to 1 through 10 (skip 5), thats one comparison done
  // Then we are on body 6, we do 1 to 10 again, we do 6.
  // Then each one gets updated one time
  //
  // TODO an optimization would be to mark a body as updated in the
  // padding, and then skip if its already been written to
}
