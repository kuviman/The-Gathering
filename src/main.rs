use geng::prelude::*;

mod assets;
mod image;
mod options;

use assets::Assets;
use image::Image;
use options::Options;

pub struct Berry {
    pub pos: vec2<f32>,
}

#[derive(ugli::Vertex)]
pub struct Vertex {
    pub a_pos: vec2<f32>,
    pub a_uv: vec2<f32>,
}

struct Game {
    geng: Geng,
    quad: ugli::VertexBuffer<Vertex>,
    framebuffer_size: vec2<f32>,
    assets: Rc<Assets>,
    current_scene: usize,
    camera: geng::Camera2d,
    berries: Vec<Berry>,
}

impl Game {
    pub fn new(geng: &Geng, assets: &Rc<Assets>) -> Self {
        let options = &assets.options;
        let current_scene_index = 0;
        let scene = &assets.scenes[current_scene_index];
        Self {
            quad: ugli::VertexBuffer::new_static(
                geng.ugli(),
                [(0, 0), (1, 0), (1, 1), (0, 1)]
                    .into_iter()
                    .map(|(x, y)| Vertex {
                        a_pos: vec2(x as f32 * 2.0 - 1.0, y as f32 * 2.0 - 1.0),
                        a_uv: vec2(x as f32, y as f32),
                    })
                    .collect(),
            ),
            geng: geng.clone(),
            framebuffer_size: vec2::splat(1.0),
            assets: assets.clone(),
            current_scene: current_scene_index,
            camera: geng::Camera2d {
                center: vec2::ZERO,
                rotation: Angle::ZERO,
                fov: geng::Camera2dFov::Vertical(options.fov),
            },
            berries: scene
                .config
                .berry
                .spawns
                .iter()
                .map(|&pos| Berry { pos })
                .collect(),
        }
    }
    fn draw_image(
        &self,
        framebuffer: &mut ugli::Framebuffer,
        pos: vec2<f32>,
        height: f32,
        image: &Image,
    ) {
        let matrix = mat3::translate(pos)
            * mat3::scale(vec2(
                height / 2.0 * image.size().map(|x| x as f32).aspect(),
                height / 2.0,
            ));
        ugli::draw(
            framebuffer,
            &self.assets.shaders.texture,
            ugli::DrawMode::TriangleFan,
            &self.quad,
            (
                ugli::uniforms! {
                    u_texture: &image.texture,
                    u_model_matrix: matrix,
                },
                self.camera.uniforms(self.framebuffer_size),
            ),
            ugli::DrawParameters {
                blend_mode: Some(ugli::BlendMode::premultiplied_alpha()),
                ..default()
            },
        );
    }
}

impl geng::State for Game {
    fn draw(&mut self, framebuffer: &mut ugli::Framebuffer) {
        self.framebuffer_size = framebuffer.size().map(|x| x as f32);
        ugli::clear(framebuffer, Some(Rgba::BLACK), None, None);
        let scene = &self.assets.scenes[self.current_scene];
        self.draw_image(
            framebuffer,
            vec2::ZERO,
            self.assets.options.fov,
            &scene.background,
        );
        for berry in &self.berries {
            self.draw_image(
                framebuffer,
                berry.pos,
                scene.config.berry.size,
                &scene.berry,
            );
        }
    }
    fn handle_event(&mut self, event: geng::Event) {
        match event {
            geng::Event::MousePress {
                button: geng::MouseButton::Left,
            } => {
                if let Some(cursor_pos) = self.geng.window().cursor_position() {
                    let cursor_pos = self
                        .camera
                        .screen_to_world(self.framebuffer_size, cursor_pos.map(|x| x as f32));
                    dbg!(cursor_pos);

                    let scene = &self.assets.scenes[self.current_scene];
                    let clicked_berry = self
                        .berries
                        .iter()
                        .position(|e| (e.pos - cursor_pos).len() < scene.config.berry.size / 2.0);
                    if let Some(clicked_berry) = clicked_berry {
                        self.berries.remove(clicked_berry);
                    }
                }
            }
            _ => {}
        }
    }
}

async fn run(geng: Geng) {
    let geng = &geng;
    let assets: Rc<Assets> = geng
        .asset_manager()
        .load(run_dir().join("assets"))
        .await
        .unwrap();
    let assets = &assets;
    geng.run_state(Game::new(geng, assets)).await;
}

fn main() {
    Geng::run("d2jam game", run);
}
