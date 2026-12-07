//! 2D top-down surface tile renderer for saved Java Edition worlds (PLAN.md M3-02b).
//!
//! Renders `256×256` RGBA PNG tiles aligned with [`Tile`] world coordinates:
//! - Ungenerated chunks / missing regions are rendered transparent (`[0, 0, 0, 0]`)
//!   so the UI clearly distinguishes unexplored territory from generated terrain.
//! - Generated chunks render opaque (`alpha = 255`) with block palette colors,
//!   north-south height relief shading, and water depth darkening.

use std::collections::HashMap;
use std::path::Path;

use tmcl_common::{AppError, AppResult, ErrorCode, ProgressUpdate, TaskCtx};

use crate::anvil::{ChunkSurface, RegionReader, SurfaceColumn, region_dir};
use crate::{Dimension, TILE_SIZE, Tile, WORLD_LIMIT, invalid};

/// Highest zoom level supported for saved-world tiles (`1 << 6 = 64` blocks/pixel).
pub const MAX_SAVED_ZOOM: u8 = 6;

/// Rendered `256×256` RGBA PNG tile for a saved world and its generation coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedTile {
    /// RGBA PNG bytes (`256 × 256`, 8-bit per channel; ungenerated pixels have `alpha = 0`).
    pub png: Vec<u8>,
    /// Number of pixels (`0..=65536`) backed by generated chunks.
    pub generated_pixels: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockAppearance {
    Air,
    Water([u8; 3]),
    Bedrock([u8; 3]),
    Solid([u8; 3]),
}

/// Render a `256×256` RGBA PNG tile directly from a saved world's Anvil `.mca` files.
///
/// Opens files strictly read-only and never caches or writes inside `world_dir`,
/// so saving edits in-game and refreshing immediately reflects new/removed blocks.
pub fn render_saved_tile_png(
    world_dir: &Path,
    dimension: Dimension,
    tile: Tile,
    ctx: &TaskCtx,
) -> AppResult<SavedTile> {
    if tile.zoom > MAX_SAVED_ZOOM {
        return Err(invalid("zoom"));
    }
    let step = 1i32 << tile.zoom;
    let origin_x = tile_axis_origin(tile.x, step)?;
    let origin_z = tile_axis_origin(tile.z, step)?;
    ctx.check_cancelled()?;

    let reg_dir = region_dir(world_dir, dimension);
    let mut regions: HashMap<(i32, i32), Option<RegionReader>> = HashMap::new();
    let mut chunks: HashMap<(i32, i32), Option<ChunkSurface>> = HashMap::new();

    let mut rgba = vec![0u8; (TILE_SIZE * TILE_SIZE * 4) as usize];
    let mut generated_pixels = 0u32;

    for pz in 0..TILE_SIZE {
        if pz & 15 == 0 {
            ctx.check_cancelled()?;
            ctx.report(ProgressUpdate::new("saved_tile").items(pz as u64, TILE_SIZE as u64));
        }
        let wz = origin_z + pz * step;
        let north_wz = wz.saturating_sub(step.min(4));
        for px in 0..TILE_SIZE {
            let wx = origin_x + px * step;
            let Some(col) =
                sample_world_block(&reg_dir, dimension, wx, wz, &mut regions, &mut chunks)?
            else {
                continue;
            };
            generated_pixels += 1;
            let color = if col.is_void {
                col.rgb
            } else if col.water_depth > 0 {
                shade_water(col.rgb, col.water_depth)
            } else {
                let north_h = sample_world_block(
                    &reg_dir,
                    dimension,
                    wx,
                    north_wz,
                    &mut regions,
                    &mut chunks,
                )?
                .filter(|n| !n.is_void)
                .map(|n| n.height)
                .unwrap_or(col.height);
                shade_relief(col.rgb, col.height, north_h)
            };
            let out = ((pz * TILE_SIZE + px) * 4) as usize;
            rgba[out] = color[0];
            rgba[out + 1] = color[1];
            rgba[out + 2] = color[2];
            rgba[out + 3] = 255;
        }
    }

    ctx.check_cancelled()?;
    ctx.report(ProgressUpdate::new("saved_tile").items(TILE_SIZE as u64, TILE_SIZE as u64));
    let png = encode_rgba(&rgba)
        .map_err(|err| AppError::new(ErrorCode::CommonInternal).with_detail(err.to_string()))?;
    Ok(SavedTile {
        png,
        generated_pixels,
    })
}

