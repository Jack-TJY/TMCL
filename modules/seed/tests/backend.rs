use tmcl_common::TaskCtx;
use tmcl_seed::{
    ChunkBounds, Dimension, GameVersion, StructureKind::*, StructureStart, Tile, biome_at,
    cached_tile_png, parse_seed, structure_starts,
};

#[allow(non_upper_case_globals)]
const Java1_12_2: GameVersion = GameVersion::Java1_12_2;
#[allow(non_upper_case_globals)]
const Java1_18: GameVersion = GameVersion::Java1_18;
#[allow(non_upper_case_globals)]
const Java26_3: GameVersion = GameVersion::Java26_3;

#[test]
fn vanilla_biomes() {
    for (version, seed, x, z, expected) in [
        (Java1_12_2, 0, 0, 0, 4),
        (Java1_12_2, -1, 0, 0, 24),
        (Java1_18, 0, 0, 0, 7),
        (Java1_18, -1, 0, 0, 24),
        (Java26_3, 0, 0, 0, 7),
        (Java26_3, -1, 0, 0, 24),
        (Java26_3, 0, 2784, -1280, 188),
        (Java26_3, -1, 672, 1984, 188),
        (Java1_12_2, 12345, 0, 0, 133),
        (Java1_18, 12345, 0, 0, 0),
        (Java26_3, 12345, 0, 0, 0),
        (Java26_3, 12345, 608, -736, 188),
    ] {
        assert_eq!(
            biome_at(version, Dimension::Overworld, seed, x, z).unwrap(),
            expected,
            "{version:?}/{seed} at {x},{z}"
        );
    }
}

#[test]
fn vanilla_structure_starts() {
    let ctx = TaskCtx::noop("sample");
    for (v, seed, kind, x, z) in [
        (Java1_12_2, 0, Village, -25, 21),
        (Java1_12_2, -1, Village, 10, -56),
        (Java1_18, 0, Village, 38, 45),
        (Java1_18, -1, Village, 58, -48),
        (Java26_3, 0, Village, 38, 45),
        (Java26_3, -1, Village, 58, -48),
        (Java26_3, 0, AbandonedCamp, 11, -11),
        (Java26_3, -1, AbandonedCamp, 53, 0),
        (Java1_12_2, 12345, Village, -43, 5),
        (Java1_18, 12345, Village, -9, -52),
        (Java26_3, 12345, Village, -9, -52),
        (Java26_3, 12345, AbandonedCamp, 39, -28),
        (Java1_12_2, 0, Stronghold, -9, -99),
        (Java1_12_2, 0, Stronghold, -1224, 475),
        (Java1_12_2, 0, DesertPyramid, -149, -107),
        (Java1_12_2, 0, JunglePyramid, -501, -255),
        (Java1_12_2, 0, OceanMonument, 86, -12),
        (Java1_12_2, -1, Stronghold, -14, 94),
        (Java1_12_2, -1, Stronghold, -1314, 639),
        (Java1_12_2, -1, DesertPyramid, -128, 19),
        (Java1_12_2, -1, JunglePyramid, -246, -201),
        (Java1_12_2, -1, OceanMonument, -45, -22),
        (Java1_18, 0, Stronghold, -13, -106),
        (Java1_18, 0, Stronghold, -1331, 560),
        (Java1_18, 0, DesertPyramid, 0, -188),
        (Java1_18, 0, JunglePyramid, 8, 69),
        (Java1_18, 0, OceanMonument, -71, -15),
        (Java1_18, -1, Stronghold, -11, 88),
        (Java1_18, -1, Stronghold, -1376, 536),
        (Java1_18, -1, DesertPyramid, -54, -31),
        (Java1_18, -1, JunglePyramid, -53, -81),
        (Java1_18, -1, OceanMonument, 9, -27),
        (Java26_3, 0, Stronghold, -13, -106),
        (Java26_3, 0, Stronghold, -1172, 493),
        (Java26_3, 0, DesertPyramid, 0, -188),
        (Java26_3, 0, JunglePyramid, 8, 69),
        (Java26_3, 0, OceanMonument, 86, -12),
        (Java26_3, -1, Stronghold, -11, 88),
        (Java26_3, -1, DesertPyramid, -54, -31),
        (Java26_3, -1, JunglePyramid, -53, -81),
        (Java26_3, -1, OceanMonument, -17, 47),
    ] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(v, Dimension::Overworld, seed, kind, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{v:?}/{seed}"
        );
        assert!(
            structure_starts(
                v,
                Dimension::Overworld,
                seed,
                kind,
                ChunkBounds {
                    min_x: x + 1,
                    max_x: x + 1,
                    ..bounds
                },
                &ctx
            )
            .unwrap()
            .is_empty()
        );
    }
}

