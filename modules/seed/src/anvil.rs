//! Read-only Anvil (`.mca`) region parser and surface extractor (PLAN.md M3-02b).
//!
//! Supports Java Edition 1.2.1–1.12.2 (`Level.Sections` `Blocks`/`Add`/`Data`),
//! 1.13–1.15.2 (word-spanning `BlockStates`), 1.16–1.17.1 (padded `BlockStates`),
//! and 1.18+ through 26.3 (root `sections[].block_states` with negative `Y`).
//! Files are opened strictly read-only and never modified.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use flate2::read::{GzDecoder, ZlibDecoder};
use tmcl_common::{AppError, AppResult};

use crate::saved_map::{BlockAppearance, classify_legacy_block, classify_modern_block};
use crate::{ChunkBounds, Dimension};

const SECTOR_BYTES: u64 = 4096;
const HEADER_ENTRIES: usize = 1024;
const MAX_COMPRESSED_CHUNK_BYTES: u64 = 8 * 1024 * 1024;
const MAX_CHUNK_NBT_BYTES: u64 = 16 * 1024 * 1024;
/// Snapshot 20w17a (1.16) switched `BlockStates` from word-spanning to padded.
const DATA_VERSION_PADDED_STATES: i32 = 2529;

/// Summary of generated Anvil regions and chunks in one dimension of a saved world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedDimensionBounds {
    /// Bounding box of chunks with non-empty `.mca` header entries (`None` when none exist).
    pub chunk_bounds: Option<ChunkBounds>,
    /// Count of chunk slots allocated across all `r.<x>.<z>.mca` headers.
    pub allocated_chunks: u32,
    /// Number of valid `r.<x>.<z>.mca` region files discovered.
    pub region_files: u32,
}

/// Surface sample of a single `(x, z)` block column inside a generated chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SurfaceColumn {
    pub rgb: [u8; 3],
    pub height: i16,
    pub water_depth: u8,
    pub is_void: bool,
}

impl Default for SurfaceColumn {
    fn default() -> Self {
        Self {
            rgb: [20, 18, 30],
            height: i16::MIN,
            water_depth: 0,
            is_void: true,
        }
    }
}

/// Extracted `16×16` top-view surface of one generated chunk (`z * 16 + x`).
#[derive(Debug, Clone)]
pub(crate) struct ChunkSurface {
    pub columns: Box<[SurfaceColumn; 256]>,
}

/// Resolve the Anvil `region/` directory of a saved world for the given dimension.
pub fn region_dir(world_dir: &Path, dimension: Dimension) -> PathBuf {
    match dimension {
        Dimension::Overworld => world_dir.join("region"),
        Dimension::Nether => world_dir.join("DIM-1").join("region"),
        Dimension::End => world_dir.join("DIM1").join("region"),
    }
}

/// Scan `r.<rx>.<rz>.mca` 4 KiB headers read-only to report allocated chunk bounds.
pub fn saved_dimension_bounds(
    world_dir: &Path,
    dimension: Dimension,
) -> AppResult<SavedDimensionBounds> {
    let dir = region_dir(world_dir, dimension);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(SavedDimensionBounds {
                chunk_bounds: None,
                allocated_chunks: 0,
                region_files: 0,
            });
        }
        Err(err) => return Err(AppError::from(err).with_param("path", dir.display())),
    };

    let mut bounds: Option<ChunkBounds> = None;
    let mut allocated_chunks = 0u32;
    let mut region_files = 0u32;

    for entry in entries.filter_map(Result::ok) {
        if !entry.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Some((rx, rz)) = parse_region_filename(&name) else {
            continue;
        };
        let Ok(region) = RegionReader::open(&entry.path()) else {
            continue;
        };
        region_files = region_files.saturating_add(1);
        for lz in 0..32i32 {
            for lx in 0..32i32 {
                if region.has_slot(lx as usize, lz as usize) {
                    allocated_chunks = allocated_chunks.saturating_add(1);
                    let cx = rx.saturating_mul(32).saturating_add(lx);
                    let cz = rz.saturating_mul(32).saturating_add(lz);
                    bounds = Some(match bounds {
                        None => ChunkBounds {
                            min_x: cx,
                            min_z: cz,
                            max_x: cx,
                            max_z: cz,
                        },
                        Some(b) => ChunkBounds {
                            min_x: b.min_x.min(cx),
                            min_z: b.min_z.min(cz),
                            max_x: b.max_x.max(cx),
                            max_z: b.max_z.max(cz),
                        },
                    });
                }
            }
        }
    }

    Ok(SavedDimensionBounds {
        chunk_bounds: bounds,
        allocated_chunks,
        region_files,
    })
}