fn tile_axis_origin(index: i32, step: i32) -> AppResult<i32> {
    let origin = i64::from(index) * i64::from(TILE_SIZE * step);
    let end = origin + i64::from((TILE_SIZE - 1) * step);
    if origin < -i64::from(WORLD_LIMIT) || end > i64::from(WORLD_LIMIT) {
        return Err(invalid("tile"));
    }
    Ok(origin as i32)
}

fn sample_world_block(
    reg_dir: &Path,
    dimension: Dimension,
    wx: i32,
    wz: i32,
    regions: &mut HashMap<(i32, i32), Option<RegionReader>>,
    chunks: &mut HashMap<(i32, i32), Option<ChunkSurface>>,
) -> AppResult<Option<SurfaceColumn>> {
    if !(-WORLD_LIMIT..=WORLD_LIMIT).contains(&wx) || !(-WORLD_LIMIT..=WORLD_LIMIT).contains(&wz) {
        return Ok(None);
    }
    let cx = wx.div_euclid(16);
    let cz = wz.div_euclid(16);
    if let std::collections::hash_map::Entry::Vacant(entry) = chunks.entry((cx, cz)) {
        let rx = cx.div_euclid(32);
        let rz = cz.div_euclid(32);
        let reader_opt = regions.entry((rx, rz)).or_insert_with(|| {
            let path = reg_dir.join(format!("r.{rx}.{rz}.mca"));
            RegionReader::open(&path).ok()
        });
        let surface = match reader_opt {
            Some(reader) => {
                let lx = cx.rem_euclid(32) as usize;
                let lz = cz.rem_euclid(32) as usize;
                reader.read_chunk_surface(lx, lz, dimension)?
            }
            None => None,
        };
        entry.insert(surface);
    }
    let lx = wx.rem_euclid(16) as usize;
    let lz = wz.rem_euclid(16) as usize;
    Ok(chunks
        .get(&(cx, cz))
        .and_then(|opt| opt.as_ref())
        .map(|surf| surf.columns[lz * 16 + lx]))
}

fn shade_relief(rgb: [u8; 3], height: i16, north_height: i16) -> [u8; 3] {
    let diff = i32::from(height) - i32::from(north_height);
    let slope = (diff * 12).clamp(-32, 32);
    let elev = ((i32::from(height) - 64) / 8).clamp(-14, 18);
    let delta = slope + elev;
    [
        (i32::from(rgb[0]) + delta).clamp(0, 255) as u8,
        (i32::from(rgb[1]) + delta).clamp(0, 255) as u8,
        (i32::from(rgb[2]) + delta).clamp(0, 255) as u8,
    ]
}

fn shade_water(rgb: [u8; 3], depth: u8) -> [u8; 3] {
    let drop = i32::from(depth.min(24)) * 2;
    [
        (i32::from(rgb[0]) - drop).clamp(16, 255) as u8,
        (i32::from(rgb[1]) - drop).clamp(32, 255) as u8,
        (i32::from(rgb[2]) - (drop * 2 / 3)).clamp(64, 255) as u8,
    ]
}

fn encode_rgba(rgba: &[u8]) -> Result<Vec<u8>, png::EncodingError> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, TILE_SIZE as u32, TILE_SIZE as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(rgba)?;
        writer.finish()?;
    }
    Ok(bytes)
}

