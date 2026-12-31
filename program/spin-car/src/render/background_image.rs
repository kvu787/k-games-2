// Decodes Assets/SceneBackground.png, which is built into the program, with the Windows Imaging
// Component.

use std::ptr::null_mut;

use wincore::Interface as _;

use crate::error::{Check, Error, Result};

pub const WIDTH: u32 = 5120;
pub const HEIGHT: u32 = 1440;
pub const BYTES_PER_ROW: u32 = WIDTH * 4;

// Rows of RGBA pixels, from the top.
pub fn decode() -> Result<Vec<u8>> {
    let png = include_bytes!("../../Assets/SceneBackground.png");
    let _com = Com::initialize()?;
    unsafe {
        let mut factory: Option<winapi::IWICImagingFactory> = None;
        winapi::CoCreateInstance(
            &winapi::CLSID_WICImagingFactory,
            null_mut(),
            winapi::CLSCTX_INPROC_SERVER as u32,
            &winapi::IWICImagingFactory::IID,
            (&raw mut factory).cast(),
        )
        .check("Create WIC imaging factory")?;
        let factory = factory.unwrap();

        let stream = factory.CreateStream().check("Create WIC stream")?;
        stream
            .InitializeFromMemory(png.as_ptr().cast_mut(), png.len() as u32)
            .check("Read background image")?;
        let decoder = factory
            .CreateDecoderFromStream(&stream, None, winapi::WICDecodeMetadataCacheOnLoad)
            .check("Decode background image")?;
        let frame = decoder.GetFrame(0).check("Get background image frame")?;
        let converter = factory
            .CreateFormatConverter()
            .check("Create WIC format converter")?;
        converter
            .Initialize(
                &frame,
                &winapi::GUID_WICPixelFormat32bppRGBA,
                winapi::WICBitmapDitherTypeNone,
                None,
                0.0,
                winapi::WICBitmapPaletteTypeCustom,
            )
            .check("Convert background image to RGBA")?;

        let (mut width, mut height) = (0, 0);
        converter
            .GetSize(&mut width, &mut height)
            .check("Read background image size")?;
        if (width, height) != (WIDTH, HEIGHT) {
            return Err(Error::new(format!(
                "SceneBackground.png must be {WIDTH}x{HEIGHT}; found {width}x{height}."
            )));
        }
        let mut pixels = vec![0; (BYTES_PER_ROW * HEIGHT) as usize];
        converter
            .CopyPixels(
                None,
                BYTES_PER_ROW,
                pixels.len() as u32,
                pixels.as_mut_ptr(),
            )
            .check("Copy decoded background pixels")?;
        Ok(pixels)
    }
}

// Must outlive every COM object that is made while it exists.
struct Com;

impl Com {
    fn initialize() -> Result<Self> {
        unsafe { winapi::CoInitializeEx(null_mut(), winapi::COINIT_MULTITHREADED as u32) }
            .check("CoInitializeEx")?;
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { winapi::CoUninitialize() };
    }
}
