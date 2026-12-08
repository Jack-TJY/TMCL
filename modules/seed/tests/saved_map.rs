use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::{GzEncoder, ZlibEncoder};
use tmcl_common::{ErrorCode, TaskCtx};
use tmcl_seed::{
    ChunkBounds, Dimension, MAX_SAVED_ZOOM, SavedDimensionBounds, TILE_SIZE, Tile,
    render_saved_tile_png, saved_dimension_bounds,
};

fn task_ctx() -> TaskCtx {
    TaskCtx::noop("saved_map")
}

// --- Minimal NBT & Anvil `.mca` builders for synthetic offline world fixtures ---

fn nbt_tag(out: &mut Vec<u8>, kind: u8, name: &str) {
    out.push(kind);
    out.extend_from_slice(&(name.len() as u16).to_be_bytes());
    out.extend_from_slice(name.as_bytes());
}

fn nbt_byte(out: &mut Vec<u8>, name: &str, v: i8) {
    nbt_tag(out, 1, name);
    out.push(v as u8);
}

fn nbt_int(out: &mut Vec<u8>, name: &str, v: i32) {
    nbt_tag(out, 3, name);
    out.extend_from_slice(&v.to_be_bytes());
}

fn nbt_string(out: &mut Vec<u8>, name: &str, v: &str) {
    nbt_tag(out, 8, name);
    out.extend_from_slice(&(v.len() as u16).to_be_bytes());
    out.extend_from_slice(v.as_bytes());
}

fn nbt_byte_array(out: &mut Vec<u8>, name: &str, bytes: &[u8]) {
    nbt_tag(out, 7, name);
    out.extend_from_slice(&(bytes.len() as i32).to_be_bytes());
    out.extend_from_slice(bytes);
}

fn nbt_long_array(out: &mut Vec<u8>, name: &str, longs: &[i64]) {
    nbt_tag(out, 12, name);
    out.extend_from_slice(&(longs.len() as i32).to_be_bytes());
    for &v in longs {
        out.extend_from_slice(&v.to_be_bytes());
    }
}

fn nbt_compound(out: &mut Vec<u8>, name: &str, body: impl FnOnce(&mut Vec<u8>)) {
    nbt_tag(out, 10, name);
    body(out);
    out.push(0);
}

fn nbt_list_compounds<T>(
    out: &mut Vec<u8>,
    name: &str,
    items: &[T],
    mut each: impl FnMut(&mut Vec<u8>, &T),
) {
    nbt_tag(out, 9, name);
    out.push(10);
    out.extend_from_slice(&(items.len() as i32).to_be_bytes());
    for item in items {
        each(out, item);
        out.push(0);
    }
}

fn nbt_root(body: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut out = Vec::new();
    nbt_compound(&mut out, "", body);
    out
}

/// Write a valid `.mca` file containing `(lx, lz, compression_scheme, raw_nbt)` chunks.
fn write_mca(path: &Path, chunks: &[(usize, usize, u8, Vec<u8>)]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut file_bytes = vec![0u8; 8192]; // 4 KiB locations + 4 KiB timestamps
    let mut next_sector = 2u32;

    for (lx, lz, scheme, nbt) in chunks {
        let payload = match *scheme {
            1 => {
                let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
                enc.write_all(nbt).unwrap();
                enc.finish().unwrap()
            }
            2 => {
                let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
                enc.write_all(nbt).unwrap();
                enc.finish().unwrap()
            }
            3 => nbt.clone(),
            other => panic!("unsupported test compression scheme {other}"),
        };
        let exact_len = (payload.len() + 1) as u32;
        let total_bytes = 4 + exact_len as usize;
        let sectors = total_bytes.div_ceil(4096) as u32;

        let header_idx = ((lx & 31) + (lz & 31) * 32) * 4;
        let loc_entry = (next_sector << 8) | (sectors & 0xFF);
        file_bytes[header_idx..header_idx + 4].copy_from_slice(&loc_entry.to_be_bytes());

        let start = next_sector as usize * 4096;
        file_bytes.resize(start + sectors as usize * 4096, 0);
        file_bytes[start..start + 4].copy_from_slice(&exact_len.to_be_bytes());
        file_bytes[start + 4] = *scheme;
        file_bytes[start + 5..start + 5 + payload.len()].copy_from_slice(&payload);

        next_sector += sectors;
    }

    std::fs::write(path, file_bytes).unwrap();
}

