use mlua::ExternalError;
use vara_colour::colour::Colour4;

#[derive(mlua::UserData)]
pub struct GraphicsContext {
    #[lua(skip)]
    surface: skia_safe::Surface
}

#[mlua::userdata_impl]
impl GraphicsContext {
    #[lua(skip)]
    pub fn new(width: i32, height: i32) -> mlua::Result<Self> {

        let info = skia_safe::ImageInfo::new(
            (width,height),
            skia_safe::ColorType::RGBAF32,
            skia_safe::AlphaType::Unpremul,
            skia_safe::ColorSpace::new_srgb_linear()
        );

        let surface = skia_safe::surfaces::raster(&info,None,None)
            .ok_or_else(|| mlua::Error::external("Failed to create skia surface."))?;

        Ok(Self {
            surface
        })
    }

    #[lua(name="Clear")]
    pub fn clear(&mut self, clear_colour: &Colour4) -> mlua::Result<()> {

        let (red,green,blue,alpha) = clear_colour.to_srgba()?;

        let skia_colour = skia_safe::Color4f::new(red,green,blue,alpha);
        self.surface.canvas().clear(skia_colour);
        Ok(())
    }

    #[lua(name="ExportImage")]
    pub fn output_image(&mut self) -> mlua::Result<vara_media::Image> {
        let width = self.surface.width();
        let height = self.surface.height();

        let info = skia_safe::ImageInfo::new(
            (width,height),
            skia_safe::ColorType::RGBAF32,
            skia_safe::AlphaType::Unpremul,
            skia_safe::ColorSpace::new_srgb_linear()
        );
        
        let row_bytes = width as usize * 16;
        let mut pixels = vec![0u8; row_bytes * height as usize];

        let success = self.surface.read_pixels(&info,&mut pixels,row_bytes,(0,0));

        if !success {
            return Err("Failed to read surface pixels".into_lua_err())
        }

        let output: Vec<f32> = pixels.chunks_exact(4)
            .map(|chunk|{
                let bytes = chunk.try_into().map_err(|_| mlua::Error::external("invalid pixel channel data"))?;

                Ok(f32::from_ne_bytes(bytes))
            })
            .collect::<mlua::Result<Vec<f32>>>()?;

        Ok(vara_media::Image::new(output, self.surface.width() as u32, self.surface.height() as u32, 4))
    }

}