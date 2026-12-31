// Assets/Settings.json, which is built into the program.

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::render::simple_paint::Paint;

#[derive(Deserialize)]
pub struct Settings {
    #[serde(rename = "SimplePaintShader_Axles")]
    axles_paint: Paint,
    #[serde(rename = "SimplePaintShader_Body")]
    body_paint: Paint,
    #[serde(rename = "SimplePaintShader_Cabin")]
    cabin_paint: Paint,
    #[serde(rename = "SimplePaintShader_Headlights")]
    headlights_paint: Paint,
    #[serde(rename = "SimplePaintShader_Wheels")]
    wheels_paint: Paint,
    #[serde(rename = "SimplePaintShader_Sphere")]
    sphere_paint: Paint,
    #[serde(rename = "Sphere")]
    pub sphere: Sphere,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Sphere {
    pub u_resolution: u32,
    pub v_resolution: u32,
}

pub fn load() -> Result<Settings> {
    parse(include_str!("../Assets/Settings.json"))
        .map_err(|error| Error::new(format!("Settings.json: {error}")))
}

fn parse(text: &str) -> Result<Settings> {
    let settings: Settings =
        serde_json::from_str(text).map_err(|error| Error::new(error.to_string()))?;
    settings.validate()?;
    Ok(settings)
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

    fn validate(&self) -> Result<()> {
        let names = ["Axles", "Body", "Cabin", "Headlights", "Wheels", "Sphere"];
        for (name, paint) in names.into_iter().zip(self.paints()) {
            paint
                .validate()
                .map_err(|error| Error::new(format!("SimplePaintShader_{name}: {error}")))?;
        }
        // With 3, the normals in a triangle are too far apart for `simple_paint::validate_mesh`.
        validate_resolution("UResolution", self.sphere.u_resolution, 4)?;
        validate_resolution("VResolution", self.sphere.v_resolution, 2)
    }
}

fn validate_resolution(name: &str, value: u32, minimum: u32) -> Result<()> {
    const MAXIMUM: u32 = 512;
    if !(minimum..=MAXIMUM).contains(&value) {
        return Err(Error::new(format!(
            "Sphere.{name}: expected an integer in [{minimum}, {MAXIMUM}]."
        )));
    }
    Ok(())
}