fn decode_rgba_png(png_bytes: &[u8]) -> Vec<u8> {
    let decoder = png::Decoder::new(Cursor::new(png_bytes));
    let mut reader = decoder.read_info().unwrap();
    let info = reader.info();
    assert_eq!(info.width, TILE_SIZE as u32);
    assert_eq!(info.height, TILE_SIZE as u32);
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let mut buf = vec![0u8; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut buf).unwrap();
    buf.truncate(frame.buffer_size());
    buf
}

fn pixel(rgba: &[u8], x: i32, z: i32) -> [u8; 4] {
    let i = ((z * TILE_SIZE + x) * 4) as usize;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

fn set_nibble(arr: &mut [u8], idx: usize, val: u8) {
    if idx & 1 == 0 {
        arr[idx >> 1] = (arr[idx >> 1] & 0xF0) | (val & 0x0F);
    } else {
        arr[idx >> 1] = (arr[idx >> 1] & 0x0F) | ((val & 0x0F) << 4);
    }
}

fn build_112_chunk(markers: &[(usize, usize, u8, u8)]) -> Vec<u8> {
    let mut blocks = vec![0u8; 4096];
    let mut data = vec![0u8; 2048];
    // Fill Y=0 inside section Y=4 (world Y=64) with grass (ID 2)
    for z in 0..16 {
        for x in 0..16 {
            blocks[(z << 4) | x] = 2;
        }
    }
    // Place markers at local Y=1 (world Y=65)
    for &(x, z, block_id, meta) in markers {
        let idx = (1 << 8) | (z << 4) | x;
        blocks[idx] = block_id;
        set_nibble(&mut data, idx, meta);
    }
    nbt_root(|root| {
        nbt_int(root, "DataVersion", 1343); // 1.12.2
        nbt_compound(root, "Level", |lvl| {
            nbt_byte(lvl, "TerrainPopulated", 1);
            nbt_list_compounds(lvl, "Sections", &[4i8], |sec, &y| {
                nbt_byte(sec, "Y", y);
                nbt_byte_array(sec, "Blocks", &blocks);
                nbt_byte_array(sec, "Data", &data);
            });
        });
    })
}

#[test]
fn legacy_112_build_and_demolish_markers_reflect_immediately_and_keep_boundary() {
    let tmp = tempfile::tempdir().unwrap();
    let mca = tmp.path().join("region").join("r.0.0.mca");

    // 1. Initial terrain: only chunk (0, 0) generated.
    write_mca(&mca, &[(0, 0, 2, build_112_chunk(&[]))]);
    let initial = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    assert_eq!(initial.generated_pixels, 16 * 16);
    let rgba0 = decode_rgba_png(&initial.png);
    let grass_5_5 = pixel(&rgba0, 5, 5);
    let grass_6_5 = pixel(&rgba0, 6, 5);
    assert_eq!(grass_5_5[3], 255);
    assert!(grass_5_5[1] > grass_5_5[0] && grass_5_5[1] > grass_5_5[2]);
    // Exact chunk boundary: (15, 5) is generated, (16, 5) in chunk (1, 0) is transparent ungenerated!
    assert_eq!(pixel(&rgba0, 15, 5)[3], 255);
    assert_eq!(pixel(&rgba0, 16, 5), [0, 0, 0, 0]);

    // 2. Build surface markers: Red Wool (35:14) at (5, 5) and Gold Block (41:0) at (6, 5).
    write_mca(
        &mca,
        &[(0, 0, 2, build_112_chunk(&[(5, 5, 35, 14), (6, 5, 41, 0)]))],
    );
    let built = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    let rgba1 = decode_rgba_png(&built.png);
    let red_px = pixel(&rgba1, 5, 5);
    let gold_px = pixel(&rgba1, 6, 5);
    assert_ne!(red_px, grass_5_5);
    assert!(red_px[0] > 160 && red_px[1] < 80 && red_px[3] == 255);
    assert!(gold_px[0] > 220 && gold_px[1] > 180 && gold_px[2] < 100 && gold_px[3] == 255);

    // 3. Demolish markers and save: pixels return to exact grass colors.
    write_mca(&mca, &[(0, 0, 2, build_112_chunk(&[]))]);
    let demolished = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    let rgba2 = decode_rgba_png(&demolished.png);
    assert_eq!(pixel(&rgba2, 5, 5), grass_5_5);
    assert_eq!(pixel(&rgba2, 6, 5), grass_6_5);
}

fn pack_spanned(indices: &[usize], bits: usize) -> Vec<i64> {
    let mut words = vec![0u64; (indices.len() * bits).div_ceil(64)];
    for (i, &val) in indices.iter().enumerate() {
        let bit_idx = i * bits;
        let w = bit_idx >> 6;
        let off = bit_idx & 63;
        words[w] |= (val as u64) << off;
        if off + bits > 64 {
            words[w + 1] |= (val as u64) >> (64 - off);
        }
    }
    words.into_iter().map(|w| w as i64).collect()
}

fn pack_padded(indices: &[usize], bits: usize) -> Vec<i64> {
    let per_word = 64 / bits;
    let mut words = vec![0u64; indices.len().div_ceil(per_word)];
    for (i, &val) in indices.iter().enumerate() {
        let w = i / per_word;
        let off = (i % per_word) * bits;
        words[w] |= (val as u64) << off;
    }
    words.into_iter().map(|w| w as i64).collect()
}

#[test]
fn handles_115_word_spanning_and_116_padded_5bit_palettes() {
    // 17-entry palette forces bits = 5, where block index 12 (bits 60..65) crosses the first u64 boundary!
    let mut palette_names: Vec<String> = vec!["minecraft:air".into()];
    for i in 0..15 {
        palette_names.push(format!("minecraft:stone_{i}"));
    }
    palette_names.push("minecraft:diamond_block".into()); // index 16

    let mut indices = vec![1usize; 4096]; // stone at Y=0..15
    indices[12] = 16; // (x=12, y=0, z=0) -> top layer has stone above unless we put it on top y=15!
    let top_idx_12 = (15 << 8) | 12; // (x=12, y=15, z=0): bit offset in spanned = (3852 * 5) % 64 = 60 -> spans word boundary!
    assert_eq!((top_idx_12 * 5) % 64, 60);
    indices[top_idx_12] = 16;

    let spanned_chunk = nbt_root(|root| {
        nbt_int(root, "DataVersion", 2230); // 1.15.2
        nbt_compound(root, "Level", |lvl| {
            nbt_string(lvl, "Status", "full");
            nbt_list_compounds(lvl, "Sections", &[4i8], |sec, &y| {
                nbt_byte(sec, "Y", y);
                nbt_list_compounds(sec, "Palette", &palette_names, |entry, name| {
                    nbt_string(entry, "Name", name);
                });
                nbt_long_array(sec, "BlockStates", &pack_spanned(&indices, 5));
            });
        });
    });

    let padded_chunk = nbt_root(|root| {
        nbt_int(root, "DataVersion", 2586); // 1.16.5
        nbt_compound(root, "Level", |lvl| {
            nbt_string(lvl, "Status", "full");
            nbt_list_compounds(lvl, "Sections", &[4i8], |sec, &y| {
                nbt_byte(sec, "Y", y);
                nbt_list_compounds(sec, "Palette", &palette_names, |entry, name| {
                    nbt_string(entry, "Name", name);
                });
                nbt_long_array(sec, "BlockStates", &pack_padded(&indices, 5));
            });
        });
    });

    let tmp = tempfile::tempdir().unwrap();
    write_mca(
        &tmp.path().join("region").join("r.0.0.mca"),
        &[(0, 0, 1, spanned_chunk), (1, 0, 3, padded_chunk)],
    );
    let tile = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    let rgba = decode_rgba_png(&tile.png);

    // Both chunk (0, 0) pixel (12, 0) [GZip + spanned] and chunk (1, 0) pixel (16+12, 0) [Uncompressed + padded] must be diamond cyan!
    let p_spanned = pixel(&rgba, 12, 0);
    let p_padded = pixel(&rgba, 28, 0);
    assert_eq!(p_spanned, p_padded);
    assert!(p_spanned[1] > 200 && p_spanned[2] > 200 && p_spanned[0] < 130);
}

#[test]
fn modern_118_to_26_negative_y_water_depth_proto_filtering_and_dimensions() {
    let tmp = tempfile::tempdir().unwrap();

    // 1. Overworld modern chunk (0, 0): negative Y=-4 uniform deepslate floor + Y=3 water (shallow vs deep)
    let mut water_sec_indices = vec![0usize; 4096];
    for y in 0..15 {
        for z in 0..16 {
            for x in 0..16 {
                let idx = (y << 8) | (z << 4) | x;
                // Left half (x < 8): sand floor at y=13 with 1 block of water at y=14 (shallow).
                // Right half (x >= 8): water all the way y=0..14 above Y=-4 deepslate (deep).
                water_sec_indices[idx] = if x < 8 {
                    if y <= 13 { 2 } else { 1 }
                } else {
                    1
                };
            }
        }
    }
    let modern_overworld = nbt_root(|root| {
        nbt_int(root, "DataVersion", 4189);
        nbt_string(root, "Status", "minecraft:full");
        nbt_list_compounds(root, "sections", &[-4i8, 3i8], |sec, &y| {
            nbt_byte(sec, "Y", y);
            nbt_compound(sec, "block_states", |bs| {
                if y == -4 {
                    nbt_list_compounds(bs, "palette", &["minecraft:deepslate"], |e, n| {
                        nbt_string(e, "Name", n);
                    });
                } else {
                    let pal = ["minecraft:air", "minecraft:water", "minecraft:sand"];
                    nbt_list_compounds(bs, "palette", &pal, |e, n| nbt_string(e, "Name", n));
                    nbt_long_array(bs, "data", &pack_padded(&water_sec_indices, 4));
                }
            });
        });
    });

    // Proto-chunk (1, 0) with Status = "minecraft:biomes" must render transparent (ungenerated)!
    let proto_chunk = nbt_root(|root| {
        nbt_int(root, "DataVersion", 4189);
        nbt_string(root, "Status", "minecraft:biomes");
        nbt_list_compounds(root, "sections", &[0i8], |sec, &y| {
            nbt_byte(sec, "Y", y);
            nbt_compound(sec, "block_states", |bs| {
                nbt_list_compounds(bs, "palette", &["minecraft:stone"], |e, n| {
                    nbt_string(e, "Name", n);
                });
            });
        });
    });

    write_mca(
        &tmp.path().join("region").join("r.0.0.mca"),
        &[(0, 0, 2, modern_overworld), (1, 0, 2, proto_chunk)],
    );

    let ow_tile = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    assert_eq!(ow_tile.generated_pixels, 256);
    let ow_rgba = decode_rgba_png(&ow_tile.png);
    let shallow = pixel(&ow_rgba, 2, 2);
    let deep = pixel(&ow_rgba, 12, 2);
    assert!(shallow[2] > deep[2] && shallow[1] > deep[1]);
    assert_eq!(pixel(&ow_rgba, 18, 2), [0, 0, 0, 0]);

    // 2. Nether (`DIM-1/region/r.-1.-1.mca`, chunk (-1, -1) -> local (31, 31)):
    // Y=7 has bedrock roof at local y=15 (world Y=127) and air below; Y=2 has lava floor.
    let mut roof_indices = vec![0usize; 4096];
    roof_indices[(15 << 8)..4096].fill(1); // bedrock at Y=127
    let nether_chunk = nbt_root(|root| {
        nbt_int(root, "DataVersion", 4189);
        nbt_string(root, "Status", "minecraft:full");
        nbt_list_compounds(root, "sections", &[2i8, 7i8], |sec, &y| {
            nbt_byte(sec, "Y", y);
            nbt_compound(sec, "block_states", |bs| {
                if y == 7 {
                    let pal = ["minecraft:air", "minecraft:bedrock"];
                    nbt_list_compounds(bs, "palette", &pal, |e, n| nbt_string(e, "Name", n));
                    nbt_long_array(bs, "data", &pack_padded(&roof_indices, 4));
                } else {
                    nbt_list_compounds(bs, "palette", &["minecraft:lava"], |e, n| {
                        nbt_string(e, "Name", n);
                    });
                }
            });
        });
    });
    write_mca(
        &tmp.path().join("DIM-1").join("region").join("r.-1.-1.mca"),
        &[(31, 31, 2, nether_chunk)],
    );
    let nether_bounds = saved_dimension_bounds(tmp.path(), Dimension::Nether).unwrap();
    assert_eq!(
        nether_bounds,
        SavedDimensionBounds {
            chunk_bounds: Some(ChunkBounds {
                min_x: -1,
                min_z: -1,
                max_x: -1,
                max_z: -1
            }),
            allocated_chunks: 1,
            region_files: 1,
        }
    );
    let nether_tile = render_saved_tile_png(
        tmp.path(),
        Dimension::Nether,
        Tile {
            x: -1,
            z: -1,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    let nether_rgba = decode_rgba_png(&nether_tile.png);
    let lava_px = pixel(&nether_rgba, 255, 255);
    assert!(lava_px[0] > 180 && lava_px[2] < 60 && lava_px[3] == 255);

    // 3. End (`DIM1/region/r.0.0.mca`): generated void chunk vs ungenerated chunk
    let end_void_chunk = nbt_root(|root| {
        nbt_int(root, "DataVersion", 4189);
        nbt_string(root, "Status", "minecraft:full");
        nbt_list_compounds(root, "sections", &[0i8], |sec, &y| {
            nbt_byte(sec, "Y", y);
            nbt_compound(sec, "block_states", |bs| {
                nbt_list_compounds(bs, "palette", &["minecraft:air"], |e, n| {
                    nbt_string(e, "Name", n);
                });
            });
        });
    });
    write_mca(
        &tmp.path().join("DIM1").join("region").join("r.0.0.mca"),
        &[(0, 0, 2, end_void_chunk)],
    );
    let end_tile = render_saved_tile_png(
        tmp.path(),
        Dimension::End,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &task_ctx(),
    )
    .unwrap();
    let end_rgba = decode_rgba_png(&end_tile.png);
    assert_eq!(pixel(&end_rgba, 0, 0), [20, 18, 30, 255]); // generated void = opaque dark
    assert_eq!(pixel(&end_rgba, 16, 0), [0, 0, 0, 0]); // ungenerated = transparent
}

fn snapshot_dir_tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(base: &Path, cur: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        let Ok(entries) = std::fs::read_dir(cur) else {
            return;
        };
        for e in entries.filter_map(Result::ok) {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                out.push((
                    p.strip_prefix(base).unwrap().to_path_buf(),
                    std::fs::read(&p).unwrap(),
                ));
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, dir, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}

#[test]
fn preserves_save_files_byte_for_byte_and_validates_zoom_and_cancellation() {
    let tmp = tempfile::tempdir().unwrap();
    let mca = tmp.path().join("region").join("r.0.0.mca");
    write_mca(&mca, &[(0, 0, 2, build_112_chunk(&[(2, 2, 41, 0)]))]);
    let before = snapshot_dir_tree(tmp.path());

    let _ = saved_dimension_bounds(tmp.path(), Dimension::Overworld).unwrap();
    for zoom in 0..=MAX_SAVED_ZOOM {
        let tile = render_saved_tile_png(
            tmp.path(),
            Dimension::Overworld,
            Tile { x: 0, z: 0, zoom },
            &task_ctx(),
        )
        .unwrap();
        assert!(tile.generated_pixels >= 1);
    }

    // Reject zoom > MAX_SAVED_ZOOM
    let bad_zoom = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: MAX_SAVED_ZOOM + 1,
        },
        &task_ctx(),
    )
    .unwrap_err();
    assert_eq!(bad_zoom.code, ErrorCode::SeedInvalidInput);

    // Honour TaskCtx cancellation
    let cancelled_ctx = task_ctx();
    cancelled_ctx.cancel.cancel();
    let cancelled = render_saved_tile_png(
        tmp.path(),
        Dimension::Overworld,
        Tile {
            x: 0,
            z: 0,
            zoom: 0,
        },
        &cancelled_ctx,
    )
    .unwrap_err();
    assert_eq!(cancelled.code, ErrorCode::CommonCancelled);

    // Exact byte-for-byte invariance of all files in world_dir
    let after = snapshot_dir_tree(tmp.path());
    assert_eq!(before, after);
}
