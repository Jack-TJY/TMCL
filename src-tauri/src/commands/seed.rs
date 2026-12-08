//! Seed-map IPC: keep CPU work off the command thread. Query data goes only to
//! the initiating webview's channel; normal task events carry lifecycle state.
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime, State, ipc::Channel};
use tmcl_common::{AppError, AppResult, DataPaths, ErrorCode, TaskCtx};
use tmcl_seed::{ChunkBounds, Dimension, GameVersion, MAX_SAVED_ZOOM, StructureKind, Tile};
use tokio::sync::Semaphore;
use ts_rs::TS;

use crate::{
    events::{TaskStarted, spawn_task},
    state::AppState,
};

const MAX_TILES: usize = 16;
static WORKERS: Semaphore = Semaphore::const_new(2);

/// One saved world of an instance, with the seed read from its level.dat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct SeedSavedWorld {
    pub dir: String,
    pub name: String,
    pub seed: String,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
pub struct SeedSavesArgs {
    pub instance: String,
}

const MAX_SAVES: usize = 200;

/// Scan every world directory of an instance; unreadable worlds are skipped
/// instead of failing the whole list.
fn list_saves(game_dir: &Path) -> Vec<SeedSavedWorld> {
    let Ok(entries) = std::fs::read_dir(game_dir.join("saves")) else {
        return Vec::new();
    };
    let mut worlds: Vec<SeedSavedWorld> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let info = tmcl_seed::read_level_dat(&entry.path().join("level.dat")).ok()?;
            Some(SeedSavedWorld {
                dir: entry.file_name().to_string_lossy().into_owned(),
                name: info.name,
                seed: info.seed.to_string(),
                version: info.version,
            })
        })
        .collect();
    worlds.sort_by(|a, b| a.dir.cmp(&b.dir));
    worlds.truncate(MAX_SAVES);
    worlds
}

/// Structures offered for one dimension, in display order.
#[derive(Debug, Serialize, TS)]
pub struct SeedStructureCapability {
    pub dimension: SeedDimension,
    pub kinds: Vec<SeedStructureKind>,
}

#[derive(Debug, Serialize, TS)]
pub struct SeedVersionInfo {
    pub version: String,
    pub label: String,
    pub structures: Vec<SeedStructureCapability>,
}

const ALL_KINDS: [SeedStructureKind; 22] = [
    SeedStructureKind::Village,
    SeedStructureKind::Stronghold,
    SeedStructureKind::DesertPyramid,
    SeedStructureKind::JunglePyramid,
    SeedStructureKind::OceanMonument,
    SeedStructureKind::Mansion,
    SeedStructureKind::Igloo,
    SeedStructureKind::SwampHut,
    SeedStructureKind::PillagerOutpost,
    SeedStructureKind::Shipwreck,
    SeedStructureKind::Mineshaft,
    SeedStructureKind::OceanRuin,
    SeedStructureKind::RuinedPortal,
    SeedStructureKind::BuriedTreasure,
    SeedStructureKind::AncientCity,
    SeedStructureKind::TrailRuins,
    SeedStructureKind::TrialChambers,
    SeedStructureKind::AbandonedCamp,
    SeedStructureKind::Fortress,
    SeedStructureKind::Bastion,
    SeedStructureKind::RuinedPortalNether,
    SeedStructureKind::EndCity,
];

/// Version matrix and the structure kinds each version can predict. Generated
/// from the pinned engine, so the UI never keeps its own version table.
#[tauri::command]
pub fn seed_versions() -> Vec<SeedVersionInfo> {
    tmcl_seed::GameVersion::all()
        .iter()
        .map(|version| {
            let mut structures = Vec::with_capacity(3);
            for dimension in [
                SeedDimension::Overworld,
                SeedDimension::TheNether,
                SeedDimension::TheEnd,
            ] {
                let kinds: Vec<SeedStructureKind> = ALL_KINDS
                    .iter()
                    .copied()
                    .filter(|kind| {
                        tmcl_seed::dimension_of((*kind).into()) == dimension.into()
                            && tmcl_seed::supports(*version, (*kind).into())
                    })
                    .collect();
                if !kinds.is_empty() {
                    structures.push(SeedStructureCapability { dimension, kinds });
                }
            }
            SeedVersionInfo {
                version: version.as_str().to_owned(),
                label: version.label().to_owned(),
                structures,
            }
        })
        .collect()
}

