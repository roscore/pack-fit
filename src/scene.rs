use pack_fit::{Point, State};
use std::f32::consts::{FRAC_PI_2, TAU};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d as Draw, HtmlCanvasElement, WebGl2RenderingContext as Gl};

type V = [f32; 3];
fn vec(p: Point) -> V {
    p.map(|x| x as f32)
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    add(a, mul(b, -1.))
}
fn mul(a: V, t: f32) -> V {
    a.map(|x| x * t)
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V) -> V {
    mul(a, 1. / dot(a, a).sqrt().max(0.0001))
}
const COLORS: [u32; 8] = [
    0x9280ff, 0xff955c, 0x45c8dc, 0xffca55, 0x55e5a0, 0x609cff, 0xf078ae, 0xb9c5d6,
];

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Orbit,
    Top,
    Side,
}
pub struct Camera {
    pub view: View,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            view: View::Orbit,
            yaw: 0.60,
            pitch: 0.70,
            zoom: 1.,
        }
    }
}
// A sum-only rule has no unique box. Preserve the bag's aspect ratio.
fn sizer(s: &State) -> V {
    if s.total == 0 {
        vec(s.limits)
    } else {
        mul(
            vec(s.outside()),
            s.total as f32 / pack_fit::sum(s.outside()) as f32,
        )
    }
}

struct Lens {
    right: V,
    down: V,
    front: V,
    center: V,
    scale: f32,
    w: f32,
    h: f32,
    eye: f32,
}
impl Lens {
    fn new(s: &State, c: &Camera, w: f32, h: f32) -> Self {
        let (yaw, pitch) = match c.view {
            View::Orbit => (c.yaw, c.pitch),
            View::Top => (0., FRAC_PI_2),
            View::Side => (0., 0.),
        };
        let (a, b) = yaw.sin_cos();
        let (u, v) = pitch.sin_cos();
        let right = [b, -a, 0.];
        let down = [a * u, b * u, -v];
        let front = [a * v, b * v, u];
        let bag = vec(s.outside());
        let limits = sizer(s);
        let size = std::array::from_fn(|i| bag[i].max(limits[i]));
        let center = mul(size, 0.5);
        let span = |axis: V| dot(axis.map(f32::abs), size);
        let margin = if c.view == View::Orbit {
            if w < 430. {
                25.
            } else {
                52.
            }
        } else {
            72.
        };
        let scale = ((w - 82.) / span(right))
            .min((h - margin) / span(down))
            .max(0.01)
            * c.zoom;
        let eye = if c.view == View::Orbit {
            dot(size, size).sqrt() * 3.8
        } else {
            1e8
        };
        Self {
            right,
            down,
            front,
            center,
            scale,
            w,
            h,
            eye,
        }
    }
    fn project(&self, p: V) -> [f32; 4] {
        let d = sub(p, self.center);
        let z = dot(d, self.front);
        let q = 1. - z / self.eye;
        [
            self.w * 0.5 + dot(d, self.right) * self.scale / q,
            self.h * 0.5 + dot(d, self.down) * self.scale / q,
            z,
            q,
        ]
    }
    fn ray(&self, x: f32, y: f32) -> (V, V) {
        let offset = add(
            mul(self.right, (x - self.w * 0.5) / self.scale),
            mul(self.down, (y - self.h * 0.5) / self.scale),
        );
        (
            add(self.center, offset),
            sub(self.front, mul(offset, 1. / self.eye)),
        )
    }
    fn hit(&self, s: &State, x: f32, y: f32) -> Option<usize> {
        let (o, d) = self.ray(x, y);
        s.items
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                let p = vec(t.pos?);
                let end = add(p, vec(t.size()));
                let (mut near, mut far) = (-1e6_f32, 1e6_f32);
                for k in 0..3 {
                    if d[k].abs() < 1e-6 {
                        if o[k] < p[k] || o[k] > end[k] {
                            return None;
                        }
                        continue;
                    }
                    let a = (p[k] - o[k]) / d[k];
                    let b = (end[k] - o[k]) / d[k];
                    near = near.max(a.min(b));
                    far = far.min(a.max(b));
                }
                (near <= far).then_some((i, far))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }
    fn plane(&self, x: f32, y: f32, axis: usize, value: f32) -> V {
        let (o, d) = self.ray(x, y);
        add(o, mul(d, (value - o[axis]) / d[axis]))
    }
}