#[test]
fn legacy_scattered_features_keep_their_actual_subtype() {
    let ctx = TaskCtx::noop("temple-type");
    // In 1.12.2 both pyramids use the same scattered-feature placement.
    // This negative check would catch accidentally returning both icons.
    for (x, z, wrong) in [(-149, -107, JunglePyramid), (-501, -255, DesertPyramid)] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert!(
            structure_starts(Java1_12_2, Dimension::Overworld, 0, wrong, bounds, &ctx)
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn sampled_26_3_structures_match_the_official_server() {
    let ctx = TaskCtx::noop("sample");
    // Official 26.3 server /locate structure, seed -1. Seed 0 is intentionally avoided.
    for (kind, x, z) in [
        (Igloo, 84, 17),
        (SwampHut, 103, -146),
        (PillagerOutpost, 86, -49),
        (Shipwreck, 8, 0),
    ] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(Java26_3, Dimension::Overworld, -1, kind, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{kind:?}"
        );
    }
    for kind in [PillagerOutpost, Shipwreck] {
        let bounds = ChunkBounds {
            min_x: 0,
            max_x: 0,
            min_z: 0,
            max_z: 0,
        };
        assert!(
            structure_starts(Java1_12_2, Dimension::Overworld, -1, kind, bounds, &ctx).is_err(),
            "{kind:?}"
        );
    }
}

#[test]
fn sampled_26_3_deep_structures_match_the_official_server() {
    let ctx = TaskCtx::noop("sample");
    // Official 26.3 server /locate structure, seed -1.
    // Trial chambers: the maintainer confirmed the chamber exists at the engine result;
    // vanilla /locate reports a farther one because its search is approximate.
    // Buried treasure: chest chunk after the negative-chunk floor fix.
    for (kind, x, z) in [
        (AncientCity, 58, 5),
        (TrailRuins, -62, -88),
        (TrialChambers, 1, -14),
        (BuriedTreasure, 31, -9),
    ] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(Java26_3, Dimension::Overworld, -1, kind, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{kind:?}"
        );
    }
    for version in [Java1_18, Java1_12_2] {
        for kind in [AncientCity, TrailRuins, TrialChambers] {
            let bounds = ChunkBounds {
                min_x: 0,
                max_x: 0,
                min_z: 0,
                max_z: 0,
            };
            assert!(
                structure_starts(version, Dimension::Overworld, -1, kind, bounds, &ctx).is_err(),
                "{version:?}/{kind:?}"
            );
        }
    }
}

#[test]
fn maintainer_verified_seed_1_buried_treasure() {
    // 26.3, seed 1: vanilla /locate reports a farther chest (36,11); the engine
    // returns (-28,-22), where the maintainer confirmed a chest in game.
    let ctx = TaskCtx::noop("sample");
    let bounds = ChunkBounds {
        min_x: -28,
        max_x: -28,
        min_z: -22,
        max_z: -22,
    };
    assert_eq!(
        structure_starts(
            Java26_3,
            Dimension::Overworld,
            1,
            BuriedTreasure,
            bounds,
            &ctx
        )
        .unwrap(),
        [StructureStart {
            chunk_x: -28,
            chunk_z: -22
        }]
    );
}

#[test]
fn sampled_26_3_nether_structures_are_verified_by_official_server() {
    let ctx = TaskCtx::noop("sample");
    // Official 26.3 server, seed -1: nether fortress matches; the bastion start is
    // confirmed to exist by locating from that position (0 blocks away).
    for (kind, x, z) in [(Fortress, 4, 18), (Bastion, 13, -12)] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(Java26_3, Dimension::Nether, -1, kind, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{kind:?}"
        );
    }
    let bounds = ChunkBounds {
        min_x: 0,
        max_x: 0,
        min_z: 0,
        max_z: 0,
    };
    assert!(structure_starts(Java26_3, Dimension::Overworld, -1, Fortress, bounds, &ctx).is_err());
    assert!(structure_starts(Java26_3, Dimension::End, -1, Fortress, bounds, &ctx).is_err());
}

