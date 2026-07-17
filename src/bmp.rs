use std::fs::File;
use std::io::{BufWriter, Write};

use crate::framebuffer::Framebuffer;

pub fn save(filename: &str, framebuffer: &Framebuffer) {
    let mut file = BufWriter::new(
        File::create(filename)
            .expect("No se pudo crear el archivo BMP"),
    );

    let width = framebuffer.width as u32;
    let height = framebuffer.height as u32;

    let row_padding = (4 - (width * 3) % 4) % 4;

    let pixel_data_size = (width * 3 + row_padding) * height;
    let file_size = 54 + pixel_data_size;

    file.write_all(b"BM").unwrap(); // Firma

    file.write_all(&(file_size as u32).to_le_bytes()).unwrap();

    file.write_all(&0u16.to_le_bytes()).unwrap();
    file.write_all(&0u16.to_le_bytes()).unwrap();

    file.write_all(&54u32.to_le_bytes()).unwrap();

    file.write_all(&40u32.to_le_bytes()).unwrap(); // tamaño header

    file.write_all(&(width as i32).to_le_bytes()).unwrap();
    file.write_all(&(height as i32).to_le_bytes()).unwrap();

    file.write_all(&1u16.to_le_bytes()).unwrap(); // planos

    file.write_all(&24u16.to_le_bytes()).unwrap(); // 24 bits

    file.write_all(&0u32.to_le_bytes()).unwrap(); // sin compresión

    file.write_all(&(pixel_data_size as u32).to_le_bytes())
        .unwrap();

    file.write_all(&0i32.to_le_bytes()).unwrap(); // resolución X
    file.write_all(&0i32.to_le_bytes()).unwrap(); // resolución Y

    file.write_all(&0u32.to_le_bytes()).unwrap(); // colores usados
    file.write_all(&0u32.to_le_bytes()).unwrap(); // colores importantes

    for y in (0..framebuffer.height).rev() {
        for x in 0..framebuffer.width {
            let color = framebuffer.pixels[y * framebuffer.width + x];

            let r = ((color >> 16) & 0xFF) as u8;
            let g = ((color >> 8) & 0xFF) as u8;
            let b = (color & 0xFF) as u8;

            // BMP usa BGR
            file.write_all(&[b, g, r]).unwrap();
        }

        // Padding
        for _ in 0..row_padding {
            file.write_all(&[0]).unwrap();
        }
    }

    file.flush().unwrap();
}