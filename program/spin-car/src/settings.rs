use serde::Deserialize;

use crate::render::simple_paint::Paint;

#[derive(Deserialize)]
pub struct Settings {
    axles_paint: Paint,
    body_paint: Paint,
    cabin_paint: Paint,
    headlights_paint: Paint,
    wheels_paint: Paint,
    sphere_paint: Paint,
    pub sphere: Sphere,
}

#[derive(Deserialize)]
pub struct Sphere {
    pub u_resolution: u32,
    pub v_resolution: u32,
}

impl Settings {
    // In the order of the materials' indices in the meshes: the car's five, then the sphere's.
    pub fn paints(&self) -> [&Paint; 6] {
        [
            &self.axles_paint,
            &self.body_paint,
            &self.cabin_paint,
            &self.headlights_paint,
            &self.wheels_paint,
            &self.sphere_paint,
        ]
    }

    pub fn validate(&self) -> Result<(), String> {
        let names = [
            "axles_paint",
            "body_paint",
            "cabin_paint",
            "headlights_paint",
            "wheels_paint",
            "sphere_paint",
        ];
        for (name, paint) in names.into_iter().zip(self.paints()) {
            paint
                .validate()
                .map_err(|error| format!("{name}: {error}"))?;
        }
        // With 3, the normals in a triangle are too far apart for `simple_paint::validate_mesh`.
        validate_resolution("u_resolution", self.sphere.u_resolution, 4)?;
        validate_resolution("v_resolution", self.sphere.v_resolution, 2)
    }
}

fn validate_resolution(name: &str, value: u32, minimum: u32) -> Result<(), String> {
    const MAXIMUM: u32 = 512;
    if !(minimum..=MAXIMUM).contains(&value) {
        return Err(format!("sphere.{name}: expected an integer in [{minimum}, {MAXIMUM}]."));
    }
    Ok(())
}
