use bevy::{asset::RenderAssetUsages, prelude::*};

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub fn predictor_marble_track_mesh() -> Mesh {
    let mut points = Vec::new();
    // first section
    points.push(v(-10.0, 10.0));
    points.push(v(-2.0, 10.0));
    points.push(v(0.0, 5.0));
    points.push(v(0.0, 0.0));
    points.push(v(-2.0, -5.0));
    points.push(v(-10.0, -5.0));
    // second section
    points.push(v(4.0, 10.0));
    points.push(v(4.0, 5.0));
    points.push(v(4.0, -5.0));
    points.push(v(2.0, 0.0));
    points.push(v(2.0, 5.0));
    // third section
    points.push(v(1.0, -2.0));
    points.push(v(2.0, -5.0));
    points.push(v(4.0, -5.0));
    points.push(v(4.0, -10.0));
    points.push(v(-2.0, -10.0));
    points.push(v(-2.0, -9.0));

    let points: Vec<_> = points
        .into_iter()
        .map(|v| Vec3::new(v.x, v.y, 0.0))
        .collect();

    let mut uvs = Vec::new();
    // first section
    uvs.push(v(0.0, 1.0));
    uvs.push(v(0.53, 10.0));
    uvs.push(v(1.0, 0.66));
    uvs.push(v(1.0, 0.33));
    uvs.push(v(0.53, 0.0));
    uvs.push(v(0.0, 0.0));
    // second section
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    // third section
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));
    uvs.push(v(0.0, 0.0));

    let normals = vec![Vec3::Z; 17];

    let mut indices: Vec<u16> = [0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 5].into();
    indices.extend_from_slice(&[6, 7, 10, 7, 9, 10, 7, 8, 9]);
    indices.extend_from_slice(&[11, 12, 16, 12, 13, 14, 15, 12, 14, 15, 16, 12]);

    let m = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::all(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(bevy::mesh::Indices::U16(indices.into()));
    m
}
