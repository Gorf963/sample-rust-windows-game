use std::sync::Arc;
use std::time::{Duration, Instant};
use std::collections::VecDeque;
use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

// Game constants
const GRID_WIDTH: u32 = 40;
const GRID_HEIGHT: u32 = 30;
const GAME_SPEED: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GridPos {
    x: u32,
    y: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct SnakeGame {
    snake: VecDeque<GridPos>,
    direction: Direction,
    next_direction: Direction,
    food: GridPos,
    score: u32,
    game_over: bool,
    won: bool,
    last_update: Instant,
}

impl SnakeGame {
    fn new() -> Self {
        let mut game = Self {
            snake: VecDeque::new(),
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: GridPos { x: 20, y: 15 },
            score: 0,
            game_over: false,
            won: false,
            last_update: Instant::now(),
        };
        
        // Initialize snake in the middle
        game.snake.push_back(GridPos { x: 10, y: 15 });
        game.snake.push_back(GridPos { x: 9, y: 15 });
        game.snake.push_back(GridPos { x: 8, y: 15 });
        
        game
    }

    fn update(&mut self) {
        if self.game_over || self.won || self.last_update.elapsed() < GAME_SPEED {
            return;
        }

        self.last_update = Instant::now();
        self.direction = self.next_direction;

        // Calculate new head position
        let head = *self.snake.front().unwrap();
        let new_head = match self.direction {
            Direction::Up => GridPos {
                x: head.x,
                y: (head.y as i32 - 1).max(0) as u32,
            },
            Direction::Down => GridPos {
                x: head.x,
                y: (head.y + 1).min(GRID_HEIGHT - 1),
            },
            Direction::Left => GridPos {
                x: (head.x as i32 - 1).max(0) as u32,
                y: head.y,
            },
            Direction::Right => GridPos {
                x: (head.x + 1).min(GRID_WIDTH - 1),
                y: head.y,
            },
        };

        // Check wall collision
        if new_head.x == 0 || new_head.x >= GRID_WIDTH - 1 || new_head.y == 0 || new_head.y >= GRID_HEIGHT - 1 {
            self.game_over = true;
            return;
        }

        // Check self collision
        if self.snake.contains(&new_head) {
            self.game_over = true;
            return;
        }

        self.snake.push_front(new_head);

        // Check food collision
        if new_head == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }

        // Check win condition
        if self.snake.len() >= 20 {
            self.won = true;
            println!("\n🎉 YOU WIN! 🎉");
            println!("Final Snake Length: {}", self.snake.len());
            println!("Final Score: {}", self.score);
            println!("Press Space to play again!\n");
            log::info!("YOU WIN! Snake length: {}", self.snake.len());
        }
    }

    fn spawn_food(&mut self) {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};

        let mut hasher = RandomState::new().build_hasher();
        let time = Instant::now();
        hasher.write_u128(time.elapsed().as_nanos());
        let hash = hasher.finish();

        self.food = GridPos {
            x: (hash % (GRID_WIDTH as u64 - 2) as u64) as u32 + 1,
            y: (hash.wrapping_div(GRID_WIDTH as u64) % (GRID_HEIGHT as u64 - 2) as u64) as u32 + 1,
        };

        // Ensure food doesn't spawn on snake
        if self.snake.contains(&self.food) {
            self.spawn_food();
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }
}

struct State {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    window: Arc<Window>,
    game: SnakeGame,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    last_title_update: Instant,
}

impl State {
    async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();

