use mlua::ExternalError;
use skia_safe::Font;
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

pub struct FillStyle {
    pub colour: skia_safe::Color4f
}

pub struct StrokeStyle {
    pub colour: skia_safe::Color4f,
    pub stroke_width: f32,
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
                colour: skia_safe::Color4f::new(0.5,0.5,0.5,1.0)
            },

            stroke_style: StrokeStyle {
                colour: skia_safe::Color4f::new(0.2,0.2,0.2,1.0),
                stroke_width: 2.0,
            }
        })
    }

    #[lua(name="Clear")]
    pub fn clear(this: mlua::AnyUserData, clear_colour: &Colour4) -> mlua::Result<mlua::AnyUserData> {

        let (red,green,blue,alpha) = clear_colour.to_srgba()?;

        let skia_colour = skia_safe::Color4f::new(red,green,blue,alpha);
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            gfx.surface.canvas().clear(skia_colour);
        }
        
        Ok(this)
    }

    // shapes

    #[lua(name="Circle")]
    fn circle(this: mlua::AnyUserData,position: mlua::Vector,radius: f32) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
        
            let mut fill_paint = skia_safe::Paint::default();
            fill_paint.set_anti_alias(true);
            fill_paint.set_color(gfx.fill_style.colour.to_color());
            fill_paint.set_style(skia_safe::PaintStyle::Fill);

            let mut stroke_paint = skia_safe::Paint::default();
            stroke_paint.set_anti_alias(true);
            stroke_paint.set_color(gfx.stroke_style.colour.to_color());
            stroke_paint.set_stroke_width(gfx.stroke_style.stroke_width);
            stroke_paint.set_style(skia_safe::PaintStyle::Stroke);

            gfx.surface.canvas().draw_circle((position.x(),position.y()), radius, &fill_paint);
            gfx.surface.canvas().draw_circle((position.x(),position.y()), radius, &stroke_paint);
        }
       
        Ok(this)
    }

    #[lua(name="Rect")]
    fn rect(this: mlua::AnyUserData,position: mlua::Vector,size: mlua::Vector) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
        
            let mut fill_paint = skia_safe::Paint::default();
            fill_paint.set_anti_alias(true);
            fill_paint.set_color(gfx.fill_style.colour.to_color());
            fill_paint.set_style(skia_safe::PaintStyle::Fill);

            let mut stroke_paint = skia_safe::Paint::default();
            stroke_paint.set_anti_alias(true);
            stroke_paint.set_color(gfx.stroke_style.colour.to_color());
            stroke_paint.set_stroke_width(gfx.stroke_style.stroke_width);
            stroke_paint.set_style(skia_safe::PaintStyle::Stroke);

            gfx.surface.canvas().draw_rect(skia_safe::Rect::from_xywh(position.x(),position.y(),size.x(),size.y()), &fill_paint);
            gfx.surface.canvas().draw_rect(skia_safe::Rect::from_xywh(position.x(),position.y(),size.x(),size.y()), &stroke_paint);
        }
       
        Ok(this)
    }

    #[lua(name="Line")]
    fn line(this: mlua::AnyUserData,position_0: mlua::Vector,position_1: mlua::Vector) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
        
            let mut paint = skia_safe::Paint::default();
            paint.set_anti_alias(true);
            paint.set_color(gfx.stroke_style.colour.to_color());
            paint.set_stroke_width(gfx.stroke_style.stroke_width);
            paint.set_stroke_cap(skia_safe::PaintCap::Round);
            paint.set_style(skia_safe::PaintStyle::Fill);

            gfx.surface.canvas().draw_line((position_0.x(),position_0.y()),(position_1.x(),position_1.y()),&paint);
        }
       
        Ok(this)
    }
    
    #[lua(name="DrawImage")]
    fn draw_image(this: mlua::AnyUserData,image: &vara_media::Image,position: mlua::Vector,size: Option<mlua::Vector>) -> mlua::Result<mlua::AnyUserData> {
        let colour_space = skia_safe::ColorSpace::new_srgb_linear();
        let image_info = skia_safe::ImageInfo::new(
            (image.width as i32,image.height as i32),
            skia_safe::ColorType::RGBAF32,
            skia_safe::AlphaType::Premul,
            colour_space
        );

        let row_bytes = image.width as usize * 4  * std::mem::size_of::<f32>();

        let bytes = bytemuck::cast_slice(&image.data);
        let skia_image = skia_safe::images::raster_from_data(
            &image_info, 
            skia_safe::Data::new_copy(bytes), 
            row_bytes
        ).ok_or_else(|| "Failed to create skia image".into_lua_err())?;

        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
    
            if let Some(size) = size {
                gfx.surface.canvas().draw_image_rect(
                    skia_image,
                    None,
                    skia_safe::Rect::from_xywh(position.x(),position.y(),size.x(),size.y()),
                    &skia_safe::Paint::default()
                );
            } else {
                gfx.surface.canvas().draw_image(
                    skia_image,
                    (position.x(),position.y()),
                    Some(&skia_safe::Paint::default())
                );
            }
          
        }


        Ok(this)
    }

    #[lua(name="Text")]
    fn text(this: mlua::AnyUserData,text: String,position: mlua::Vector,font_size: Option<f32>) -> mlua::Result<mlua::AnyUserData> {
        let font_mgr = skia_safe::FontMgr::default();

        let typeface = font_mgr.match_family_style("Arial", skia_safe::FontStyle::normal())
            .ok_or_else(|| "failed to load typeface".into_lua_err())?;
        
        let font = Font::from_typeface(typeface,font_size.unwrap_or(18.0));

        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;

            let mut fill_paint = skia_safe::Paint::default();
            fill_paint.set_anti_alias(true);
            fill_paint.set_color(gfx.fill_style.colour.to_color());
            fill_paint.set_style(skia_safe::PaintStyle::Fill);

            let mut stroke_paint = skia_safe::Paint::default();
            stroke_paint.set_anti_alias(true);
            stroke_paint.set_color(gfx.stroke_style.colour.to_color());
            stroke_paint.set_stroke_width(gfx.stroke_style.stroke_width);
            stroke_paint.set_style(skia_safe::PaintStyle::Stroke);

            gfx.surface.canvas().draw_str(&text,(position.x(),position.y()),&font,&fill_paint);
            gfx.surface.canvas().draw_str(&text,(position.x(),position.y()),&font,&stroke_paint);            
        }

        Ok(this)
    }

    // canvas sate
    #[lua(name="SaveState")]
    fn save_state(this: mlua::AnyUserData) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            gfx.surface.canvas().save();
        }
        Ok(this)
    }

    #[lua(name="RestoreState")]
    fn restore_state(this: mlua::AnyUserData) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            gfx.surface.canvas().restore();
        }
        Ok(this)
    }

    #[lua(name="ClipRect")]
    fn clip_rect(this: mlua::AnyUserData,position: mlua::Vector,size: mlua::Vector) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut gfx = this.borrow_mut::<GraphicsContext>()?;
            gfx.surface.canvas().clip_rect(
                &skia_safe::Rect::from_xywh(position.x(), position.y(), size.x(), size.y()),
                skia_safe::ClipOp::Intersect,
                true
            );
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