#[test]
fn sampled_26_3_family_structures_match_official_positions() {
    let ctx = TaskCtx::noop("sample");
    // Official 26.3 server /locate, seed -1: one position per variant family.
    for (kind, x, z) in [
        (OceanRuin, 21, 21),
        (OceanRuin, -18, -9),
        (RuinedPortal, 2, 64),
        (RuinedPortal, -116, -67),
    ] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(Java26_3, Dimension::Overworld, -1, kind, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{kind:?}"
        );
    }
    let bounds = ChunkBounds {
        min_x: 20,
        max_x: 20,
        min_z: 19,
        max_z: 19,
    };
    assert_eq!(
        structure_starts(
            Java26_3,
            Dimension::Nether,
            -1,
            RuinedPortalNether,
            bounds,
            &ctx
        )
        .unwrap(),
        [StructureStart {
            chunk_x: 20,
            chunk_z: 19
        }]
    );
    let bounds = ChunkBounds {
        min_x: 0,
        max_x: 0,
        min_z: 0,
        max_z: 0,
    };
    for kind in [OceanRuin, RuinedPortal] {
        assert!(
            structure_starts(Java1_12_2, Dimension::Overworld, -1, kind, bounds, &ctx).is_err()
        );
        assert!(structure_starts(Java1_18, Dimension::Overworld, -1, kind, bounds, &ctx).is_ok());
    }
    assert!(
        structure_starts(
            Java26_3,
            Dimension::Overworld,
            -1,
            RuinedPortalNether,
            bounds,
            &ctx
        )
        .is_err()
    );
}

#[test]
fn version_registry_matches_the_engine_matrix() {
    assert_eq!(GameVersion::all().len(), 41);
    assert_eq!("1.18".parse::<GameVersion>().unwrap(), Java1_18);
    assert_eq!("1.18.2".parse::<GameVersion>().unwrap(), Java1_18);
    assert_eq!("1.12".parse::<GameVersion>().unwrap(), Java1_12_2);
    assert_eq!(
        "1.16".parse::<GameVersion>().unwrap(),
        "1.16.5".parse::<GameVersion>().unwrap()
    );
    assert!("0.9".parse::<GameVersion>().is_err());
    assert!(Java26_3.at_least(Java1_18));
    assert!(Java1_18.at_least(Java1_12_2));
    assert!(!Java1_12_2.at_least(Java1_18));

    // The engine's own version matrix decides what a release can predict.
    assert!(!tmcl_seed::supports(Java1_12_2, TrialChambers));
    assert!(tmcl_seed::supports(Java26_3, TrialChambers));
    assert!(tmcl_seed::supports(Java1_18, Bastion));
    assert!(!tmcl_seed::supports(Java1_12_2, Bastion));
    assert!(tmcl_seed::supports(Java1_18, EndCity));
}

#[test]
fn sampled_26_3_dimension_biomes_match_the_official_server() {
    // Official 26.3 world, seed -1, Y=64: the engine must agree with the game.
    for (dimension, x, z, expected) in [
        (Dimension::Nether, 0, 0, 171),    // crimson_forest
        (Dimension::Nether, -100, 100, 8), // nether_wastes
        (Dimension::End, 0, 0, 9),         // the_end
        (Dimension::End, 416, 1328, 42),   // end_highlands
        (Dimension::End, -848, -576, 41),  // end_midlands
    ] {
        assert_eq!(
            biome_at(Java26_3, dimension, -1, x, z).unwrap(),
            expected,
            "{dimension:?} {x}/{z}"
        );
    }
}

#[test]
fn sampled_26_3_mineshaft_family_matches_official_positions() {
    let ctx = TaskCtx::noop("sample");
    // Official 26.3 server /locate, seed -1: base and mesa variants both resolve.
    for (x, z) in [(25, 25), (-58, -23)] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(Java26_3, Dimension::Overworld, -1, Mineshaft, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{x}/{z}"
        );
    }
    let bounds = ChunkBounds {
        min_x: 0,
        max_x: 0,
        min_z: 0,
        max_z: 0,
    };
    assert!(
        structure_starts(
            Java1_12_2,
            Dimension::Overworld,
            -1,
            Mineshaft,
            bounds,
            &ctx
        )
        .is_ok()
    );
}

