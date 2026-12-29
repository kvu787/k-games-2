// Assets/Settings.json, which is built into the program.

use crate::error::{Error, Result};
use crate::json::{self, Value};
use crate::render::simple_paint::Paint;

pub struct Settings {
    // In the order of the materials' indices in the meshes: the car's five, then the sphere's.
    pub paints: [Paint; 6],
    pub sphere_u_resolution: u32,
    pub sphere_v_resolution: u32,
}

pub fn load() -> Result<Settings> {
    parse(include_str!("../Assets/Settings.json"))
        .map_err(|error| Error::new(format!("Settings.json: {error}")))
}

fn parse(text: &str) -> Result<Settings> {
    let settings = json::parse(text)?;
    let sphere = member(&settings, "Sphere")?;
    Ok(Settings {
        paints: [
            paint(&settings, "SimplePaintShader_Axles")?,
            paint(&settings, "SimplePaintShader_Body")?,
            paint(&settings, "SimplePaintShader_Cabin")?,
            paint(&settings, "SimplePaintShader_Headlights")?,
            paint(&settings, "SimplePaintShader_Wheels")?,
            paint(&settings, "SimplePaintShader_Sphere")?,
        ],
        // With 3, the normals in a triangle are too far apart for `simple_paint::validate_mesh`.
        sphere_u_resolution: resolution(sphere, "UResolution", 4)?,
        sphere_v_resolution: resolution(sphere, "VResolution", 2)?,
    })
}

fn paint(settings: &Value, name: &str) -> Result<Paint> {
    let in_paint = |error: Error| Error::new(format!("{name}: {error}"));
    let value = member(settings, name)?;
    let read = || {
        let paint = Paint {
            base_color: color(value)?,
            brightness: number(value, "Brightness")?,
            shift: number(value, "Shift")?,
            rotation_degrees: number(value, "RotationDegrees")?,
            dark_point: number(value, "DarkPoint")?,
            light_point: number(value, "LightPoint")?,
        };
        paint.validate()?;
        Ok(paint)
    };
    read().map_err(in_paint)
}

fn color(paint: &Value) -> Result<[f64; 3]> {
    let expected = || Error::new("BaseColor: expected exactly three RGB channels.");
    let Value::Array(channels) = member(paint, "BaseColor")? else {
        return Err(expected());
    };
    let channels: Option<Vec<f64>> = channels.iter().map(Value::as_f64).collect();
    channels
        .and_then(|channels| channels.try_into().ok())
        .ok_or_else(expected)
}

fn number(object: &Value, name: &str) -> Result<f64> {
    member(object, name)?
        .as_f64()
        .ok_or_else(|| Error::new(format!("{name}: expected a number.")))
}

fn resolution(sphere: &Value, name: &str, minimum: u32) -> Result<u32> {
    const MAXIMUM: u32 = 512;
    member(sphere, name)?
        .as_u32()
        .filter(|value| (minimum..=MAXIMUM).contains(value))
        .ok_or_else(|| {
            Error::new(format!(
                "Sphere.{name}: expected an integer in [{minimum}, {MAXIMUM}]."
            ))
        })
}

fn member<'a>(object: &'a Value, name: &str) -> Result<&'a Value> {
    object
        .get(name)
        .ok_or_else(|| Error::new(format!("{name} is missing.")))
}