fn setup(canvas: &HtmlCanvasElement) -> Option<Gl> {
    let gl = canvas.get_context("webgl2").ok()??.dyn_into::<Gl>().ok()?;
    let program = gl.create_program()?;
    for (kind, src) in [
        (
            Gl::VERTEX_SHADER,
            r#"#version 300 es
 layout(location=0) in vec4 pos;
 layout(location=1) in vec4 color;
 layout(location=2) in vec3 delta;
 out vec4 tint;
 out vec3 excess;
 void main(){gl_Position=pos; tint=color; excess=delta;}"#,
        ),
        (
            Gl::FRAGMENT_SHADER,
            r#"#version 300 es
 precision highp float;
 in vec4 tint;
 in vec3 excess;
 out vec4 frag;
 void main(){
 frag=tint;
 if(any(greaterThan(excess,vec3(.1)))) frag=vec4(mix(tint.rgb,vec3(1.,.09,.18),.76),max(.62,tint.a));
 }"#,
        ),
    ] {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(&shader, src);
        gl.compile_shader(&shader);
        if !gl
            .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
            .as_bool()?
        {
            return None;
        }
        gl.attach_shader(&program, &shader);
    }
    gl.link_program(&program);
    if !gl
        .get_program_parameter(&program, Gl::LINK_STATUS)
        .as_bool()?
    {
        return None;
    }
    gl.use_program(Some(&program));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    for (i, len, offset) in [(0, 4, 0), (1, 4, 16), (2, 3, 32)] {
        gl.enable_vertex_attrib_array(i);
        gl.vertex_attrib_pointer_with_i32(i, len, Gl::FLOAT, false, 44, offset);
    }
    gl.enable(Gl::DEPTH_TEST);
    gl.enable(Gl::BLEND);
    gl.blend_func_separate(
        Gl::SRC_ALPHA,
        Gl::ONE_MINUS_SRC_ALPHA,
        Gl::ONE,
        Gl::ONE_MINUS_SRC_ALPHA,
    );
    Some(gl)
}

