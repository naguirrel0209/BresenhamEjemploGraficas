mod framebuffer;
mod line;
mod bmp;

use framebuffer::Framebuffer;
use line::draw_line;
use bmp::save;

fn main() {

    let mut fb = Framebuffer::new(800,600);

    draw_line(&mut fb,
        100,100,
        700,500,
        0xFF0000);

    draw_line(&mut fb,
        700,100,
        100,500,
        0x00FF00);

    draw_line(&mut fb,
        400,50,
        400,550,
        0x0000FF);

    save("out.bmp",&fb);
}