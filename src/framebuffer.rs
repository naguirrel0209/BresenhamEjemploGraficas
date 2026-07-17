pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0xFFFFFF; width * height],
        }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0
            && y >= 0
            && x < self.width as i32
            && y < self.height as i32
        {
            let index = y as usize * self.width + x as usize;
            self.pixels[index] = color;
        }
    }
}