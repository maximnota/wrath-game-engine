use super::mesh::Vertex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    Cube,
    /// A flat square in the XZ plane, facing up (+Y). Good as a floor.
    Plane,
    /// A smooth sphere, 1 unit across.
    Sphere,
    /// A square-based pyramid with its point at the top.
    Pyramid,
    /// A flat disc in the XY plane, facing the camera (+Z).
    Circle,
    /// A flat triangle in the XY plane, facing the camera (+Z), point at the top.
    Triangle,
}

impl Primitive {
    pub fn geometry(self) -> (Vec<Vertex>, Vec<u32>) {
        match self {
            Primitive::Cube => cube(),
            Primitive::Plane => plane(),
            Primitive::Sphere => sphere(32, 16),
            Primitive::Pyramid => pyramid(),
            Primitive::Circle => circle(32),
            Primitive::Triangle => triangle(),
        }
    }
}

fn quad_indices(quad_count: u32) -> Vec<u32> {
    (0..quad_count)
        .flat_map(|q| {
            let b = q * 4;
            [b, b + 1, b + 2, b, b + 2, b + 3]
        })
        .collect()
}

fn cube() -> (Vec<Vertex>, Vec<u32>) {
    let vertices = vec![
        // front
        Vertex::new([-0.5, -0.5,  0.5], [ 0.0,  0.0,  1.0], [0.0, 0.0]),
        Vertex::new([ 0.5, -0.5,  0.5], [ 0.0,  0.0,  1.0], [1.0, 0.0]),
        Vertex::new([ 0.5,  0.5,  0.5], [ 0.0,  0.0,  1.0], [1.0, 1.0]),
        Vertex::new([-0.5,  0.5,  0.5], [ 0.0,  0.0,  1.0], [0.0, 1.0]),
        // back
        Vertex::new([ 0.5, -0.5, -0.5], [ 0.0,  0.0, -1.0], [0.0, 0.0]),
        Vertex::new([-0.5, -0.5, -0.5], [ 0.0,  0.0, -1.0], [1.0, 0.0]),
        Vertex::new([-0.5,  0.5, -0.5], [ 0.0,  0.0, -1.0], [1.0, 1.0]),
        Vertex::new([ 0.5,  0.5, -0.5], [ 0.0,  0.0, -1.0], [0.0, 1.0]),
        // left
        Vertex::new([-0.5, -0.5, -0.5], [-1.0,  0.0,  0.0], [0.0, 0.0]),
        Vertex::new([-0.5, -0.5,  0.5], [-1.0,  0.0,  0.0], [1.0, 0.0]),
        Vertex::new([-0.5,  0.5,  0.5], [-1.0,  0.0,  0.0], [1.0, 1.0]),
        Vertex::new([-0.5,  0.5, -0.5], [-1.0,  0.0,  0.0], [0.0, 1.0]),
        // right
        Vertex::new([ 0.5, -0.5,  0.5], [ 1.0,  0.0,  0.0], [0.0, 0.0]),
        Vertex::new([ 0.5, -0.5, -0.5], [ 1.0,  0.0,  0.0], [1.0, 0.0]),
        Vertex::new([ 0.5,  0.5, -0.5], [ 1.0,  0.0,  0.0], [1.0, 1.0]),
        Vertex::new([ 0.5,  0.5,  0.5], [ 1.0,  0.0,  0.0], [0.0, 1.0]),
        // top
        Vertex::new([-0.5,  0.5,  0.5], [ 0.0,  1.0,  0.0], [0.0, 0.0]),
        Vertex::new([ 0.5,  0.5,  0.5], [ 0.0,  1.0,  0.0], [1.0, 0.0]),
        Vertex::new([ 0.5,  0.5, -0.5], [ 0.0,  1.0,  0.0], [1.0, 1.0]),
        Vertex::new([-0.5,  0.5, -0.5], [ 0.0,  1.0,  0.0], [0.0, 1.0]),
        // bottom
        Vertex::new([-0.5, -0.5, -0.5], [ 0.0, -1.0,  0.0], [0.0, 0.0]),
        Vertex::new([ 0.5, -0.5, -0.5], [ 0.0, -1.0,  0.0], [1.0, 0.0]),
        Vertex::new([ 0.5, -0.5,  0.5], [ 0.0, -1.0,  0.0], [1.0, 1.0]),
        Vertex::new([-0.5, -0.5,  0.5], [ 0.0, -1.0,  0.0], [0.0, 1.0]),
    ];
    (vertices, quad_indices(6))
}