#[derive(Debug, Deserialize, TS)]
pub struct SeedMapArgs {
    version: String,
    seed: String,
    #[serde(default)]
    #[ts(optional)]
    dimension: Option<SeedDimension>,
    query: SeedMapQuery,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SeedDimension {
    #[default]
    Overworld,
    TheNether,
    TheEnd,
}

impl From<SeedDimension> for Dimension {
    fn from(dimension: SeedDimension) -> Self {
        match dimension {
            SeedDimension::Overworld => Self::Overworld,
            SeedDimension::TheNether => Self::Nether,
            SeedDimension::TheEnd => Self::End,
        }
    }
}

impl SeedMapArgs {
    fn inputs(&self) -> AppResult<(GameVersion, i64)> {
        let invalid = |field| AppError::new(ErrorCode::SeedInvalidInput).with_param("field", field);
        if self.seed.len() > 1024 {
            return Err(invalid("seed"));
        }
        if let SeedMapQuery::Tiles { tiles } = &self.query
            && !(1..=MAX_TILES).contains(&tiles.len())
        {
            return Err(invalid("tiles"));
        }
        Ok((self.version.parse()?, tmcl_seed::parse_seed(&self.seed)?))
    }
}

#[derive(Debug, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SeedMapQuery {
    Tiles {
        tiles: Vec<SeedTile>,
    },
    Structures {
        kind: SeedStructureKind,
        bounds: SeedChunkBounds,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct SeedTile {
    x: i32,
    z: i32,
    zoom: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SeedChunkBounds {
    pub min_x: i32,
    pub min_z: i32,
    pub max_x: i32,
    pub max_z: i32,
}

/// Parameters for `seed_saved_bounds`.
#[derive(Debug, Deserialize, TS)]
pub struct SeedSavedBoundsArgs {
    pub instance: String,
    pub world: String,
    #[serde(default)]
    #[ts(optional)]
    pub dimension: Option<SeedDimension>,
}

/// Summary of generated Anvil chunks in one dimension of a saved world.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct SeedSavedBounds {
    pub chunk_bounds: Option<SeedChunkBounds>,
    pub allocated_chunks: u32,
    pub region_files: u32,
}

/// Parameters for `seed_saved_map`.
#[derive(Debug, Deserialize, TS)]
pub struct SeedSavedMapArgs {
    pub instance: String,
    pub world: String,
    #[serde(default)]
    #[ts(optional)]
    pub dimension: Option<SeedDimension>,
    pub tiles: Vec<SeedTile>,
}

/// One rendered 256×256 RGBA PNG tile from a saved world's Anvil regions.
#[derive(Debug, Serialize, TS)]
pub struct SeedSavedTileResult {
    pub tile: SeedTile,
    pub png: Vec<u8>,
    pub generated_pixels: u32,
}
#[derive(Debug, Serialize, TS)]
pub struct SeedStructureStart {
    chunk_x: i32,
    chunk_z: i32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SeedStructureKind {
    Village,
    AbandonedCamp,
    Stronghold,
    DesertPyramid,
    JunglePyramid,
    OceanMonument,
    Mansion,
    Igloo,
    SwampHut,
    PillagerOutpost,
    Shipwreck,
    AncientCity,
    TrailRuins,
    TrialChambers,
    BuriedTreasure,
    Fortress,
    Bastion,
    Mineshaft,
    OceanRuin,
    RuinedPortal,
    RuinedPortalNether,
    EndCity,
}
impl From<SeedStructureKind> for StructureKind {
    fn from(kind: SeedStructureKind) -> Self {
        match kind {
            SeedStructureKind::Village => Self::Village,
            SeedStructureKind::AbandonedCamp => Self::AbandonedCamp,
            SeedStructureKind::Stronghold => Self::Stronghold,
            SeedStructureKind::DesertPyramid => Self::DesertPyramid,
            SeedStructureKind::JunglePyramid => Self::JunglePyramid,
            SeedStructureKind::OceanMonument => Self::OceanMonument,
            SeedStructureKind::Mansion => Self::Mansion,
            SeedStructureKind::Igloo => Self::Igloo,
            SeedStructureKind::SwampHut => Self::SwampHut,
            SeedStructureKind::PillagerOutpost => Self::PillagerOutpost,
            SeedStructureKind::Shipwreck => Self::Shipwreck,
            SeedStructureKind::AncientCity => Self::AncientCity,
            SeedStructureKind::TrailRuins => Self::TrailRuins,
            SeedStructureKind::TrialChambers => Self::TrialChambers,
            SeedStructureKind::BuriedTreasure => Self::BuriedTreasure,
            SeedStructureKind::Fortress => Self::Fortress,
            SeedStructureKind::Bastion => Self::Bastion,
            SeedStructureKind::Mineshaft => Self::Mineshaft,
            SeedStructureKind::OceanRuin => Self::OceanRuin,
            SeedStructureKind::RuinedPortal => Self::RuinedPortal,
            SeedStructureKind::RuinedPortalNether => Self::RuinedPortalNether,
            SeedStructureKind::EndCity => Self::EndCity,
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SeedMapResult {
    Tile {
        tile: SeedTile,
        png: Vec<u8>,
    },
    Structures {
        kind: SeedStructureKind,
        starts: Vec<SeedStructureStart>,
    },
}

impl SeedMapQuery {
    fn run(
        self,
        cache: &Path,
        version: GameVersion,
        dimension: Dimension,
        seed: i64,
        ctx: &TaskCtx,
        mut send: impl FnMut(SeedMapResult) -> AppResult<()>,
    ) -> AppResult<()> {
        match self {
            Self::Tiles { tiles } => {
                for tile in tiles {
                    let png = tmcl_seed::cached_tile_png(
                        cache,
                        version,
                        dimension,
                        seed,
                        Tile {
                            x: tile.x,
                            z: tile.z,
                            zoom: tile.zoom,
                        },
                        ctx,
                    )?;
                    ctx.check_cancelled()?;
                    send(SeedMapResult::Tile { tile, png })?;
                }
            }
            Self::Structures { kind, bounds } => {
                let starts = tmcl_seed::structure_starts(
                    version,
                    dimension,
                    seed,
                    kind.into(),
                    ChunkBounds {
                        min_x: bounds.min_x,
                        min_z: bounds.min_z,
                        max_x: bounds.max_x,
                        max_z: bounds.max_z,
                    },
                    ctx,
                )?
                .into_iter()
                .map(|s| SeedStructureStart {
                    chunk_x: s.chunk_x,
                    chunk_z: s.chunk_z,
                })
                .collect();
                ctx.check_cancelled()?;
                send(SeedMapResult::Structures { kind, starts })?;
            }
        }
        ctx.check_cancelled()
    }
}

/// List worlds of one instance and their seeds. The frontend passes no paths;
/// the instance id is validated and resolved through the data layout.
#[tauri::command]
pub async fn seed_list_saves(
    state: State<'_, AppState>,
    args: SeedSavesArgs,
) -> AppResult<Vec<SeedSavedWorld>> {
    let paths = state.data()?.clone();
    if !tmcl_instance::store::is_valid_id(&args.instance)
        || !paths.instance_dir(&args.instance).is_dir()
    {
        return Err(AppError::new(ErrorCode::InstanceNotFound).with_param("id", args.instance));
    }
    let game: PathBuf = paths.instance_game_dir(&args.instance);
    tokio::task::spawn_blocking(move || list_saves(&game))
        .await
        .map_err(|e| AppError::new(ErrorCode::CommonInternal).with_detail(e.to_string()))
}

/// Start a cancellable map query. The frontend supplies no filesystem paths.
#[tauri::command]
pub async fn seed_map_query<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    args: SeedMapArgs,
    results: Channel<SeedMapResult>,
) -> AppResult<TaskStarted> {
    let (version, seed) = args.inputs()?;
    let cache = state.data()?.cache_dir().join("seed-map");
    Ok(spawn_task(&app, "seed_map", move |ctx| async move {
        let permit = tokio::select! {
            biased;
            _=ctx.cancel.cancelled()=>return Err(AppError::cancelled()),
            p=WORKERS.acquire()=>p.map_err(|_| AppError::new(ErrorCode::CommonInternal))?,
        };
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            args.query.run(
                &cache,
                version,
                args.dimension.unwrap_or_default().into(),
                seed,
                &ctx,
                |msg| results.send(msg).map_err(|_| AppError::cancelled()),
            )
        })
        .await
        .map_err(|e| AppError::new(ErrorCode::CommonInternal).with_detail(e.to_string()))?
    }))
}

fn is_safe_save_dir_name(world: &str) -> bool {
    if world.is_empty()
        || world.len() > 255
        || world.contains(['/', '\\', ':', '\0'])
        || matches!(world, "." | "..")
    {
        return false;
    }
    let mut comps = Path::new(world).components();
    matches!(comps.next(), Some(Component::Normal(_))) && comps.next().is_none()
}

fn resolve_save_dir(paths: &DataPaths, instance: &str, world: &str) -> AppResult<PathBuf> {
    if !tmcl_instance::store::is_valid_id(instance) || !paths.instance_dir(instance).is_dir() {
        return Err(AppError::new(ErrorCode::InstanceNotFound).with_param("id", instance));
    }
    if !is_safe_save_dir_name(world) {
        return Err(AppError::new(ErrorCode::SeedInvalidInput).with_param("field", "world"));
    }
    let dir = paths.instance_game_dir(instance).join("saves").join(world);
    if !dir.is_dir() {
        return Err(AppError::new(ErrorCode::SeedInvalidInput).with_param("field", "world"));
    }
    Ok(dir)
}

fn validate_saved_tiles(tiles: &[SeedTile]) -> AppResult<()> {
    let invalid = |field| AppError::new(ErrorCode::SeedInvalidInput).with_param("field", field);
    if !(1..=MAX_TILES).contains(&tiles.len()) {
        return Err(invalid("tiles"));
    }
    if tiles.iter().any(|t| t.zoom > MAX_SAVED_ZOOM) {
        return Err(invalid("zoom"));
    }
    Ok(())
}

fn run_saved_tiles(
    world_dir: &Path,
    dimension: Dimension,
    tiles: Vec<SeedTile>,
    ctx: &TaskCtx,
    mut send: impl FnMut(SeedSavedTileResult) -> AppResult<()>,
) -> AppResult<()> {
    for tile in tiles {
        let rendered = tmcl_seed::render_saved_tile_png(
            world_dir,
            dimension,
            Tile {
                x: tile.x,
                z: tile.z,
                zoom: tile.zoom,
            },
            ctx,
        )?;
        ctx.check_cancelled()?;
        send(SeedSavedTileResult {
            tile,
            png: rendered.png,
            generated_pixels: rendered.generated_pixels,
        })?;
    }
    ctx.check_cancelled()
}

/// Scan generated Anvil region headers of one saved world dimension read-only.
#[tauri::command]
pub async fn seed_saved_bounds(
    state: State<'_, AppState>,
    args: SeedSavedBoundsArgs,
) -> AppResult<SeedSavedBounds> {
    let paths = state.data()?.clone();
    let world_dir = resolve_save_dir(&paths, &args.instance, &args.world)?;
    let dimension: Dimension = args.dimension.unwrap_or_default().into();
    tokio::task::spawn_blocking(move || {
        let b = tmcl_seed::saved_dimension_bounds(&world_dir, dimension)?;
        Ok(SeedSavedBounds {
            chunk_bounds: b.chunk_bounds.map(|c| SeedChunkBounds {
                min_x: c.min_x,
                min_z: c.min_z,
                max_x: c.max_x,
                max_z: c.max_z,
            }),
            allocated_chunks: b.allocated_chunks,
            region_files: b.region_files,
        })
    })
    .await
    .map_err(|e| AppError::new(ErrorCode::CommonInternal).with_detail(e.to_string()))?
}

/// Start a cancellable read-only 2D surface tile query against a saved world.
#[tauri::command]
pub async fn seed_saved_map<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    args: SeedSavedMapArgs,
    results: Channel<SeedSavedTileResult>,
) -> AppResult<TaskStarted> {
    validate_saved_tiles(&args.tiles)?;
    let paths = state.data()?.clone();
    let world_dir = resolve_save_dir(&paths, &args.instance, &args.world)?;
    let dimension: Dimension = args.dimension.unwrap_or_default().into();
    let tiles = args.tiles;
    Ok(spawn_task(&app, "seed_saved_map", move |ctx| async move {
        let permit = tokio::select! {
            biased;
            _=ctx.cancel.cancelled()=>return Err(AppError::cancelled()),
            p=WORKERS.acquire()=>p.map_err(|_| AppError::new(ErrorCode::CommonInternal))?,
        };
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            run_saved_tiles(&world_dir, dimension, tiles, &ctx, |msg| {
                results.send(msg).map_err(|_| AppError::cancelled())
            })
        })
        .await
        .map_err(|e| AppError::new(ErrorCode::CommonInternal).with_detail(e.to_string()))?
    }))
}

#[cfg(test)]
mod tests;