        // The instance is a handle to our GPU
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                label: None,
                memory_hints: Default::default(),
                trace: Default::default(),
                experimental_features: Default::default(),
            })
            .await
            .unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        surface.configure(&device, &config);

        // Create shader module
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(
                r#"
                struct VertexInput {
                    @location(0) position: vec2<f32>,
                    @location(1) color: vec3<f32>,
                }

                struct VertexOutput {
                    @builtin(position) position: vec4<f32>,
                    @location(0) color: vec3<f32>,
                }

                @vertex
                fn vs_main(in: VertexInput) -> VertexOutput {
                    var out: VertexOutput;
                    out.position = vec4<f32>(in.position, 0.0, 1.0);
                    out.color = in.color;
                    return out;
                }

                @fragment
                fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
                    return vec4<f32>(in.color, 1.0);
                }
                "#
            )),
        });

        // Create vertex buffer
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Vertex Buffer"),
            size: 1024 * 1024, // 1MB buffer for vertices
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: 20, // position (8 bytes) + color (12 bytes)
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        wgpu::VertexAttribute {
                            offset: 8,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                    ],
                }],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });

        Self {
            surface,
            device,
            queue,
            config,
            size,
            window,
            game: SnakeGame::new(),
            render_pipeline,
            vertex_buffer,
            last_title_update: Instant::now(),
        }
    }

    pub fn window(&self) -> &Window {
        &self.window
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        state: ElementState::Pressed,
                        physical_key: PhysicalKey::Code(code),
                        ..
                    },
                ..
            } => {
                match code {
                    KeyCode::ArrowUp if self.game.direction != Direction::Down => {
                        self.game.next_direction = Direction::Up;
                        true
                    }
                    KeyCode::ArrowDown if self.game.direction != Direction::Up => {
                        self.game.next_direction = Direction::Down;
                        true
                    }
                    KeyCode::ArrowLeft if self.game.direction != Direction::Right => {
                        self.game.next_direction = Direction::Left;
                        true
                    }
                    KeyCode::ArrowRight if self.game.direction != Direction::Left => {
                        self.game.next_direction = Direction::Right;
                        true
                    }
                    KeyCode::Space if self.game.game_over || self.game.won => {
                        self.game.reset();
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn update(&mut self) {
        self.game.update();

        // Update window title with game state
        if self.last_title_update.elapsed() > Duration::from_millis(200) {
            let title = if self.game.won {
                format!("Snake Game - YOU WIN! Score: {}", self.game.score)
            } else if self.game.game_over {
                format!("Snake Game - GAME OVER! Score: {} (Press Space to restart)", self.game.score)
            } else {
                format!("Snake Game - Length: {} Score: {}", self.game.snake.len(), self.game.score)
            };
            self.window.set_title(&title);
            self.last_title_update = Instant::now();
        }
    }

    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Build vertex data
        let mut vertices: Vec<f32> = Vec::new();

        // Calculate cell size
        let cell_width = 2.0 / GRID_WIDTH as f32;
        let cell_height = 2.0 / GRID_HEIGHT as f32;

        // Helper function to add a square to vertices
        let add_square = |vertices: &mut Vec<f32>, x: f32, y: f32, r: f32, g: f32, b: f32| {
            // Convert grid position to normalized coordinates (-1 to 1)
            let left = x * cell_width - 1.0;
            let right = (x + 1.0) * cell_width - 1.0;
            let top = 1.0 - y * cell_height;
            let bottom = 1.0 - (y + 1.0) * cell_height;

            // Triangle 1
            vertices.extend_from_slice(&[left, top, r, g, b]);
            vertices.extend_from_slice(&[right, top, r, g, b]);
            vertices.extend_from_slice(&[left, bottom, r, g, b]);

            // Triangle 2
            vertices.extend_from_slice(&[right, top, r, g, b]);
            vertices.extend_from_slice(&[right, bottom, r, g, b]);
            vertices.extend_from_slice(&[left, bottom, r, g, b]);
        };

        // Draw snake head (bright green, or gold if won)
        if let Some(&head) = self.game.snake.front() {
            if self.game.won {
                add_square(&mut vertices, head.x as f32, head.y as f32, 1.0, 0.84, 0.0);
            } else {
                add_square(&mut vertices, head.x as f32, head.y as f32, 0.0, 1.0, 0.0);
            }
        }

        // Draw snake body (dim green, or gold if won)
        for &segment in self.game.snake.iter().skip(1) {
            if self.game.won {
                add_square(&mut vertices, segment.x as f32, segment.y as f32, 0.8, 0.67, 0.0);
            } else {
                add_square(&mut vertices, segment.x as f32, segment.y as f32, 0.0, 0.6, 0.0);
            }
        }

        // Draw food (red)
        add_square(&mut vertices, self.game.food.x as f32, self.game.food.y as f32, 1.0, 0.0, 0.0);

        // Update vertex buffer
        self.queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.1,
                            b: 0.1,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.draw(0..vertices.len() as u32 / 5, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

struct App {
    state: Option<State>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("Snake Game")
                .with_inner_size(winit::dpi::LogicalSize::new(800, 600));

            let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

            self.state = Some(pollster::block_on(State::new(window)));
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let state = match self.state.as_mut() {
            Some(state) => state,
            None => return,
        };

        if state.window().id() != window_id {
            return;
        }

        if !state.input(&event) {
            match event {
                WindowEvent::CloseRequested
                | WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            state: ElementState::Pressed,
                            physical_key: PhysicalKey::Code(KeyCode::Escape),
                            ..
                        },
                    ..
                } => {
                    log::info!("Exit requested");
                    event_loop.exit();
                }
                WindowEvent::Resized(physical_size) => {
                    state.resize(physical_size);
                }
                WindowEvent::RedrawRequested => {
                    state.update();
                    match state.render() {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost) => state.resize(state.size),
                        Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                        Err(e) => log::error!("{:?}", e),
                    }
                }
                _ => {}
            }
        }

        // Request redraw after processing events
        state.window().request_redraw();
    }
}

fn main() {
    env_logger::init();
    log::info!("Starting Snake Game");

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App { state: None };

    event_loop.run_app(&mut app).unwrap();
}