fn parse_region_filename(name: &str) -> Option<(i32, i32)> {
    let rest = name.strip_prefix("r.")?.strip_suffix(".mca")?;
    let (rx, rz) = rest.split_once('.')?;
    Some((rx.parse().ok()?, rz.parse().ok()?))
}

/// Open `.mca` handle caching its 4 KiB location table for fast multi-chunk reads.
pub(crate) struct RegionReader {
    file: File,
    file_len: u64,
    locations: [u32; HEADER_ENTRIES],
}

impl RegionReader {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).open(path)?;
        let file_len = file.metadata()?.len();
        if file_len < SECTOR_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "region header truncated",
            ));
        }
        let mut raw = [0u8; HEADER_ENTRIES * 4];
        file.read_exact(&mut raw)?;
        let mut locations = [0u32; HEADER_ENTRIES];
        for (slot, chunk) in locations.iter_mut().zip(raw.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*chunk);
        }
        Ok(Self {
            file,
            file_len,
            locations,
        })
    }

    pub(crate) fn has_slot(&self, lx: usize, lz: usize) -> bool {
        let entry = self.locations[(lx & 31) + (lz & 31) * 32];
        let offset_sectors = entry >> 8;
        let count_sectors = entry & 0xFF;
        offset_sectors >= 2 && count_sectors > 0
    }

    /// Decode one chunk's top surface; returns `Ok(None)` if ungenerated or pre-surface proto-chunk,
    /// or skips individual corrupt chunk sectors without failing the whole tile.
    pub(crate) fn read_chunk_surface(
        &mut self,
        lx: usize,
        lz: usize,
        dimension: Dimension,
    ) -> AppResult<Option<ChunkSurface>> {
        let entry = self.locations[(lx & 31) + (lz & 31) * 32];
        let offset_sectors = u64::from(entry >> 8);
        let count_sectors = u64::from(entry & 0xFF);
        if offset_sectors < 2 || count_sectors == 0 {
            return Ok(None);
        }
        let start = offset_sectors.saturating_mul(SECTOR_BYTES);
        let allocated = count_sectors.saturating_mul(SECTOR_BYTES);
        if start.saturating_add(5) > self.file_len {
            return Ok(None);
        }
        if self.file.seek(SeekFrom::Start(start)).is_err() {
            return Ok(None);
        }
        let mut prefix = [0u8; 5];
        if self.file.read_exact(&mut prefix).is_err() {
            return Ok(None);
        }
        let exact_len = u64::from(u32::from_be_bytes([
            prefix[0], prefix[1], prefix[2], prefix[3],
        ]));
        let scheme = prefix[4];
        if !(2..=MAX_COMPRESSED_CHUNK_BYTES).contains(&exact_len)
            || exact_len.saturating_add(4) > allocated
            || start.saturating_add(4).saturating_add(exact_len) > self.file_len
        {
            return Ok(None);
        }
        let payload_len = (exact_len - 1) as usize;
        let mut compressed = vec![0u8; payload_len];
        if self.file.read_exact(&mut compressed).is_err() {
            return Ok(None);
        }
        let Some(nbt) = decompress_chunk(scheme, &compressed) else {
            return Ok(None);
        };
        Ok(parse_chunk_nbt(&nbt, dimension))
    }
}

fn decompress_chunk(scheme: u8, payload: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    match scheme {
        1 => {
            GzDecoder::new(payload)
                .take(MAX_CHUNK_NBT_BYTES + 1)
                .read_to_end(&mut out)
                .ok()?;
        }
        2 => {
            ZlibDecoder::new(payload)
                .take(MAX_CHUNK_NBT_BYTES + 1)
                .read_to_end(&mut out)
                .ok()?;
        }
        3 => {
            if payload.len() as u64 > MAX_CHUNK_NBT_BYTES {
                return None;
            }
            out.extend_from_slice(payload);
        }
        _ => return None,
    }
    if out.len() as u64 > MAX_CHUNK_NBT_BYTES {
        return None;
    }
    Some(out)
}