struct Mesh<'a> {
    data: Vec<f32>,
    lens: &'a Lens,
    limits: V,
}
impl Mesh<'_> {
    fn vertex(&mut self, p: V, n: V, c: u32, a: f32) {
        let l = self.lens;
        let [x, y, z, q] = l.project(p);
        let light = 0.57 + 0.40 * dot(n, [-0.31, 0.45, 0.84]).max(0.) + 0.14 * n[2];
        let spec = 0.34
            * dot(unit(add(l.front, [-0.31, 0.45, 0.84])), n)
                .max(0.)
                .powi(24);
        let channel = |v: u32| {
            (v & 255) as f32 / 255. * light * (0.87 + 0.13 * (p[2] / 100.).clamp(0., 1.)) + spec
        };
        self.data.extend([
            (2. * x / l.w - 1.) * q,
            (1. - 2. * y / l.h) * q,
            -z / 5000.,
            q,
            channel(c >> 16),
            channel(c >> 8),
            channel(c),
            a,
        ]);
        self.data.extend(sub(p, self.limits));
    }
    fn block(&mut self, p: V, d: V, r: f32, c: u32) {
        self.rounded(p, d, r, c, 1.)
    }
    // Project a grid on each face onto the rounded shell of an inset box.
    fn rounded(&mut self, p: V, d: V, r: f32, c: u32, alpha: f32) {
        let r = d.into_iter().fold(r, |r, x| r.min(x * 0.49));
        if r <= 0. {
            return;
        }
        let half = mul(d, 0.5);
        let inner = half.map(|x| x - r);
        for k in 0..3 {
            for sign in [-1., 1.] {
                let face = |i: usize, j: usize| {
                    let mut v = half;
                    v[k] *= sign;
                    for (a, t) in [((k + 1) % 3, i), ((k + 2) % 3, j)] {
                        v[a] = [-half[a], -inner[a], inner[a], half[a]][t];
                    }
                    let q: V = std::array::from_fn(|i| v[i].clamp(-inner[i], inner[i]));
                    let n = unit(sub(v, q));
                    (add(add(p, half), add(q, mul(n, r))), n)
                };
                for i in 0..3 {
                    for j in 0..3 {
                        let b = [
                            face(i, j),
                            face(i + 1, j),
                            face(i + 1, j + 1),
                            face(i, j + 1),
                        ];
                        for t in [0, 1, 2, 0, 2, 3] {
                            self.vertex(b[t].0, b[t].1, c, alpha)
                        }
                    }
                }
            }
        }
    }
    fn wheel(&mut self, p: V, r: f32, width: f32, color: u32) {
        let v = |i: usize| {
            let (a, b) = (TAU * i as f32 / 24.).sin_cos();
            [a, 0., b]
        };
        for i in 0..24 {
            let a = v(i);
            let b = v(i + 1);
            let q = add(p, [0., width, 0.]);
            for (o, n) in [(p, a), (q, a), (p, b), (p, b), (q, a), (q, b)] {
                self.vertex(add(o, mul(n, r)), n, color, 1.)
            }
            for (o, k) in [(p, -1.), (q, 1.)] {
                for t in [o, add(o, mul(a, r)), add(o, mul(b, r))] {
                    self.vertex(t, [0., k, 0.], color, 1.)
                }
            }
        }
    }
    fn paint(&mut self, s: &State, gl: &Gl) {
        let [x, y, z] = vec(s.inside());
        let dark = 0x25374a;
        let silver = 0x91a8bd;
        self.block([0., 0., -4.], [x, y, 9.], 4., dark);
        for i in 1..10 {
            self.block(
                [7., y * i as f32 / 10., 4.],
                [x - 14., 4., 3.],
                1.,
                0x49617b,
            )
        }
        for t in &s.items {
            let Some(pos) = t.pos else { continue };
            let [a, b, h] = vec(pos);
            let [l, w, d] = vec(t.size());
            let c = COLORS[t.kind];
            let top = h + d;
            let pad = 3.0_f32.min(d * 0.15);
            self.block(
                [a + pad, b + pad, h + pad],
                [l - 2. * pad, w - 2. * pad, d - 2. * pad],
                13.,
                c,
            );
            let shadow = (c & 0xfefefe) >> 1;
            if l > 55. && w > 55. && d > 30. {
                self.block(
                    [a + 2., b + 2., h + d * 0.69],
                    [l - 4., w - 4., 3.],
                    1.,
                    shadow,
                );
                self.block(
                    [a + l * 0.22, b + w - 4., h + d * 0.69 - 12.],
                    [7., 5., 16.],
                    2.,
                    0xe7edf6,
                );
                match t.kind {
                    0 => {
                        for i in 0..5 {
                            self.block(
                                [a + 18., b + 19. + (w - 42.) * i as f32 / 4., top - 6.],
                                [l - 36., 6., 5.],
                                2.,
                                0x7460e0,
                            )
                        }
                        for f in [0.19, 0.77] {
                            self.block(
                                [a + l * f, b + 1., h + 5.],
                                [12., w - 2., d - 5.],
                                4.,
                                0x5946b6,
                            );
                            self.block(
                                [a + l * f - 2., b + w * 0.55, top - 2.],
                                [16., 15., 4.],
                                2.,
                                0x392e7a,
                            )
                        }
                    }
                    1 => {
                        self.block(
                            [a + 13., b + w * 0.48, top - 5.],
                            [l - 26., 5., 4.],
                            2.,
                            0xd56930,
                        );
                        for i in 0..3 {
                            self.block(
                                [a + l * 0.6 + 8. * i as f32, b + w * 0.4, top - 4.],
                                [4., w * 0.2, 4.],
                                2.,
                                0xffdbb7,
                            )
                        }
                    }
                    2 => {
                        self.block(
                            [a + l * 0.3, b + w * 0.38, top - 3.],
                            [l * 0.4, w * 0.24, 4.],
                            2.,
                            0x278aab,
                        );
                        self.block(
                            [a + l * 0.34, b + w * 0.42, top - 2.],
                            [l * 0.32, w * 0.16, 5.],
                            2.,
                            0x6ae6f1,
                        );
                    }
                    3 => {
                        for f in [0.32, 0.61] {
                            self.block(
                                [a + l * f, b + w * 0.23, top - 4.],
                                [9., w * 0.54, 4.],
                                2.,
                                0xae7025,
                            )
                        }
                        self.block(
                            [a + l * 0.32, b + w * 0.34, top - 2.],
                            [l * 0.29 + 9., w * 0.32, 6.],
                            3.,
                            0x674a30,
                        );
                    }
                    _ => {}
                }
            } else if t.kind == 4 {
                for i in 0..4 {
                    self.block(
                        [a + l * 0.2 + 5. * i as f32, b + w * 0.4, top - 3.],
                        [3., 7., 2.],
                        1.,
                        0x136d55,
                    )
                }
            }
        }
        if s.wheels {
            for b in [y * 0.12, y * 0.88] {
                for h in [z * 0.18, z * 0.82] {
                    self.block([x - 7., b - 10., h - 9.], [20., 20., 18.], 4., dark);
                    self.wheel([x + 16., b - 9., h], 14., 18., 0x15202e);
                    self.wheel([x + 16., b - 10., h], 9., 20., silver);
                    self.wheel([x + 16., b - 11., h], 5., 22., dark);
                }
            }
        }
        if x > 80. && z > 35. {
            for a in [x * 0.36, x * 0.64] {
                self.block([a - 8., y - 2., z * 0.4], [16., 15., 17.], 4., silver)
            }
            self.block(
                [x * 0.36 - 8., y + 7., z * 0.4],
                [x * 0.28 + 16., 11., 17.],
                5.,
                dark,
            );
        }
        for h in [0., z - 8.] {
            for b in [0., y - 6.] {
                self.block([0., b, h], [x, 6., 7.], 3., 0x7da6bc)
            }
            for a in [0., x - 6.] {
                self.block([a, 0., h], [6., y, 7.], 3., 0xa3c8d8)
            }
        }
        for a in [0., x - 7.] {
            for b in [0., y - 7.] {
                self.block([a, b, 0.], [7., 7., z], 3., 0x66889e);
                for h in [0., z - 15.] {
                    self.block([a - 2., b - 2., h], [11., 11., 15.], 3., dark)
                }
            }
        }
        let opaque = self.data.len() as i32 / 11;
        for b in [0., y - 2.] {
            self.rounded([0., b, 0.], [x, 2., z], 1., 0x68b5da, 0.14)
        }
        for a in [0., x - 2.] {
            self.rounded([a, 0., 0.], [2., y, z], 1., 0x8cc8ec, 0.16)
        }
        gl.viewport(0, 0, gl.drawing_buffer_width(), gl.drawing_buffer_height());
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.buffer_data_with_array_buffer_view(
            Gl::ARRAY_BUFFER,
            &web_sys::js_sys::Float32Array::from(self.data.as_slice()),
            Gl::DYNAMIC_DRAW,
        );
        gl.draw_arrays(Gl::TRIANGLES, 0, opaque);
        gl.depth_mask(false);
        gl.draw_arrays(Gl::TRIANGLES, opaque, self.data.len() as i32 / 11 - opaque);
        gl.depth_mask(true);
    }
}
pub struct Scene {
    canvas: HtmlCanvasElement,
    overlay: HtmlCanvasElement,
    gl: Option<Gl>,
    ctx: Draw,
    pub camera: Camera,
}
impl Scene {
    pub fn new(canvas: HtmlCanvasElement, overlay: HtmlCanvasElement) -> Self {
        let gl = setup(&canvas);
        let ctx = overlay.get_context("2d").unwrap().unwrap().unchecked_into();
        let mut scene = Self {
            canvas,
            overlay,
            gl,
            ctx,
            camera: Camera::default(),
        };
        scene.reset();
        scene
    }
    pub fn fallback(&self) -> bool {
        self.gl.as_ref().is_none_or(Gl::is_context_lost)
    }
    pub fn reset(&mut self) {
        self.camera = Camera::default();
        if self.fallback() {
            self.camera.view = View::Top
        }
    }
    fn lens(&self, s: &State) -> Lens {
        Lens::new(
            s,
            &self.camera,
            self.overlay.client_width() as f32,
            self.overlay.client_height() as f32,
        )
    }
    pub fn hit(&self, s: &State, x: f32, y: f32) -> Option<usize> {
        self.lens(s).hit(s, x, y)
    }
    pub fn drag(
        &self,
        s: &mut State,
        i: usize,
        start: Point,
        from: [f32; 2],
        to: [f32; 2],
    ) -> bool {
        let l = self.lens(s);
        let axis = if self.camera.view == View::Side { 1 } else { 2 };
        let h = (start[axis] + s.items[i].size()[axis]) as f32;
        let dist = sub(
            l.plane(to[0], to[1], axis, h),
            l.plane(from[0], from[1], axis, h),
        );
        let mut p = start;
        for k in 0..3 {
            if k != axis {
                p[k] = (p[k] as f32 + dist[k])
                    .round()
                    .clamp(0., (s.inside()[k] - s.items[i].size()[k]) as f32)
                    as u32;
            }
        }
        s.place(i, p)
    }
    pub fn draw(&mut self, s: &State, selected: Option<usize>) {
        if self.fallback() && self.camera.view == View::Orbit {
            self.reset()
        }
        let l = self.lens(s);
        let c = &self.ctx;
        let ratio = web_sys::window()
            .unwrap()
            .device_pixel_ratio()
            .clamp(1.5, 3.);
        for el in [&self.canvas, &self.overlay] {
            let (w, h) = ((l.w as f64 * ratio) as u32, (l.h as f64 * ratio) as u32);
            if el.width() != w || el.height() != h {
                el.set_width(w);
                el.set_height(h)
            }
        }
        let _ = c.set_transform(ratio, 0., 0., ratio, 0., 0.);
        c.clear_rect(0., 0., l.w as f64, l.h as f64);
        let size = vec(s.outside());
        let limits = sizer(s);
        let xy = |p| {
            let [x, y, ..] = l.project(p);
            (x as f64, y as f64)
        };
        if let Some(gl) = self.gl.as_ref().filter(|_| !self.fallback()) {
            Mesh {
                data: Vec::new(),
                lens: &l,
                limits,
            }
            .paint(s, gl);
        } else {
            let rect = |p: V, d: V, color: &str| {
                let (a, b) = xy(p);
                let (x, y) = xy(add(p, d));
                c.set_fill_style_str(color);
                c.fill_rect(a, b, x - a, y - b);
                c.set_stroke_style_str("#172331");
                c.stroke_rect(a, b, x - a, y - b);
            };
            rect([0.; 3], size, "#354763");
            rect([0.; 3], vec(s.inside()), "#192535");
            let mut items: Vec<_> = s
                .items
                .iter()
                .filter_map(|t| Some((vec(t.pos?), vec(t.size()), t.kind)))
                .collect();
            items.sort_by(|a, b| dot(a.0, l.front).total_cmp(&dot(b.0, l.front)));
            for (p, d, k) in items {
                rect(p, d, &format!("#{:06x}", COLORS[k]))
            }
            for k in 0..3 {
                if size[k] > limits[k] {
                    let mut p = [0.; 3];
                    p[k] = limits[k];
                    rect(p, sub(size, p), "#ff304788")
                }
            }
        }
        let dashed = web_sys::js_sys::Array::new();
        dashed.push(&5.into());
        dashed.push(&5.into());
        let _ = c.set_line_dash(&dashed);
        let outline = |p: V, d: V, color: &str| {
            c.set_stroke_style_str(color);
            c.begin_path();
            for k in 0..3 {
                for i in 0..4 {
                    let mut a = p;
                    for j in 1..=2 {
                        if i & (1 << (j - 1)) != 0 {
                            a[(k + j) % 3] += d[(k + j) % 3]
                        }
                    }
                    let (x, y) = xy(a);
                    c.move_to(x, y);
                    a[k] += d[k];
                    let (x, y) = xy(a);
                    c.line_to(x, y);
                }
            }
            c.stroke()
        };
        c.set_line_width(1.2);
        outline([0.; 3], limits, "#bbdcf19c");
        let _ = c.set_line_dash(&web_sys::js_sys::Array::new());
        if let Some(t) = selected.and_then(|i| s.items.get(i)) {
            if let Some(p) = t.pos {
                c.set_line_width(2.);
                outline(vec(p), vec(t.size()), "#ebff95")
            }
        }
        // Choose the outermost projected edge for each dimension.
        c.set_text_align("center");
        c.set_font("bold 12px Segoe UI, sans-serif");
        for k in 0..3 {
            let mut v = [0.; 3];
            v[k] = size[k];
            let (mut a, mut b) = (l.center, l.center);
            let mut best = 0.;
            for i in 0..4 {
                let mut p = [0.; 3];
                for j in 1..=2 {
                    if i & (1 << (j - 1)) != 0 {
                        p[(k + j) % 3] = size[(k + j) % 3]
                    }
                }
                let (x, y) = xy(p);
                let (u, w) = xy(add(p, v));
                let score =
                    ((u - x) * (y - l.h as f64 / 2.) - (w - y) * (x - l.w as f64 / 2.)).abs();
                if score > best {
                    best = score;
                    a = p;
                    b = add(p, v)
                }
            }
            let (x, y) = xy(a);
            let (u, w) = xy(b);
            let len = (x - u).hypot(y - w);
            if len < 42. {
                continue;
            }
            let mut nx = (y - w) / len;
            let mut ny = (u - x) / len;
            if nx * (x - l.w as f64 / 2.) + ny * (y - l.h as f64 / 2.) < 0. {
                nx = -nx;
                ny = -ny
            }
            let mx = ((u + x) / 2. + nx * 26.).clamp(30., (l.w as f64 - 30.).max(30.));
            let my = ((w + y) / 2. + ny * 26.).clamp(12., (l.h as f64 - 12.).max(12.));
            c.set_fill_style_str("#101a27");
            c.fill_rect(mx - 25., my - 10., 50., 20.);
            c.set_fill_style_str(if size[k] > limits[k] + 0.1 {
                "#ff7482"
            } else {
                "#c2d6e5"
            });
            let _ = c.fill_text(&format!("{} cm", size[k] / 10.), mx, my + 4.);
        }
    }
}
