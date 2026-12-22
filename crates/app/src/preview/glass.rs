//! Paints lifted layers over a design in the light that falls where they are: on the graphics card,
//! so that they follow the pointer without anything being drawn anew.

use eframe::egui::{self, Pos2, Rect, TextureId};
use eframe::egui_glow::{CallbackFn, Painter, ShaderVersion};
use eframe::glow::{self, HasContext as _};
use std::sync::Arc;

/// A corner of a triangle: place on the screen from -1 to 1, place in the page, place in the lifted
/// picture, and how much shows.
type Corner = [f32; 7];

const VERTEX: &str = "
in vec2 a_at;
in vec2 a_page;
in vec2 a_held;
in float a_shows;
out vec2 v_page;
out vec2 v_held;
out float v_shows;
void main() {
    gl_Position = vec4(a_at, 0.0, 1.0);
    v_page = a_page;
    v_held = a_held;
    v_shows = a_shows;
}";

/// The same sum as `Side::shaded`.
const FRAGMENT: &str = "
uniform sampler2D u_held;
uniform sampler2D u_black;
uniform sampler2D u_grey;
uniform sampler2D u_white;
uniform float u_lit;
uniform float u_soft;
uniform float u_over;
in vec2 v_page;
in vec2 v_held;
in float v_shows;
out vec4 color;
vec3 bend(vec3 x) {
    return mix(((16.0 * x - 12.0) * x + 4.0) * x, sqrt(x), step(0.25, x)) - x;
}
void main() {
    vec4 held = texture(u_held, v_held);
    if (held.a <= 0.0) discard;
    vec3 below = min(held.rgb / held.a, 1.0);
    vec4 field = texture(u_black, v_page);
    vec3 black = field.rgb;
    vec3 rise = mix(texture(u_white, v_page).rgb - black, vec3(1.0 - field.a), u_over);
    vec3 light = u_soft * (texture(u_grey, v_page).rgb - black - rise * 0.50196) / 0.20653;
    vec3 seen = clamp((black + rise * below + light * bend(below)) / max(mix(field.a, 1.0, u_over), 0.004), 0.0, 1.0);
    color = vec4(mix(below, seen, u_lit), 1.0) * held.a * v_shows;
}";

struct Program {
    program: glow::Program,
    array: glow::VertexArray,
    buffer: glow::Buffer,
}

/// The program on the graphics card.
#[derive(Clone)]
pub struct Glass(Arc<Program>);

// The browser has no threads, and elsewhere these are plain numbers.
#[cfg(target_arch = "wasm32")]
unsafe impl Send for Program {}
#[cfg(target_arch = "wasm32")]
unsafe impl Sync for Program {}

/// The pictures that take part. Without black or white the light is left out, without grey only the
/// soft light.
pub struct Panes {
    pub held: TextureId,
    pub greys: [Option<TextureId>; 3],
    /// Instead of the greys: what lies over the layers, to be laid on them as it is.
    pub over: Option<TextureId>,
}

/// A corner before it is brought to the screen.
pub struct Spot {
    pub at: Pos2,
    /// Fractions of the page and of the lifted picture.
    pub page: Pos2,
    pub held: Pos2,
    pub shows: f32,
}

impl Glass {
    /// `None` if the graphics card is too old.
    pub fn new(gl: &glow::Context) -> Option<Glass> {
        let version = ShaderVersion::get(gl);
        if !version.is_new_shader_interface() {
            return None;
        }
        let head = format!("{}{}", version.version_declaration(), if version.is_embedded() { "precision highp float;\n" } else { "" });
        // SAFETY: plain calls in the thread that owns the context.
        match unsafe { build(gl, &head) } {
            Ok(p) => Some(Glass(Arc::new(p))),
            Err(e) => {
                log::warn!("no light on moving layers: {e}");
                None
            }
        }
    }

    /// Triangles to add to a painter whose clip rectangle is `area`.
    pub fn paint(&self, area: Rect, spots: &[Spot], panes: Panes) -> egui::Shape {
        let corner = |s: &Spot| -> Corner {
            let p = (s.at - area.min) / area.size();
            [p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, s.page.x, s.page.y, s.held.x, s.held.y, s.shows]
        };
        let corners: Vec<Corner> = spots.iter().map(corner).collect();
        let program = self.0.clone();
        let draw = CallbackFn::new(move |_, painter| {
            // SAFETY: plain calls in the thread that owns the context; the painter restores its state.
            unsafe { draw(painter, &program, &corners, &panes) }
        });
        egui::PaintCallback { rect: area, callback: Arc::new(draw) }.into()
    }
}

