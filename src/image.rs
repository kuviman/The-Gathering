use super::*;

#[derive(derive_more::Deref)]
pub struct Image {
    pub texture: ugli::Texture,
}

impl geng::asset::Load for Image {
    type Options = ();
    fn load(
        manager: &geng::asset::Manager,
        path: &std::path::Path,
        (): &Self::Options,
    ) -> geng::asset::Future<Self> {
        let ugli = manager.ugli().clone();
        let source = manager.load_string(path);
        async move {
            let source = source.await?;
            let svg = resvg::usvg::Tree::from_str(&source, &default())?;
            let size = svg.size().to_int_size();
            let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height()).unwrap();
            resvg::render(
                &svg,
                resvg::tiny_skia::Transform::identity(),
                &mut pixmap.as_mut(),
            );
            let mut image_data = pixmap.take();
            // DEMULTIPLY ALPHA
            // for color in image_data.chunks_mut(4) {
            //     let color: &mut [u8; 4] = color.try_into().unwrap();
            //     let premultiplied_color: resvg::tiny_skia::PremultipliedColorU8 =
            //         *bytemuck::cast_ref(color);
            //     let rgba = premultiplied_color.demultiply();
            //     // ColorU8 is not Pod WUT: *bytemuck::cast_mut(color) = rgba;
            //     color[0] = rgba.red();
            //     color[1] = rgba.green();
            //     color[2] = rgba.blue();
            //     color[3] = rgba.alpha();
            // }
            let image =
                ::image::RgbaImage::from_vec(size.width(), size.height(), image_data).unwrap();
            Ok(Self {
                texture: ugli::Texture::from_image_image(&ugli, image),
            })
        }
        .boxed_local()
    }
    const DEFAULT_EXT: Option<&'static str> = Some("svg");
}
