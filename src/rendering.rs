//! Draws the whole flock in a single draw call.
//!
//! Each starling is an instance of one small square. The CPU only sends positions and
//! velocities; the shaders round the square into a dot and choose its colour.

use macroquad::miniquad::*;
use macroquad::prelude::{get_internal_gl, screen_height, screen_width};
use rayon::prelude::*;

use crate::config::STARLING_RADIUS;
use crate::starling::Starling;

/// Places each square, and maps velocity direction to a hue-based colour so that
/// starlings flying the same way share a colour.
const VERTEX_SHADER: &str = r#"#version 100
attribute vec2 corner;
attribute vec2 pos;
attribute vec2 vel;

uniform vec2 screen;
uniform float radius;

varying highp vec2 offset;
varying lowp vec3 color;

void main() {
    // Half a pixel larger than the dot, to leave room for its smoothed edge
    offset = corner * (radius + 0.5);
    vec2 ndc = (pos + offset) / screen * 2.0 - 1.0;
    gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);

    float hue = (atan(vel.y, vel.x) / 6.2831853 + 0.5) * 6.0;
    color = abs(sin(hue + vec3(0.0, 2.0, 4.0))) * 0.8 + 0.2;
}
"#;

/// Rounds the square into a dot with a smooth edge.
const FRAGMENT_SHADER: &str = r#"#version 100
precision highp float;

varying highp vec2 offset;
varying lowp vec3 color;

uniform float radius;

void main() {
    float alpha = clamp(radius + 0.5 - length(offset), 0.0, 1.0);
    gl_FragColor = vec4(color, alpha);
}
"#;

/// Values shared by every starling. The layout must match `uniforms` in [`FlockRenderer::new`].
#[repr(C)]
struct Uniforms {
    screen: [f32; 2],
    radius: f32,
}

/// The per-starling data sent to the GPU.
#[repr(C)]
#[derive(Clone, Copy)]
struct Instance {
    pos: [f32; 2],
    vel: [f32; 2],
}

/// Owns the GPU resources for drawing a flock.
pub struct FlockRenderer {
    pipeline: Pipeline,
    bindings: Bindings,
    instances: Vec<Instance>,
    /// Number of starlings the GPU instance buffer has room for.
    capacity: usize,
}

impl FlockRenderer {
    /// Compile the shaders and create a renderer with room for `capacity` starlings.
    pub fn new(capacity: usize) -> FlockRenderer {
        let gl = unsafe { get_internal_gl() };
        let ctx = gl.quad_context;

        let corners: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];
        let corner_buffer = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&corners),
        );
        let index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&indices),
        );

        let shader = ctx
            .new_shader(
                ShaderSource::Glsl { vertex: VERTEX_SHADER, fragment: FRAGMENT_SHADER },
                ShaderMeta {
                    images: vec![],
                    uniforms: UniformBlockLayout {
                        uniforms: vec![
                            UniformDesc::new("screen", UniformType::Float2),
                            UniformDesc::new("radius", UniformType::Float1),
                        ],
                    },
                },
            )
            .expect("flock shaders should compile");
        let pipeline = ctx.new_pipeline(
            &[
                BufferLayout::default(),
                BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() },
            ],
            &[
                VertexAttribute::with_buffer("corner", VertexFormat::Float2, 0),
                VertexAttribute::with_buffer("pos", VertexFormat::Float2, 1),
                VertexAttribute::with_buffer("vel", VertexFormat::Float2, 1),
            ],
            shader,
            PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
        );

        return FlockRenderer {
            pipeline,
            bindings: Bindings {
                vertex_buffers: vec![corner_buffer, new_instance_buffer(ctx, capacity)],
                index_buffer,
                images: vec![],
            },
            instances: Vec::with_capacity(capacity),
            capacity,
        };
    }

    /// Draw every starling as a dot.
    pub fn draw(&mut self, starlings: &[Starling]) {
        starlings
            .par_iter()
            .map(|s| Instance { pos: s.pos.to_array(), vel: s.vel.to_array() })
            .collect_into_vec(&mut self.instances);

        let uniforms = Uniforms {
            screen: [screen_width(), screen_height()],
            radius: STARLING_RADIUS,
        };

        let mut gl = unsafe { get_internal_gl() };
        // Finish anything macroquad has queued, so that it stays underneath
        gl.flush();
        let ctx = gl.quad_context;

        if starlings.len() > self.capacity {
            ctx.delete_buffer(self.bindings.vertex_buffers[1]);
            self.bindings.vertex_buffers[1] = new_instance_buffer(ctx, starlings.len());
            self.capacity = starlings.len();
        }
        ctx.buffer_update(self.bindings.vertex_buffers[1], BufferSource::slice(&self.instances));

        ctx.begin_default_pass(PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_bindings(&self.bindings);
        ctx.apply_uniforms(UniformsSource::table(&uniforms));
        ctx.draw(0, 6, starlings.len() as i32);
        ctx.end_render_pass();
    }
}

/// Create a GPU buffer with room for `capacity` instances, refilled every frame.
fn new_instance_buffer(ctx: &mut dyn RenderingBackend, capacity: usize) -> BufferId {
    return ctx.new_buffer(
        BufferType::VertexBuffer,
        BufferUsage::Stream,
        BufferSource::empty::<Instance>(capacity),
    );
}