unsafe fn build(gl: &glow::Context, head: &str) -> Result<Program, String> {
    let program = gl.create_program()?;
    let mut shaders = vec![];
    for (kind, text) in [(glow::VERTEX_SHADER, VERTEX), (glow::FRAGMENT_SHADER, FRAGMENT)] {
        let s = gl.create_shader(kind)?;
        gl.shader_source(s, &format!("{head}{text}"));
        gl.compile_shader(s);
        if !gl.get_shader_compile_status(s) {
            return Err(gl.get_shader_info_log(s));
        }
        gl.attach_shader(program, s);
        shaders.push(s);
    }
    let parts = [("a_at", 2), ("a_page", 2), ("a_held", 2), ("a_shows", 1)];
    for (i, (name, _)) in parts.iter().enumerate() {
        gl.bind_attrib_location(program, i as u32, name);
    }
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        return Err(gl.get_program_info_log(program));
    }
    for s in shaders {
        gl.detach_shader(program, s);
        gl.delete_shader(s);
    }
    let (array, buffer) = (gl.create_vertex_array()?, gl.create_buffer()?);
    gl.bind_vertex_array(Some(array));
    gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
    let mut at = 0;
    for (i, (_, n)) in parts.iter().enumerate() {
        gl.vertex_attrib_pointer_f32(i as u32, *n, glow::FLOAT, false, size_of::<Corner>() as i32, at);
        gl.enable_vertex_attrib_array(i as u32);
        at += n * 4;
    }
    gl.bind_vertex_array(None);
    gl.bind_buffer(glow::ARRAY_BUFFER, None);
    Ok(Program { program, array, buffer })
}

unsafe fn draw(painter: &Painter, p: &Program, corners: &[Corner], panes: &Panes) {
    let gl = painter.gl();
    let Some(held) = painter.texture(panes.held) else { return };
    let [black, grey, white] = panes.greys.map(|g| g.and_then(|id| painter.texture(id)));
    let over = panes.over.and_then(|id| painter.texture(id));
    let share = |yes: bool| if yes { 1.0 } else { 0.0 };
    gl.use_program(Some(p.program));
    gl.uniform_1_f32(gl.get_uniform_location(p.program, "u_lit").as_ref(), share(over.is_some() || black.is_some() && white.is_some()));
    gl.uniform_1_f32(gl.get_uniform_location(p.program, "u_over").as_ref(), share(over.is_some()));
    gl.uniform_1_f32(gl.get_uniform_location(p.program, "u_soft").as_ref(), share(grey.is_some()));
    let [black, grey, white] = [over.or(black), grey, white].map(|t| t.unwrap_or(held));
    for (i, (name, texture)) in [("u_held", held), ("u_black", black), ("u_grey", grey), ("u_white", white)].into_iter().enumerate() {
        gl.active_texture(glow::TEXTURE0 + i as u32);
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.uniform_1_i32(gl.get_uniform_location(p.program, name).as_ref(), i as i32);
    }
    gl.bind_vertex_array(Some(p.array));
    gl.bind_buffer(glow::ARRAY_BUFFER, Some(p.buffer));
    let bytes: Vec<u8> = corners.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STREAM_DRAW);
    gl.draw_arrays(glow::TRIANGLES, 0, corners.len() as i32);
    gl.bind_vertex_array(None);
    gl.bind_buffer(glow::ARRAY_BUFFER, None);
}

#[cfg(test)]
mod tests {
    /// The program holds two numbers that `Side::shaded` works out.
    #[test]
    fn light_is_the_same_sum_as_in_core() {
        let half: f64 = 128.0 / 255.0;
        assert!((half - 0.50196).abs() < 1e-5 && (half.sqrt() - half - 0.20653).abs() < 1e-5);
        assert!(super::FRAGMENT.contains("0.50196) / 0.20653"));
    }
}
