use nalgebra_glm as glm;
use glm::{Vec3, Mat4};
use minifb::{Window, MouseMode, MouseButton, Key};

pub struct Camera {
    // Ángulos de la cámara en coordenadas esféricas
    yaw: f32,           // rotación horizontal (alrededor de Y)
    pitch: f32,         // rotación vertical (alrededor de X)
    dist: f32,          // distancia al target

    // Parámetros de control
    mouse_sense: f32,   // sensibilidad del mouse
    pitch_limit: f32,   // límite máximo de pitch en radianes
    last_mouse: Option<(f32, f32)>, // última posición del mouse

    // Límites de zoom
    pub dist_min: f32,
    pub dist_max: f32,
}

impl Camera {
    pub fn new(initial_dist: f32) -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            dist: initial_dist,
            mouse_sense: 0.008,
            // ~1.5 rad ≈ 86°, suficiente para ver casi totalmente arriba/abajo
            pitch_limit: 1.5,
            last_mouse: None,
            dist_min: 200.0,
            dist_max: 5000.0,
        }
    }

    /// Opcional: crear con yaw/pitch inicial (útil para “apuntar” la nave).
    pub fn new_with_angles(initial_dist: f32, yaw: f32, pitch: f32) -> Self {
        let mut c = Self::new(initial_dist);
        c.yaw = yaw;
        c.pitch = pitch;
        c
    }

    #[inline]
    pub fn set_distance(&mut self, d: f32) {
        self.dist = d.clamp(self.dist_min, self.dist_max);
    }

    /// Enfocar un cuerpo de cierto radio (heurística)
    #[inline]
    pub fn frame_radius(&mut self, radius: f32) {
        self.set_distance(radius * 3.8);
        self.last_mouse = None; // evitar “saltos” bruscos
    }

    /// Actualizar yaw/pitch (drag del mouse) y zoom (teclas A/S)
    pub fn update_input(&mut self, window: &Window) {
        // Orbit camera con drag del mouse
        if let Some((mx, my)) = window.get_mouse_pos(MouseMode::Clamp) {
            if window.get_mouse_down(MouseButton::Left) {
                if let Some((px, py)) = self.last_mouse {
                    let dx = mx - px;
                    let dy = my - py;

                    // --- Controles de mouse ---
                    // Horizontal: yaw (gira alrededor de Y)
                    self.yaw += dx * self.mouse_sense;

                    // Vertical: pitch (gira alrededor de X)
                    // y crece hacia abajo en pantalla, por eso usamos -dy:
                    //   - arrastrar hacia ARRIBA -> pitch aumenta -> cámara sube -> ves más la parte de ARRIBA
                    //   - arrastrar hacia ABAJO -> pitch disminuye -> cámara baja -> ves más la parte de ABAJO
                    self.pitch -= dy * self.mouse_sense;

                    // Limitar pitch para no pasar por arriba/abajo completamente
                    let max_pitch = self.pitch_limit;
                    self.pitch = self.pitch.clamp(-max_pitch, max_pitch);
                }
                // Seguimos acumulando la posición del mouse mientras está presionado
                self.last_mouse = Some((mx, my));
            } else {
                // Si no está presionado, solo actualizamos la referencia inicial
                self.last_mouse = Some((mx, my));
            }
        }

        // Zoom con A/S (más cerca / más lejos)
        if window.is_key_down(Key::S) {
            self.dist *= 0.98;
        }
        if window.is_key_down(Key::A) {
            self.dist *= 1.02;
        }
        self.dist = self.dist.clamp(self.dist_min, self.dist_max);
    }

    /// Matriz de vista (la usaremos después para cámara real con planetas)
    pub fn view_matrix(&self, target: Vec3) -> Mat4 {
        let eye = Vec3::new(
            target.x + self.dist * self.pitch.cos() * self.yaw.sin(),
            target.y + self.dist * self.pitch.sin(),
            target.z + self.dist * self.pitch.cos() * self.yaw.cos(),
        );
        let up = Vec3::new(0.0, 1.0, 0.0);
        glm::look_at(&eye, &target, &up)
    }

    /// Devolver (yaw, pitch) si los necesitas
    #[inline]
    pub fn angles(&self) -> (f32, f32) {
        (self.yaw, self.pitch)
    }

    /// Resetear acumulador del mouse (útil si cambias de objetivo)
    #[inline]
    pub fn reset_mouse(&mut self) {
        self.last_mouse = None;
    }

    /// Distancia actual al target
    #[inline]
    pub fn distance(&self) -> f32 {
        self.dist
    }

    /// Posición del ojo en mundo dado un target
    pub fn eye(&self, target: Vec3) -> Vec3 {
        Vec3::new(
            target.x + self.dist * self.pitch.cos() * self.yaw.sin(),
            target.y + self.dist * self.pitch.sin(),
            target.z + self.dist * self.pitch.cos() * self.yaw.cos(),
        )
    }

    /// Por ahora: convertir yaw/pitch a un Vec3 de rotación
    /// que enchufamos a tu model_matrix existente.
    pub fn rotation_vec(&self) -> Vec3 {
        // X = pitch, Y = yaw, Z = 0
        Vec3::new(self.pitch, self.yaw, 0.0)
    }
}