/// Map a post-1.13 block identifier (`minecraft:...`) to a top-down map appearance.
pub(crate) fn classify_modern_block(name: &str) -> BlockAppearance {
    let id = name.strip_prefix("minecraft:").unwrap_or(name);
    if matches!(
        id,
        "" | "air" | "cave_air" | "void_air" | "barrier" | "light" | "structure_void"
    ) {
        return BlockAppearance::Air;
    }
    if matches!(
        id,
        "water" | "bubble_column" | "kelp" | "kelp_plant" | "seagrass" | "tall_seagrass"
    ) {
        return BlockAppearance::Water([64, 118, 214]);
    }
    if id == "bedrock" {
        return BlockAppearance::Bedrock([86, 86, 86]);
    }
    if let Some(dye_rgb) = match_dyed_block(id) {
        return BlockAppearance::Solid(dye_rgb);
    }
    let rgb = match id {
        "grass_block" | "slime_block" => [125, 176, 70],
        "short_grass" | "grass" | "tall_grass" | "fern" | "large_fern" | "sugar_cane"
        | "bamboo" => [107, 158, 58],
        "podzol" | "rooted_dirt" | "coarse_dirt" => [122, 88, 57],
        "dirt" | "farmland" => [138, 99, 67],
        "dirt_path" | "grass_path" => [156, 128, 76],
        "mycelium" => [115, 102, 112],
        "mud" | "muddy_mangrove_roots" => [62, 59, 64],
        "packed_mud" | "mud_bricks" => [140, 108, 82],
        "moss_block" | "moss_carpet" => [89, 125, 45],
        "pale_moss_block" | "pale_moss_carpet" | "pale_oak_leaves" | "pale_oak_planks"
        | "pale_oak_log" => [163, 168, 160],
        "sand" | "sandstone" | "smooth_sandstone" | "cut_sandstone" | "chiseled_sandstone"
        | "sandstone_slab" | "sandstone_stairs" => [222, 210, 158],
        "red_sand" | "red_sandstone" | "smooth_red_sandstone" | "cut_red_sandstone" => {
            [188, 102, 42]
        }
        "gravel" | "andesite" | "polished_andesite" | "cobblestone" | "mossy_cobblestone" => {
            [134, 132, 130]
        }
        "stone" | "smooth_stone" | "stone_bricks" | "cracked_stone_bricks" | "stone_slab" => {
            [125, 125, 125]
        }
        "deepslate" | "cobbled_deepslate" | "deepslate_bricks" | "deepslate_tiles"
        | "polished_deepslate" | "tuff" => [80, 80, 84],
        "granite" | "polished_granite" | "dripstone_block" => [152, 108, 90],
        "diorite" | "polished_diorite" | "calcite" => [206, 206, 208],
        "clay" => [160, 166, 179],
        "snow" | "snow_block" | "powder_snow" => [244, 250, 250],
        "ice" | "frosted_ice" => [158, 194, 248],
        "packed_ice" | "blue_ice" => [124, 170, 246],
        "lava" | "magma_block" => [218, 94, 24],
        "obsidian" | "crying_obsidian" => [30, 18, 44],
        "GoldBlock" | "gold_block" | "raw_gold_block" | "bell" => [246, 208, 62],
        "iron_block" | "raw_iron_block" | "anvil" => [216, 216, 216],
        "diamond_block" | "beacon" => [94, 232, 224],
        "emerald_block" => [44, 210, 92],
        "redstone_block" | "tnt" => [204, 40, 28],
        "lapis_block" => [42, 82, 182],
        "coal_block" => [28, 28, 30],
        "copper_block" | "cut_copper" => [192, 108, 80],
        "amethyst_block" | "budding_amethyst" => [138, 98, 190],
        "quartz_block" | "smooth_quartz" | "quartz_bricks" | "quartz_pillar" => [236, 232, 224],
        "bricks" | "brick_slab" | "brick_stairs" | "terracotta" => [152, 92, 68],
        "glowstone" | "shroomlight" | "ochre_froglight" | "torch" | "lantern" => [242, 198, 102],
        "sea_lantern" | "verdant_froglight" | "pearlescent_froglight" => [190, 224, 216],
        "prismarine" | "prismarine_bricks" | "dark_prismarine" => [92, 156, 144],
        "netherrack" | "nether_quartz_ore" | "nether_gold_ore" => [114, 42, 40],
        "nether_bricks" | "red_nether_bricks" => [58, 28, 34],
        "soul_sand" | "soul_soil" => [84, 64, 52],
        "basalt"
        | "polished_basalt"
        | "smooth_basalt"
        | "blackstone"
        | "polished_blackstone"
        | "polished_blackstone_bricks" => [56, 52, 60],
        "crimson_nylium" | "nether_wart_block" | "crimson_planks" | "crimson_stem" => [138, 36, 48],
        "warped_nylium" | "warped_wart_block" | "warped_planks" | "warped_stem" => [34, 132, 126],
        "end_stone" | "end_stone_bricks" => [220, 222, 162],
        "purpur_block" | "purpur_pillar" | "purpur_stairs" | "purpur_slab" | "chorus_plant"
        | "chorus_flower" => [168, 124, 168],
        "sculk" | "sculk_catalyst" | "sculk_sensor" | "sculk_shrieker" => [18, 44, 54],
        "cherry_leaves" | "pink_petals" => [234, 170, 196],
        "azalea_leaves"
        | "flowering_azalea_leaves"
        | "mangrove_leaves"
        | "jungle_leaves"
        | "oak_leaves"
        | "birch_leaves"
        | "acacia_leaves" => [68, 126, 48],
        "spruce_leaves" => [52, 92, 56],
        "dark_oak_leaves" => [50, 104, 38],
        _ if id.ends_with("_leaves") || id.ends_with("_vines") => [68, 126, 48],
        _ if id.contains("spruce_") || id.contains("dark_oak_") => [106, 78, 48],
        _ if id.contains("birch_") => [198, 182, 128],
        _ if id.contains("acacia_") => [174, 96, 54],
        _ if id.contains("cherry_") => [224, 174, 168],
        _ if id.contains("mangrove_") => [118, 56, 48],
        _ if id.contains("bamboo_") => [196, 176, 84],
        _ if id.ends_with("_planks")
            || id.ends_with("_log")
            || id.ends_with("_wood")
            || id.ends_with("_slab")
            || id.ends_with("_stairs")
            || id.ends_with("_fence") =>
        {
            [162, 130, 78]
        }
        _ if id.contains("deepslate") => [80, 80, 84],
        _ if id.contains("stone") || id.contains("ore") => [125, 125, 125],
        _ if id.contains("glass") => [196, 218, 228],
        _ => [146, 142, 136],
    };
    BlockAppearance::Solid(rgb)
}