#[test]
fn sampled_26_3_end_city_requires_the_terrain_rule() {
    let ctx = TaskCtx::noop("sample");
    // Official 26.3 /locate, seed -1: the city at chunk (26,83) is valid, while
    // the nearby triangular-spread candidate (-53,-36) fails the rotated 5x5
    // minimum-height rule and must not be reported.
    let bounds = ChunkBounds {
        min_x: 26,
        max_x: 26,
        min_z: 83,
        max_z: 83,
    };
    assert_eq!(
        structure_starts(Java26_3, Dimension::End, -1, EndCity, bounds, &ctx).unwrap(),
        [StructureStart {
            chunk_x: 26,
            chunk_z: 83
        }]
    );
    let bounds = ChunkBounds {
        min_x: -53,
        max_x: -53,
        min_z: -36,
        max_z: -36,
    };
    assert!(
        structure_starts(Java26_3, Dimension::End, -1, EndCity, bounds, &ctx)
            .unwrap()
            .is_empty()
    );
    assert!(
        structure_starts(
            Java26_3,
            Dimension::Overworld,
            -1,
            EndCity,
            ChunkBounds {
                min_x: 0,
                max_x: 0,
                min_z: 0,
                max_z: 0
            },
            &ctx
        )
        .is_err()
    );
}

#[test]
fn vanilla_mansion_starts_reject_their_failed_candidates() {
    let ctx = TaskCtx::noop("mansion");
    for (version, seed, x, z, rejected) in [
        (Java1_18, 0, -221, -52, (36, 24)),
        (Java1_18, -1, 259, -208, (9, 21)),
        (Java26_3, 0, -221, -52, (36, 24)),
        (Java26_3, -1, 259, -208, (9, 21)),
    ] {
        let bounds = ChunkBounds {
            min_x: x,
            max_x: x,
            min_z: z,
            max_z: z,
        };
        assert_eq!(
            structure_starts(version, Dimension::Overworld, seed, Mansion, bounds, &ctx).unwrap(),
            [StructureStart {
                chunk_x: x,
                chunk_z: z
            }],
            "{seed}"
        );
        let rejected_bounds = ChunkBounds {
            min_x: rejected.0,
            max_x: rejected.0,
            min_z: rejected.1,
            max_z: rejected.1,
        };
        assert!(
            structure_starts(
                version,
                Dimension::Overworld,
                seed,
                Mansion,
                rejected_bounds,
                &ctx
            )
            .unwrap()
            .is_empty()
        );
    }
    // Maintainer-verified in game on 1.12.2 with seed -1 (seed 0 creates a random world there).
    let bounds = ChunkBounds {
        min_x: 287,
        max_x: 287,
        min_z: 608,
        max_z: 608,
    };
    assert_eq!(
        structure_starts(Java1_12_2, Dimension::Overworld, -1, Mansion, bounds, &ctx).unwrap(),
        [StructureStart {
            chunk_x: 287,
            chunk_z: 608
        }]
    );
}

#[test]
fn outer_stronghold_on_strip_boundary_is_reported_once() {
    let start = StructureStart {
        chunk_x: -1172,
        chunk_z: 493,
    };
    let bounds = ChunkBounds {
        min_x: -1172,
        max_x: -1172,
        min_z: 461,
        max_z: 493,
    };
    assert_eq!(
        structure_starts(
            Java26_3,
            Dimension::Overworld,
            0,
            Stronghold,
            bounds,
            &TaskCtx::noop("outer-ring")
        )
        .unwrap(),
        [start]
    );
}

