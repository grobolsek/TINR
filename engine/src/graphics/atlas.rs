//! Atlases: many pictures in one image, with a data file that names where each one is.
//!
//! ```yaml
//! # atlases/chars.yaml
//! image: chars.png          # next to this file
//! regions:
//!   red_idle_0: [0, 0, 32, 32]   # x, y, w, h in pixels
//! ```
//!
//! The engine never decodes the image; the platform does. The engine reads only
//! its size, from the PNG header, to check that every region is inside it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::assets::server::Assets;
use crate::data::de::from_data;
use crate::data::tree::{Data, DataError};

/// One picture inside the atlas image, in pixels. Written in data as `[x, y, w, h]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(from = "[u32; 4]")]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl From<[u32; 4]> for Region {
    fn from([x, y, w, h]: [u32; 4]) -> Self {
        Self { x, y, w, h }
    }
}

/// A compiled atlas.
#[derive(Debug)]
pub struct Atlas {
    /// The image file as written in data ("chars.png").
    pub image: String,
    /// Where the image is on disk, for the platform to load. None when the data
    /// lives only in memory (tests).
    pub path: Option<PathBuf>,
    /// The image's width and height, read from its PNG header. None without a path.
    pub size: Option<(u32, u32)>,
    pub regions: HashMap<String, Region>,
}

/// Compiled atlases, by key ("chars" is atlases/chars.yaml).
#[derive(Resource, Default)]
pub struct Atlases {
    pub compiled: HashMap<String, Arc<Atlas>>,
}

const KEYS: [&str; 2] = ["image", "regions"];

/// The first 8 bytes of every PNG file.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];

/// The compiled atlas `key`. Compiled on first use; every mistake in it is
/// reported with file and line.
pub fn atlas(world: &mut World, key: &str) -> Result<Arc<Atlas>, DataError> {
    if let Some(atlas) = world.resource::<Atlases>().compiled.get(key) {
        return Ok(atlas.clone());
    }
    let mut assets = world.resource_mut::<Assets>();
    let data = assets.load(&format!("atlases/{key}"))?;
    // The image is looked for next to the YAML file, so atlases/ui/icons.yaml
    // with `image: icons.png` means atlases/ui/icons.png.
    let folder = assets.root.as_ref().map(|root| {
        let file = root.join("atlases").join(key);
        file.parent().map(Path::to_path_buf).unwrap_or(file)
    });
    let atlas = Arc::new(compile(folder.as_deref(), &data)?);
    world.resource_mut::<Atlases>().compiled.insert(key.to_string(), atlas.clone());
    Ok(atlas)
}

/// Reads an atlas file. `folder` is where its image is, or None to skip
/// reading the image (data that lives only in memory).
fn compile(folder: Option<&Path>, data: &Data) -> Result<Atlas, DataError> {
    data.map_of("atlas", &KEYS)?;

    let image = data.get("image").ok_or_else(|| DataError::new(&data.loc, "'image' is missing"))?;
    let image_loc = &image.loc;
    let image = image.str("image")?.to_string();

    let list =
        data.get("regions").ok_or_else(|| DataError::new(&data.loc, "'regions' is missing"))?;
    let mut regions = HashMap::new();
    let mut lines = Vec::new(); // (name, where it was written), for the size check
    for (k, v) in list.map("regions")? {
        let region: Region = from_data(v)?;
        regions.insert(k.name.clone(), region);
        lines.push((k.name.clone(), v.loc.clone()));
    }

    let path = folder.map(|f| f.join(&image));
    let size = match &path {
        Some(path) => Some(png_size(path).map_err(|msg| DataError::new(image_loc, msg))?),
        None => None,
    };

    if let Some((width, height)) = size {
        for (name, loc) in &lines {
            let Region { x, y, w, h } = regions[name];
            if x + w > width || y + h > height {
                let msg = format!(
                    "region '{name}' [{x}, {y}, {w}, {h}] is outside {image} ({width}x{height})"
                );
                return Err(DataError::new(loc, msg));
            }
        }
    }

    Ok(Atlas { image, path, size, regions })
}

/// Checks a Sprite's data (as written in a prefab, merged over the ones it
/// extends): `atlas` and `region` come together, the atlas exists and compiles,
/// it has the region, and a `slice` leaves some of the picture to repeat. A typo
/// is reported at its line, with the regions there are.
pub fn check_sprite(world: &mut World, sprite: &Data) -> Result<(), DataError> {
    let (atlas_data, region_data) = match (sprite.get("atlas"), sprite.get("region")) {
        (None, None) => return Ok(()), // drawn as a shape
        (Some(a), Some(r)) => (a, r),
        (Some(a), None) => return Err(DataError::new(&a.loc, "'atlas' needs a 'region' too")),
        (None, Some(r)) => return Err(DataError::new(&r.loc, "'region' needs an 'atlas' too")),
    };
    let key = atlas_data.str("atlas")?;
    let region = region_data.str("region")?;
    // A mistake inside the atlas file keeps its own line; a missing file gets this one.
    let atlas = atlas(world, key).map_err(|e| e.at(&atlas_data.loc))?;
    let Some(&Region { w, h, .. }) = atlas.regions.get(region) else {
        let mut names: Vec<&str> = atlas.regions.keys().map(String::as_str).collect();
        names.sort();
        let msg = format!("atlas '{key}' has no region '{region}' (it has: {})", names.join(", "));
        return Err(DataError::new(&region_data.loc, msg));
    };
    if let Some(slice) = sprite.get("slice") {
        let [left, top, right, bottom]: [u32; 4] = from_data(slice)?;
        if left + right >= w || top + bottom >= h {
            let msg = format!("slice leaves nothing to repeat: '{region}' is {w}x{h}");
            return Err(DataError::new(&slice.loc, msg));
        }
    }
    Ok(())
}

/// Width and height from a PNG's header: the first chunk (IHDR) starts right
/// after the 8-byte signature and holds them as two big-endian u32s, at bytes 16..24.
fn png_size(path: &Path) -> Result<(u32, u32), String> {
    let bytes = std::fs::read(path).map_err(|_| format!("image not found: {}", path.display()))?;
    if bytes.len() < 24 || bytes[..8] != PNG_SIGNATURE {
        return Err(format!("not a PNG file: {}", path.display()));
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Ok((width, height))
}