fn match_dyed_block(id: &str) -> Option<[u8; 3]> {
    const SUFFIXES: &[&str] = &[
        "_wool",
        "_concrete",
        "_concrete_powder",
        "_terracotta",
        "_glazed_terracotta",
        "_stained_glass",
        "_stained_glass_pane",
        "_carpet",
        "_shulker_box",
        "_bed",
        "_banner",
    ];
    for suffix in SUFFIXES {
        if let Some(color_name) = id.strip_suffix(suffix) {
            let base = dye_name_rgb(color_name)?;
            return Some(if *suffix == "_terracotta" {
                // Terracotta has an earthy warm tint compared to wool/concrete.
                [
                    ((u16::from(base[0]) * 3 + 152) / 4) as u8,
                    ((u16::from(base[1]) * 3 + 92) / 4) as u8,
                    ((u16::from(base[2]) * 3 + 68) / 4) as u8,
                ]
            } else {
                base
            });
        }
    }
    None
}

fn dye_name_rgb(color: &str) -> Option<[u8; 3]> {
    Some(match color {
        "white" => [236, 238, 238],
        "orange" => [236, 122, 32],
        "magenta" => [186, 68, 178],
        "light_blue" => [72, 176, 218],
        "yellow" => [244, 198, 44],
        "lime" => [116, 188, 32],
        "pink" => [238, 140, 170],
        "gray" => [68, 72, 76],
        "light_gray" => [154, 154, 148],
        "cyan" => [24, 148, 156],
        "purple" => [130, 48, 178],
        "blue" => [54, 62, 172],
        "brown" => [118, 74, 44],
        "green" => [88, 118, 30],
        "red" => [176, 44, 38],
        "black" => [26, 26, 30],
        _ => return None,
    })
}

fn dye_meta_rgb(meta: u8) -> [u8; 3] {
    match meta & 0x0F {
        0 => [236, 238, 238], // white
        1 => [236, 122, 32],  // orange
        2 => [186, 68, 178],  // magenta
        3 => [72, 176, 218],  // light_blue
        4 => [244, 198, 44],  // yellow
        5 => [116, 188, 32],  // lime
        6 => [238, 140, 170], // pink
        7 => [68, 72, 76],    // gray
        8 => [154, 154, 148], // light_gray
        9 => [24, 148, 156],  // cyan
        10 => [130, 48, 178], // purple
        11 => [54, 62, 172],  // blue
        12 => [118, 74, 44],  // brown
        13 => [88, 118, 30],  // green
        14 => [176, 44, 38],  // red
        _ => [26, 26, 30],    // black
    }
}

