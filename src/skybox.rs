use crate::framebuffer::Framebuffer;

pub struct Skybox {
    width: usize,
    height: usize,
    num_stars: usize,
}

impl Skybox {
    pub fn new(width: usize, height: usize, num_stars: usize) -> Self {
        Self {
            width,
            height,
            num_stars,
        }
    }

    /// Dibuja el fondo de estrellas en el framebuffer.
    /// Asume que `framebuffer.clear()` ya se llamó y el buffer tiene el color de fondo.
    pub fn render(&self, framebuffer: &mut Framebuffer) {
        let w = self.width as u32;
        let h = self.height as u32;

        // Pequeño generador pseudoaleatorio determinista
        // para que las estrellas estén siempre en las mismas posiciones.
        for i in 0..self.num_stars {
            let mut seed = (i as u32).wrapping_mul(1664525).wrapping_add(1013904223);

            let x = (seed % w) as usize;
            seed = seed
                .wrapping_mul(1664525)
                .wrapping_add(1013904223);
            let y = (seed % h) as usize;

            if x < framebuffer.width && y < framebuffer.height {
                let index = y * framebuffer.width + x;
                // Estrella blanca
                framebuffer.buffer[index] = 0xFFFFFF;
                // No tocamos el zbuffer: se queda en INFINITY,
                // así los objetos se pueden dibujar encima sin problema.
            }
        }
    }
}