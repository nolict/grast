use crate::Texture;
use std::io::Cursor;
const MAX_SIDE: u32 = 2048;

fn size(w: u32, h: u32) -> Result<(), String> {
    if !w.is_power_of_two() || !h.is_power_of_two() || w > MAX_SIDE || h > MAX_SIDE {
        return Err(format!(
            "expected power-of-two dimensions up to {MAX_SIDE}, got {w}x{h}"
        ));
    }
    Ok(())
}

pub(crate) fn decode(tex: &Texture) -> Result<(u32, u32, Vec<u8>), String> {
    let input = Cursor::new(tex.data.as_ref());
    let (w, h, pixels, channels) = match tex.mime {
        "image/png" => {
            let mut decoder = png::Decoder::new(input);
            decoder.set_transformations(png::Transformations::normalize_to_color8());
            let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
            let info = reader.info();
            size(info.width, info.height)?;
            if info.animation_control.is_some() {
                return Err("animated PNG is unsupported".into());
            }
            let mut raw = vec![0; reader.output_buffer_size().ok_or("PNG too large")?];
            let frame = reader.next_frame(&mut raw).map_err(|e| e.to_string())?;
            (frame.width, frame.height, raw, frame.color_type.samples())
        }
        "image/jpeg" => {
            let mut decoder = jpeg_decoder::Decoder::new(input);
            decoder.set_max_decoding_buffer_size((MAX_SIDE * MAX_SIDE * 4) as usize);
            decoder.read_info().map_err(|e| e.to_string())?;
            let info = decoder.info().ok_or("missing JPEG header")?;
            let (w, h) = (u32::from(info.width), u32::from(info.height));
            size(w, h)?;
            let channels = match info.pixel_format {
                jpeg_decoder::PixelFormat::RGB24 => 3,
                jpeg_decoder::PixelFormat::L8 => 1,
                _ => return Err("expected RGB or grayscale JPEG".into()),
            };
            (w, h, decoder.decode().map_err(|e| e.to_string())?, channels)
        }
        _ => return Err("expected PNG or JPEG".into()),
    };
    if pixels.len() != (w * h) as usize * channels {
        return Err("invalid pixel count".into());
    }
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for pixel in pixels.chunks_exact(channels) {
        bgra.extend(match *pixel {
            [v] => [v, v, v, 255],
            [v, a] => [v, v, v, a],
            [r, g, b] => [b, g, r, 255],
            [r, g, b, a] => [b, g, r, a],
            _ => return Err("unsupported channels".into()),
        });
    }
    Ok((w, h, bgra))
}
