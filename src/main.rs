use nalgebra_glm::{Vec3, Mat4};
use minifb::{Key, Window, WindowOptions};
use std::time::Duration;
use std::f32::consts::PI;

mod framebuffer;
mod triangle;
mod line;
mod vertex;
mod obj;
mod color;
mod fragment;
mod shaders;
mod camera;
mod skybox;

use framebuffer::Framebuffer;
use vertex::Vertex;
use obj::Obj;
use triangle::triangle;
use shaders::vertex_shader;
use camera::Camera;
use skybox::Skybox;

pub struct Uniforms {
    pub model_matrix: Mat4,
}

fn create_model_matrix(translation: Vec3, scale: f32, rotation: Vec3) -> Mat4 {
    let (sin_x, cos_x) = rotation.x.sin_cos();
    let (sin_y, cos_y) = rotation.y.sin_cos();
    let (sin_z, cos_z) = rotation.z.sin_cos();

    let rotation_matrix_x = Mat4::new(
        1.0,  0.0,    0.0,   0.0,
        0.0,  cos_x, -sin_x, 0.0,
        0.0,  sin_x,  cos_x, 0.0,
        0.0,  0.0,    0.0,   1.0,
    );

    let rotation_matrix_y = Mat4::new(
        cos_y,  0.0,  sin_y, 0.0,
        0.0,    1.0,  0.0,   0.0,
        -sin_y, 0.0,  cos_y, 0.0,
        0.0,    0.0,  0.0,   1.0,
    );

    let rotation_matrix_z = Mat4::new(
        cos_z, -sin_z, 0.0, 0.0,
        sin_z,  cos_z, 0.0, 0.0,
        0.0,    0.0,  1.0, 0.0,
        0.0,    0.0,  0.0, 1.0,
    );

        // Rotación fija: girar el modelo 90° sobre Y para que mire hacia la cámara
    let (fix_sin, fix_cos) = (std::f32::consts::FRAC_PI_2).sin_cos(); // PI/2
    let fix_y = Mat4::new(
        fix_cos, 0.0,  fix_sin, 0.0,
        0.0,     1.0,  0.0,     0.0,
        -fix_sin,0.0,  fix_cos, 0.0,
        0.0,     0.0,  0.0,     1.0,
    );

    // Rotación controlada por la cámara:
    //   - primero yaw (Y)
    //   - luego pitch (X)
    // (la Z la dejamos en 0 por ahora)
    let rotation_matrix_yx = rotation_matrix_y * rotation_matrix_x;

    // Rotación final = rotación fija para el modelo * rotación de la cámara
    let rotation_matrix = fix_y * rotation_matrix_yx;

    // Matriz que combina escala uniforme + traslación a pantalla
    let transform_matrix = Mat4::new(
        scale, 0.0,   0.0,   translation.x,
        0.0,   scale, 0.0,   translation.y,
        0.0,   0.0,   scale, translation.z,
        0.0,   0.0,   0.0,   1.0,
    );

    // Modelo final: primero rotamos, luego aplicamos escala+traslación
    transform_matrix * rotation_matrix
}

fn render(framebuffer: &mut Framebuffer, uniforms: &Uniforms, vertex_array: &[Vertex]) {
    // Vertex Shader Stage
    let mut transformed_vertices = Vec::with_capacity(vertex_array.len());
    for vertex in vertex_array {
        let transformed = vertex_shader(vertex, uniforms);
        transformed_vertices.push(transformed);
    }

    // Primitive Assembly Stage
    let mut triangles = Vec::new();
    for i in (0..transformed_vertices.len()).step_by(3) {
        if i + 2 < transformed_vertices.len() {
            triangles.push([
                transformed_vertices[i].clone(),
                transformed_vertices[i + 1].clone(),
                transformed_vertices[i + 2].clone(),
            ]);
        }
    }

    // Rasterization Stage
    let mut fragments = Vec::new();
    for tri in &triangles {
        fragments.extend(triangle(&tri[0], &tri[1], &tri[2]));
    }

    // Fragment Processing Stage
    for fragment in fragments {
        let x = fragment.position.x as usize;
        let y = fragment.position.y as usize;
        if x < framebuffer.width && y < framebuffer.height {
            let color = fragment.color.to_hex();
            framebuffer.set_current_color(color);
            framebuffer.point(x, y, fragment.depth);
        }
    }
}

fn main() {
    let window_width = 800;
    let window_height = 600;
    let framebuffer_width = 800;
    let framebuffer_height = 600;
    let frame_delay = Duration::from_millis(16);

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);
    let mut window = Window::new(
        "Spaceship",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    window.set_position(500, 500);
    window.update();

    // Background color
    framebuffer.set_background_color(0xB98CFF);

    // Centro de la pantalla (coordenadas 2D)
    let mut translation = Vec3::new(
        (framebuffer_width as f32) / 2.0,
        (framebuffer_height as f32) / 2.0,
        0.0,
    );

    // Rotación controlada por la cámara (inicialmente 0,0,0)
    let mut rotation = Vec3::new(0.0, 0.0, 0.0);
    let mut scale = 100.0f32;

    let obj = Obj::load("assets/models/Nave.obj").expect("Failed to load obj");
    let vertex_arrays = obj.get_vertex_array();

    // Cámara orbital: empezamos sin yaw/pitch inicial
    let mut camera = Camera::new(300.0);

    let skybox = Skybox::new(framebuffer_width, framebuffer_height, 400);

    while window.is_open() {
        if window.is_key_down(Key::Escape) {
            break;
        }

        handle_input(&window, &mut translation, &mut scale);
        camera.update_input(&window);
        rotation = camera.rotation_vec();

        // 1) Limpiamos el framebuffer con el color de fondo morado
        framebuffer.clear();

        // 2) Dibujamos el skybox (estrellas blancas)
        skybox.render(&mut framebuffer);

        // 3) Dibujamos la nave encima del skybox
        let model_matrix = create_model_matrix(translation, scale, rotation);
        let uniforms = Uniforms { model_matrix };

        framebuffer.set_current_color(0xFFDDDD);
        render(&mut framebuffer, &uniforms, &vertex_arrays);

        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();

        std::thread::sleep(frame_delay);
    }
}

fn handle_input(window: &Window, translation: &mut Vec3, scale: &mut f32) {
    // Mover la nave en pantalla con flechas
    if window.is_key_down(Key::Right) {
        translation.x += 10.0;
    }
    if window.is_key_down(Key::Left) {
        translation.x -= 10.0;
    }
    if window.is_key_down(Key::Up) {
        translation.y -= 10.0;
    }
    if window.is_key_down(Key::Down) {
        translation.y += 10.0;
    }

    // Escala manual adicional con Z / X (si quieres)
    if window.is_key_down(Key::Z) {
        *scale += 2.0;
    }
    if window.is_key_down(Key::X) {
        *scale -= 2.0;
    }
}