#[derive(Default)]
struct RawChunk {
    data_version: Option<i32>,
    status: Option<String>,
    terrain_populated: Option<i8>,
    has_level_compound: bool,
    sections: Vec<RawSection>,
}

#[derive(Default)]
struct RawSection {
    y: Option<i8>,
    // 1.12.2 and earlier
    blocks: Vec<u8>,
    add: Vec<u8>,
    data: Vec<u8>,
    // 1.13+
    palette: Vec<String>,
    block_states: Vec<i64>,
}

struct NbtSlice<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> NbtSlice<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let slice = self.bytes.get(self.pos..end)?;
        self.pos = end;
        Some(slice)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn i8(&mut self) -> Option<i8> {
        Some(self.u8()? as i8)
    }
    fn u16(&mut self) -> Option<u16> {
        let b = self.take(2)?;
        Some(u16::from_be_bytes([b[0], b[1]]))
    }
    fn i32(&mut self) -> Option<i32> {
        let b = self.take(4)?;
        Some(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn string(&mut self) -> Option<String> {
        let len = usize::from(self.u16()?);
        let b = self.take(len)?;
        Some(String::from_utf8_lossy(b).into_owned())
    }
    fn byte_array(&mut self) -> Option<Vec<u8>> {
        let len = self.i32()?;
        if len < 0 {
            return None;
        }
        Some(self.take(len as usize)?.to_vec())
    }
    fn long_array(&mut self) -> Option<Vec<i64>> {
        let len = self.i32()?;
        if len < 0 {
            return None;
        }
        let count = len as usize;
        let raw = self.take(count.checked_mul(8)?)?;
        Some(
            raw.as_chunks::<8>()
                .0
                .iter()
                .map(|c| i64::from_be_bytes(*c))
                .collect(),
        )
    }
    fn skip_payload(&mut self, tag: u8) -> Option<()> {
        match tag {
            1 => {
                self.take(1)?;
            }
            2 => {
                self.take(2)?;
            }
            3 | 5 => {
                self.take(4)?;
            }
            4 | 6 => {
                self.take(8)?;
            }
            7 => {
                let len = self.i32()?;
                if len < 0 {
                    return None;
                }
                self.take(len as usize)?;
            }
            8 => {
                let len = usize::from(self.u16()?);
                self.take(len)?;
            }
            9 => {
                let inner = self.u8()?;
                let len = self.i32()?;
                if len < 0 {
                    return None;
                }
                for _ in 0..len {
                    if inner == 0 {
                        return None;
                    }
                    self.skip_payload(inner)?;
                }
            }
            10 => loop {
                let inner = self.u8()?;
                if inner == 0 {
                    break;
                }
                let name_len = usize::from(self.u16()?);
                self.take(name_len)?;
                self.skip_payload(inner)?;
            },
            11 => {
                let len = self.i32()?;
                if len < 0 {
                    return None;
                }
                self.take((len as usize).checked_mul(4)?)?;
            }
            12 => {
                let len = self.i32()?;
                if len < 0 {
                    return None;
                }
                self.take((len as usize).checked_mul(8)?)?;
            }
            _ => return None,
        }
        Some(())
    }
}

fn parse_chunk_nbt(nbt: &[u8], dimension: Dimension) -> Option<ChunkSurface> {
    let mut r = NbtSlice { bytes: nbt, pos: 0 };
    if r.u8()? != 10 {
        return None;
    }
    let _root_name = r.string()?;
    let mut raw = RawChunk::default();
    parse_root_compound(&mut r, &mut raw)?;

    if let Some(status) = raw.status.as_deref()
        && is_ungenerated_proto_status(status)
    {
        return None;
    }
    if !raw.has_level_compound && raw.status.is_none() && raw.sections.is_empty() {
        return None;
    }

    let padded = raw
        .data_version
        .is_none_or(|v| v >= DATA_VERSION_PADDED_STATES);
    let mut decoded: BTreeMap<i32, DecodedSection> = BTreeMap::new();
    for sec in raw.sections {
        let Some(y) = sec.y else { continue };
        if let Some(d) = DecodedSection::from_raw(sec, padded) {
            decoded.insert(i32::from(y), d);
        }
    }

    // Legacy chunks with neither TerrainPopulated nor any section blocks are empty slots.
    if decoded.is_empty() && raw.status.is_none() && raw.terrain_populated == Some(0) {
        return None;
    }

    let mut columns = Box::new([SurfaceColumn::default(); 256]);
    for z in 0..16usize {
        for x in 0..16usize {
            columns[z * 16 + x] = match dimension {
                Dimension::Nether => sample_nether_column(&decoded, x, z),
                Dimension::Overworld | Dimension::End => sample_sky_column(&decoded, x, z),
            };
        }
    }
    Some(ChunkSurface { columns })
}

fn is_ungenerated_proto_status(status: &str) -> bool {
    let bare = status.strip_prefix("minecraft:").unwrap_or(status);
    matches!(
        bare,
        "empty" | "structure_starts" | "structure_references" | "biomes"
    )
}

fn parse_root_compound(r: &mut NbtSlice<'_>, out: &mut RawChunk) -> Option<()> {
    loop {
        let tag = r.u8()?;
        if tag == 0 {
            break;
        }
        let name = r.string()?;
        match (name.as_str(), tag) {
            ("DataVersion", 3) => out.data_version = Some(r.i32()?),
            ("Status", 8) => out.status = Some(r.string()?),
            ("sections", 9) => parse_sections_list(r, &mut out.sections)?,
            ("Level", 10) => {
                out.has_level_compound = true;
                parse_level_compound(r, out)?;
            }
            _ => r.skip_payload(tag)?,
        }
    }
    Some(())
}

fn parse_level_compound(r: &mut NbtSlice<'_>, out: &mut RawChunk) -> Option<()> {
    loop {
        let tag = r.u8()?;
        if tag == 0 {
            break;
        }
        let name = r.string()?;
        match (name.as_str(), tag) {
            ("Status", 8) => out.status = Some(r.string()?),
            ("TerrainPopulated", 1) => out.terrain_populated = Some(r.i8()?),
            ("Sections" | "sections", 9) => parse_sections_list(r, &mut out.sections)?,
            _ => r.skip_payload(tag)?,
        }
    }
    Some(())
}

fn parse_sections_list(r: &mut NbtSlice<'_>, sections: &mut Vec<RawSection>) -> Option<()> {
    let inner = r.u8()?;
    let len = r.i32()?;
    if len < 0 {
        return None;
    }
    if inner != 10 {
        for _ in 0..len {
            if inner == 0 {
                return None;
            }
            r.skip_payload(inner)?;
        }
        return Some(());
    }
    for _ in 0..len {
        let mut sec = RawSection::default();
        loop {
            let tag = r.u8()?;
            if tag == 0 {
                break;
            }
            let name = r.string()?;
            match (name.as_str(), tag) {
                ("Y", 1) => sec.y = Some(r.i8()?),
                ("Y", 3) => sec.y = i8::try_from(r.i32()?).ok(),
                ("Blocks", 7) => sec.blocks = r.byte_array()?,
                ("Add", 7) => sec.add = r.byte_array()?,
                ("Data", 7) => sec.data = r.byte_array()?,
                ("Palette", 9) => parse_palette_list(r, &mut sec.palette)?,
                ("BlockStates", 12) => sec.block_states = r.long_array()?,
                ("block_states", 10) => parse_modern_block_states(r, &mut sec)?,
                _ => r.skip_payload(tag)?,
            }
        }
        sections.push(sec);
    }
    Some(())
}

fn parse_modern_block_states(r: &mut NbtSlice<'_>, sec: &mut RawSection) -> Option<()> {
    loop {
        let tag = r.u8()?;
        if tag == 0 {
            break;
        }
        let name = r.string()?;
        match (name.as_str(), tag) {
            ("palette", 9) => parse_palette_list(r, &mut sec.palette)?,
            ("data", 12) => sec.block_states = r.long_array()?,
            _ => r.skip_payload(tag)?,
        }
    }
    Some(())
}

fn parse_palette_list(r: &mut NbtSlice<'_>, palette: &mut Vec<String>) -> Option<()> {
    let inner = r.u8()?;
    let len = r.i32()?;
    if len < 0 {
        return None;
    }
    if inner != 10 {
        for _ in 0..len {
            if inner == 0 {
                return None;
            }
            r.skip_payload(inner)?;
        }
        return Some(());
    }
    for _ in 0..len {
        let mut block_name = String::new();
        loop {
            let tag = r.u8()?;
            if tag == 0 {
                break;
            }
            let key = r.string()?;
            if key == "Name" && tag == 8 {
                block_name = r.string()?;
            } else {
                r.skip_payload(tag)?;
            }
        }
        palette.push(block_name);
    }
    Some(())
}

enum DecodedSection {
    Uniform(BlockAppearance),
    Legacy {
        blocks: Vec<u8>,
        add: Vec<u8>,
        data: Vec<u8>,
    },
    Paletted {
        palette: Vec<BlockAppearance>,
        states: Vec<i64>,
        bits: usize,
        padded: bool,
    },
}

impl DecodedSection {
    fn from_raw(raw: RawSection, prefer_padded: bool) -> Option<Self> {
        if raw.blocks.len() == 4096 {
            return Some(Self::Legacy {
                blocks: raw.blocks,
                add: raw.add,
                data: raw.data,
            });
        }
        if raw.palette.is_empty() {
            return None;
        }
        let palette: Vec<BlockAppearance> = raw
            .palette
            .iter()
            .map(|name| classify_modern_block(name))
            .collect();
        if palette.len() == 1 && raw.block_states.is_empty() {
            return match palette[0] {
                BlockAppearance::Air => None,
                other => Some(Self::Uniform(other)),
            };
        }
        if palette.iter().all(|b| matches!(b, BlockAppearance::Air)) {
            return None;
        }
        if raw.block_states.is_empty() {
            return Some(Self::Uniform(palette[0]));
        }
        let bits =
            (usize::BITS - (palette.len().saturating_sub(1)).leading_zeros()).max(4) as usize;
        if bits > 32 {
            return None;
        }
        let per_word = 64 / bits;
        let expected_padded = 4096usize.div_ceil(per_word);
        let expected_spanned = 64 * bits;
        let padded = if raw.block_states.len() == expected_padded {
            true
        } else if raw.block_states.len() == expected_spanned {
            false
        } else {
            prefer_padded
        };
        Some(Self::Paletted {
            palette,
            states: raw.block_states,
            bits,
            padded,
        })
    }

    fn get(&self, x: usize, y: usize, z: usize) -> BlockAppearance {
        let idx = (y << 8) | (z << 4) | x;
        match self {
            Self::Uniform(app) => *app,
            Self::Legacy { blocks, add, data } => {
                let low = u16::from(blocks[idx]);
                let high = nibble(add, idx) << 8;
                let meta = nibble(data, idx) as u8;
                classify_legacy_block(low | high, meta)
            }
            Self::Paletted {
                palette,
                states,
                bits,
                padded,
            } => {
                let mask = (1u64 << *bits) - 1;
                let palette_idx = if *padded {
                    let per_word = 64 / *bits;
                    let word = idx / per_word;
                    let offset = (idx % per_word) * *bits;
                    let Some(&raw_word) = states.get(word) else {
                        return BlockAppearance::Air;
                    };
                    (((raw_word as u64) >> offset) & mask) as usize
                } else {
                    let bit_idx = idx * *bits;
                    let word = bit_idx >> 6;
                    let offset = bit_idx & 63;
                    let Some(&lo_word) = states.get(word) else {
                        return BlockAppearance::Air;
                    };
                    let mut val = (lo_word as u64) >> offset;
                    if offset + *bits > 64
                        && let Some(&hi_word) = states.get(word + 1)
                    {
                        val |= (hi_word as u64) << (64 - offset);
                    }
                    (val & mask) as usize
                };
                palette
                    .get(palette_idx)
                    .copied()
                    .unwrap_or(BlockAppearance::Air)
            }
        }
    }
}

fn nibble(arr: &[u8], idx: usize) -> u16 {
    let Some(&byte) = arr.get(idx >> 1) else {
        return 0;
    };
    if idx & 1 == 0 {
        u16::from(byte & 0x0F)
    } else {
        u16::from(byte >> 4)
    }
}

fn sample_sky_column(
    sections: &BTreeMap<i32, DecodedSection>,
    x: usize,
    z: usize,
) -> SurfaceColumn {
    let mut water_top: Option<(i32, [u8; 3])> = None;
    for (&sec_y, sec) in sections.iter().rev() {
        let base_y = sec_y * 16;
        for ly in (0..16usize).rev() {
            let world_y = base_y + ly as i32;
            match sec.get(x, ly, z) {
                BlockAppearance::Air => {}
                BlockAppearance::Water(rgb) => {
                    if water_top.is_none() {
                        water_top = Some((world_y, rgb));
                    }
                }
                BlockAppearance::Solid(rgb) | BlockAppearance::Bedrock(rgb) => {
                    if let Some((top_y, water_rgb)) = water_top {
                        let depth = (top_y - world_y).clamp(1, 32) as u8;
                        return SurfaceColumn {
                            rgb: water_rgb,
                            height: top_y.clamp(i32::from(i16::MIN) + 1, i32::from(i16::MAX))
                                as i16,
                            water_depth: depth,
                            is_void: false,
                        };
                    }
                    return SurfaceColumn {
                        rgb,
                        height: world_y.clamp(i32::from(i16::MIN) + 1, i32::from(i16::MAX)) as i16,
                        water_depth: 0,
                        is_void: false,
                    };
                }
            }
        }
    }
    if let Some((top_y, water_rgb)) = water_top {
        return SurfaceColumn {
            rgb: water_rgb,
            height: top_y.clamp(i32::from(i16::MIN) + 1, i32::from(i16::MAX)) as i16,
            water_depth: 24,
            is_void: false,
        };
    }
    SurfaceColumn::default()
}

/// Nether chunks have a bedrock roof around Y=127. Scan below the roof into the
/// first open air cavity so players see actual Nether terrain, lava seas and builds
/// rather than a uniform grey ceiling; builds placed above the roof (Y >= 128) still show!
fn sample_nether_column(
    sections: &BTreeMap<i32, DecodedSection>,
    x: usize,
    z: usize,
) -> SurfaceColumn {
    // 1. Check if the player built anything ABOVE the Nether roof (Y >= 128).
    for (&sec_y, sec) in sections.iter().rev() {
        if sec_y < 8 {
            break;
        }
        let base_y = sec_y * 16;
        for ly in (0..16usize).rev() {
            let world_y = base_y + ly as i32;
            match sec.get(x, ly, z) {
                BlockAppearance::Air => {}
                BlockAppearance::Water(rgb)
                | BlockAppearance::Solid(rgb)
                | BlockAppearance::Bedrock(rgb) => {
                    return SurfaceColumn {
                        rgb,
                        height: world_y as i16,
                        water_depth: 0,
                        is_void: false,
                    };
                }
            }
        }
    }

    // 2. Scan downward from Y=126: wait until we enter an open air pocket, then pick the floor below it.
    let mut seen_air = false;
    let mut fallback_top: Option<(i32, [u8; 3])> = None;
    for (&sec_y, sec) in sections.iter().rev() {
        if sec_y >= 8 {
            continue;
        }
        let base_y = sec_y * 16;
        for ly in (0..16usize).rev() {
            let world_y = base_y + ly as i32;
            if world_y >= 127 {
                continue;
            }
            match sec.get(x, ly, z) {
                BlockAppearance::Air => {
                    seen_air = true;
                }
                BlockAppearance::Bedrock(rgb) => {
                    if fallback_top.is_none() {
                        fallback_top = Some((world_y, rgb));
                    }
                    if seen_air {
                        return SurfaceColumn {
                            rgb,
                            height: world_y as i16,
                            water_depth: 0,
                            is_void: false,
                        };
                    }
                }
                BlockAppearance::Water(rgb) | BlockAppearance::Solid(rgb) => {
                    if fallback_top.is_none() {
                        fallback_top = Some((world_y, rgb));
                    }
                    if seen_air {
                        return SurfaceColumn {
                            rgb,
                            height: world_y as i16,
                            water_depth: 0,
                            is_void: false,
                        };
                    }
                }
            }
        }
    }

    if let Some((y, rgb)) = fallback_top {
        SurfaceColumn {
            rgb,
            height: y as i16,
            water_depth: 0,
            is_void: false,
        }
    } else {
        SurfaceColumn::default()
    }
}