fn plane() -> (Vec<Vertex>, Vec<u32>) {
    let up = [0.0, 1.0, 0.0];
    let vertices = vec![
        Vertex::new([-0.5, 0.0,  0.5], up, [0.0, 0.0]),
        Vertex::new([ 0.5, 0.0,  0.5], up, [1.0, 0.0]),
        Vertex::new([ 0.5, 0.0, -0.5], up, [1.0, 1.0]),
        Vertex::new([-0.5, 0.0, -0.5], up, [0.0, 1.0]),
    ];
    (vertices, quad_indices(1))
}

/// A "UV sphere": `segments` slices around (like longitude) and `rings` bands from top
/// to bottom (like latitude). More of each = rounder, but more vertices.
fn sphere(segments: u32, rings: u32) -> (Vec<Vertex>, Vec<u32>) {
    use std::f32::consts::{PI, TAU};
    let radius = 0.5;
    let mut vertices = Vec::new();
    for ring in 0..=rings {
        let v = ring as f32 / rings as f32;
        let phi = v * PI; // 0 at the top, PI at the bottom
        for segment in 0..=segments {
            let u = segment as f32 / segments as f32;
            let theta = u * TAU;
            // On a sphere around the origin, the normal is just the direction to the point
            let normal = [phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin()];
            let position = [normal[0] * radius, normal[1] * radius, normal[2] * radius];
            vertices.push(Vertex::new(position, normal, [u, 1.0 - v]));
        }
    }
    let row = segments + 1;
    let mut indices = Vec::new();
    for ring in 0..rings {
        for segment in 0..segments {
            let a = ring * row + segment; // this ring
            let b = a + row;              // the ring below
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    (vertices, indices)
}

/// 4 triangular sides (each with its own flat normal) plus a square base.
fn pyramid() -> (Vec<Vertex>, Vec<u32>) {
    let h: f32 = 0.5;
    let apex = [0.0, h, 0.0];
    let corners = [[-h, -h, h], [h, -h, h], [h, -h, -h], [-h, -h, -h]];
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        // Flat normal for this side: cross product of two of its edges
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [apex[0] - a[0], apex[1] - a[1], apex[2] - a[2]];
        let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let normal = [n[0] / len, n[1] / len, n[2] / len];
        let base = vertices.len() as u32;
        vertices.push(Vertex::new(a, normal, [0.0, 0.0]));
        vertices.push(Vertex::new(b, normal, [1.0, 0.0]));
        vertices.push(Vertex::new(apex, normal, [0.5, 1.0]));
        indices.extend([base, base + 1, base + 2]);
    }
    let down = [0.0, -1.0, 0.0];
    let base = vertices.len() as u32;
    vertices.push(Vertex::new(corners[3], down, [0.0, 0.0]));
    vertices.push(Vertex::new(corners[2], down, [1.0, 0.0]));
    vertices.push(Vertex::new(corners[1], down, [1.0, 1.0]));
    vertices.push(Vertex::new(corners[0], down, [0.0, 1.0]));
    indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    (vertices, indices)
}

fn circle(segments: u32) -> (Vec<Vertex>, Vec<u32>) {
    use std::f32::consts::TAU;
    let radius = 0.5;
    let toward_camera = [0.0, 0.0, 1.0];
    let mut vertices = vec![Vertex::new([0.0, 0.0, 0.0], toward_camera, [0.5, 0.5])];
    for i in 0..segments {
        let angle = i as f32 / segments as f32 * TAU;
        let (x, y) = (angle.cos() * radius, angle.sin() * radius);
        // The texture maps onto the circle like a square image with the corners cut off
        vertices.push(Vertex::new([x, y, 0.0], toward_camera, [x + 0.5, y + 0.5]));
    }
    let indices = (0..segments)
        .flat_map(|i| [0, i + 1, (i + 1) % segments + 1])
        .collect();
    (vertices, indices)
}

fn triangle() -> (Vec<Vertex>, Vec<u32>) {
    let toward_camera = [0.0, 0.0, 1.0];
    let vertices = vec![
        Vertex::new([-0.5, -0.5, 0.0], toward_camera, [0.0, 0.0]),
        Vertex::new([ 0.5, -0.5, 0.0], toward_camera, [1.0, 0.0]),
        Vertex::new([ 0.0,  0.5, 0.0], toward_camera, [0.5, 1.0]),
    ];
    (vertices, vec![0, 1, 2])
}