use super::*;

#[derive(geng::asset::Load)]
pub struct Assets {
    #[load(listed_in = "_list.ron")]
    pub scenes: Vec<Scene>,
    pub options: Options,
    pub shaders: Shaders,
}

#[derive(geng::asset::Load)]
pub struct Shaders {
    pub texture: ugli::Program,
}

#[derive(geng::asset::Load)]
pub struct Scene {
    pub background: Image,
    pub berry: Image,
    pub config: SceneConfig,
}

#[derive(geng::asset::Load, Deserialize)]
#[load(serde = "toml")]
pub struct SceneConfig {
    pub camera_pos: vec2<f32>,
    pub berry: BerryConfig,
}

#[derive(Deserialize)]
pub struct BerryConfig {
    pub size: f32,
    pub spawns: Vec<vec2<f32>>,
}
