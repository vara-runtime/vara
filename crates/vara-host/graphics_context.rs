use mlua::ExternalError;
use vara_colour::colour::Colour4;

#[derive(mlua::UserData)]
pub struct GraphicsContext {
    #[lua(skip)]
    pub surface: skia_safe::Surface,
    #[lua(skip)]
    pub fill_style: FillStyle,
    #[lua(skip)]
    pub stroke_style: StrokeStyle,
}

struct FillStyle {
    pub colour: skia_safe::Color4f
}

struct StrokeStyle {
    pub colour: skia_safe::Color4f,
    pub stroke_width: f32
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
            surface,
            fill_style: FillStyle {
                colour: skia_safe::Color4f::new(0.05,0.05,0.05,1.0)
            },

            stroke_style: StrokeStyle {
                colour: skia_safe::Color4f::new(0.0,0.0,0.0,1.0),
                stroke_width: 5.0
            }
        })
    }

    #[lua(name="Clear")]
    pub fn clear(&mut self, clear_colour: &Colour4) -> mlua::Result<()> {

        let (red,green,blue,alpha) = clear_colour.to_srgba()?;

        let skia_colour = skia_safe::Color4f::new(red,green,blue,alpha);
        self.surface.canvas().clear(skia_colour);
        Ok(())
    }

    // shapes

    #[lua(name="FillCircle")]
    fn fill_circle(this: mlua::AnyUserData,position: mlua::Vector,radius: f32) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
        
            let mut paint = skia_safe::Paint::default();
            paint.set_anti_alias(true);
            paint.set_color(gfx.fill_style.colour.to_color());
            paint.set_style(skia_safe::PaintStyle::Fill);

            gfx.surface.canvas().draw_circle((position.x(),position.y()), radius, &paint);
        }
       
        Ok(this)
    }

    #[lua(name="StrokeCircle")]
    fn stroke_circle(this: mlua::AnyUserData,position: mlua::Vector,radius: f32) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            let mut paint = skia_safe::Paint::default();
            paint.set_anti_alias(true);
            paint.set_color(gfx.stroke_style.colour.to_color());
            paint.set_stroke_width(gfx.stroke_style.stroke_width);
            paint.set_style(skia_safe::PaintStyle::Stroke);
    
            gfx.surface.canvas().draw_circle((position.x(),position.y()), radius, &paint);
        }
        Ok(this)
    }

    // setters
    #[lua(name="SetStrokeStyle")]
    fn set_stroke_style(this: mlua::AnyUserData,colour: &Colour4,stroke_width: f32) -> mlua::Result<mlua::AnyUserData> {
        let (red,green,blue,alpha) = colour.to_srgba()?;
        let skia_colour = skia_safe::Color4f::new(red,green,blue,alpha);
    
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            gfx.stroke_style.colour = skia_colour;
            gfx.stroke_style.stroke_width = stroke_width;
        }
        Ok(this)
    }
    #[lua(name="SetFillStyle")]
    fn set_fill_style(this: mlua::AnyUserData,colour: &Colour4) -> mlua::Result<mlua::AnyUserData> {
        let (red,green,blue,alpha) = colour.to_srgba()?;
        let skia_colour = skia_safe::Color4f::new(red,green,blue,alpha);
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            gfx.fill_style.colour = skia_colour;
        }

        Ok(this)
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