#[test]
fn tile_roundtrip_and_repair() {
    let dir = tempfile::tempdir().unwrap();
    let tile = Tile {
        x: -1,
        z: 0,
        zoom: 0,
    };
    let render = || {
        cached_tile_png(
            dir.path(),
            Java1_12_2,
            Dimension::Overworld,
            0,
            tile,
            &TaskCtx::noop("tile"),
        )
        .unwrap()
    };
    let png = render();
    let mut reader = png::Decoder::new(std::io::Cursor::new(&png))
        .read_info()
        .unwrap();
    assert_eq!((reader.info().width, reader.info().height), (256, 256));
    let mut pixels = vec![0; 256 * 256];
    reader.next_frame(&mut pixels).unwrap();
    for (x, z) in [(0, 0), (21, 190), (255, 255)] {
        assert_eq!(
            pixels[z * 256 + x],
            biome_at(
                Java1_12_2,
                Dimension::Overworld,
                0,
                x as i32 - 256,
                z as i32
            )
            .unwrap()
        );
    }
    let cache = dir
        .path()
        .join("seedatlas-y64-v2/1.12.2/overworld/0/0/-1_0.png");
    assert_eq!(std::fs::read(&cache).unwrap(), png);
    let stamp = std::fs::metadata(&cache).unwrap().modified().unwrap();
    assert_eq!(render(), png);
    assert_eq!(
        std::fs::metadata(&cache).unwrap().modified().unwrap(),
        stamp
    );
    std::fs::write(&cache, b"incomplete").unwrap();
    assert_eq!(render(), png);
    assert_eq!(std::fs::read(cache).unwrap(), png);
}

#[test]
fn cell_grid_tiles_match_block_biomes() {
    let dir = tempfile::tempdir().unwrap();
    let tile = Tile {
        x: -1,
        z: 0,
        zoom: 1,
    };
    // End biomes are constant per 1:4 cell, so the cell-grid mapping must match
    // block sampling exactly. Overworld/Nether render native cells and can
    // differ from block sampling at cell boundaries by design.
    for dimension in [Dimension::End] {
        let png = cached_tile_png(
            dir.path(),
            Java26_3,
            dimension,
            -1,
            tile,
            &TaskCtx::noop("t"),
        )
        .unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(&png))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; 256 * 256];
        reader.next_frame(&mut pixels).unwrap();
        for (px, pz) in [(0, 0), (1, 190), (200, 255)] {
            let bx = -256 + px as i32 * 2;
            let bz = pz as i32 * 2;
            assert_eq!(
                pixels[pz * 256 + px],
                biome_at(Java26_3, dimension, -1, bx, bz).unwrap(),
                "{dimension:?} {px}/{pz}"
            );
        }
    }
}

#[test]
fn dimension_tiles_use_separate_cache_entries() {
    let dir = tempfile::tempdir().unwrap();
    let tile = Tile {
        x: 0,
        z: 0,
        zoom: 4,
    };
    let render = |dimension| {
        cached_tile_png(
            dir.path(),
            Java26_3,
            dimension,
            -1,
            tile,
            &TaskCtx::noop("tile"),
        )
        .unwrap()
    };
    let nether = render(Dimension::Nether);
    let end = render(Dimension::End);
    let overworld = render(Dimension::Overworld);
    assert_ne!(nether, end);
    assert_ne!(overworld, nether);
    for (dimension, bytes) in [
        ("the_nether", &nether),
        ("the_end", &end),
        ("overworld", &overworld),
    ] {
        let path = dir
            .path()
            .join(format!("seedatlas-y64-v2/26.3/{dimension}/-1/4/0_0.png"));
        assert_eq!(&std::fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn rejects_out_of_profile_and_honors_cancellation() {
    assert_eq!(parse_seed("😀").unwrap(), 1772899);
    assert_eq!(parse_seed("-1").unwrap(), -1);
    assert!(parse_seed(" ").is_err());
    assert!(biome_at(Java26_3, Dimension::Overworld, 0, 30_000_001, 0).is_err());
    let ctx = TaskCtx::noop("test");
    let bounds = ChunkBounds {
        min_x: 0,
        max_x: 0,
        min_z: 0,
        max_z: 0,
    };
    for version in [Java1_12_2, Java1_18] {
        assert!(
            structure_starts(
                version,
                Dimension::Overworld,
                0,
                AbandonedCamp,
                bounds,
                &ctx
            )
            .is_err()
        );
    }
    ctx.cancel.cancel();
    assert!(structure_starts(Java26_3, Dimension::Overworld, 0, Village, bounds, &ctx).is_err());
}