/// Map a pre-1.13 numeric block ID and 4-bit metadata nibble to a top-down map appearance.
pub(crate) fn classify_legacy_block(id: u16, meta: u8) -> BlockAppearance {
    match id {
        0 | 166 | 217 => BlockAppearance::Air,
        8 | 9 => BlockAppearance::Water([64, 118, 214]),
        7 => BlockAppearance::Bedrock([86, 86, 86]),
        1 => BlockAppearance::Solid(match meta {
            1 | 2 => [152, 108, 90],  // granite
            3 | 4 => [206, 206, 208], // diorite
            5 | 6 => [134, 132, 130], // andesite
            _ => [125, 125, 125],     // stone
        }),
        2 | 165 => BlockAppearance::Solid([125, 176, 70]), // grass / slime
        3 => BlockAppearance::Solid(match meta {
            2 => [122, 88, 57], // podzol
            _ => [138, 99, 67], // dirt / coarse dirt
        }),
        4 | 13 | 48 | 98 => BlockAppearance::Solid([130, 130, 128]),
        5 | 17 | 125 | 126 | 162 => BlockAppearance::Solid(match meta & 0x07 {
            1 => [106, 78, 48],   // spruce
            2 => [198, 182, 128], // birch
            4 => [174, 96, 54],   // acacia
            5 => [92, 66, 38],    // dark oak
            _ => [162, 130, 78],  // oak / jungle
        }),
        10 | 11 | 213 => BlockAppearance::Solid([218, 94, 24]), // lava / magma
        12 => BlockAppearance::Solid(if meta == 1 {
            [188, 102, 42] // red sand
        } else {
            [222, 210, 158] // sand
        }),
        18 | 161 => BlockAppearance::Solid([68, 126, 48]), // leaves
        20 => BlockAppearance::Solid([196, 218, 228]),     // glass
        22 => BlockAppearance::Solid([42, 82, 182]),       // lapis_block
        24 => BlockAppearance::Solid([222, 210, 158]),     // sandstone
        31 | 37 | 38 | 83 | 106 | 111 | 175 => BlockAppearance::Solid([107, 158, 58]),
        35 | 95 | 160 | 171 | 251 | 252 => BlockAppearance::Solid(dye_meta_rgb(meta)),
        41 => BlockAppearance::Solid([246, 208, 62]), // gold_block
        42 => BlockAppearance::Solid([216, 216, 216]), // iron_block
        45 | 172 => BlockAppearance::Solid([152, 92, 68]), // bricks / hardened_clay
        46 | 152 => BlockAppearance::Solid([204, 40, 28]), // tnt / redstone_block
        49 => BlockAppearance::Solid([30, 18, 44]),   // obsidian
        50 | 89 => BlockAppearance::Solid([242, 198, 102]), // torch / glowstone
        57 | 138 => BlockAppearance::Solid([94, 232, 224]), // diamond_block / beacon
        60 | 208 => BlockAppearance::Solid([156, 128, 76]), // farmland / grass_path
        78 | 80 => BlockAppearance::Solid([244, 250, 250]), // snow
        79 | 174 | 212 => BlockAppearance::Solid([142, 184, 246]), // ice
        82 => BlockAppearance::Solid([160, 166, 179]), // clay
        87 | 153 => BlockAppearance::Solid([114, 42, 40]), // netherrack
        88 => BlockAppearance::Solid([84, 64, 52]),   // soul_sand
        110 => BlockAppearance::Solid([115, 102, 112]), // mycelium
        112 | 215 => BlockAppearance::Solid([58, 28, 34]), // nether_brick
        121 | 206 => BlockAppearance::Solid([220, 222, 162]), // end_stone
        133 => BlockAppearance::Solid([44, 210, 92]), // emerald_block
        155 => BlockAppearance::Solid([236, 232, 224]), // quartz_block
        159 => {
            let base = dye_meta_rgb(meta);
            BlockAppearance::Solid([
                ((u16::from(base[0]) * 3 + 152) / 4) as u8,
                ((u16::from(base[1]) * 3 + 92) / 4) as u8,
                ((u16::from(base[2]) * 3 + 68) / 4) as u8,
            ])
        }
        168 => BlockAppearance::Solid([92, 156, 144]), // prismarine
        169 => BlockAppearance::Solid([190, 224, 216]), // sea_lantern
        173 => BlockAppearance::Solid([28, 28, 30]),   // coal_block
        179 => BlockAppearance::Solid([188, 102, 42]), // red_sandstone
        201 | 202 => BlockAppearance::Solid([168, 124, 168]), // purpur
        _ => BlockAppearance::Solid([146, 142, 136]),
    }
}
