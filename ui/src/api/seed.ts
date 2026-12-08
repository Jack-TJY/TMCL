import { Channel } from "@tauri-apps/api/core";
import type { SeedMapArgs } from "../bindings/SeedMapArgs";
import type { SeedMapResult } from "../bindings/SeedMapResult";
import type { SeedSavedBounds } from "../bindings/SeedSavedBounds";
import type { SeedSavedBoundsArgs } from "../bindings/SeedSavedBoundsArgs";
import type { SeedSavedMapArgs } from "../bindings/SeedSavedMapArgs";
import type { SeedSavedTileResult } from "../bindings/SeedSavedTileResult";
import type { SeedSavedWorld } from "../bindings/SeedSavedWorld";
import type { SeedSavesArgs } from "../bindings/SeedSavesArgs";
import type { SeedVersionInfo } from "../bindings/SeedVersionInfo";
import type { TaskStarted } from "../bindings/TaskStarted";
import { invoke } from "./invoke";

/** Query arguments; dimension defaults to the overworld in this wrapper. */
export type SeedMapQueryArgs = Omit<SeedMapArgs, "dimension"> & {
  dimension?: SeedMapArgs["dimension"];
};

/** Saved-world bounds arguments; dimension defaults to the overworld. */
export type SeedSavedBoundsQueryArgs = Omit<SeedSavedBoundsArgs, "dimension"> & {
  dimension?: SeedSavedBoundsArgs["dimension"];
};

/** Saved-world tile stream arguments; dimension defaults to the overworld. */
export type SeedSavedMapQueryArgs = Omit<SeedSavedMapArgs, "dimension"> & {
  dimension?: SeedSavedMapArgs["dimension"];
};

/** Read saved world names, exact seed strings and optional versions for an instance. */
export function seedListSaves(instance: string): Promise<SeedSavedWorld[]> {
  const args: SeedSavesArgs = { instance };
  return invoke<SeedSavedWorld[]>("seed_list_saves", { args });
}

/** Read-only summary of generated Anvil chunks and region files for one saved world dimension. */
export function seedSavedBounds(args: SeedSavedBoundsQueryArgs): Promise<SeedSavedBounds> {
  return invoke<SeedSavedBounds>("seed_saved_bounds", {
    args: { dimension: "overworld", ...args },
  });
}

/** Releases the pinned engine can predict, and their structure layers. */
export function seedVersions(): Promise<SeedVersionInfo[]> {
  return invoke<SeedVersionInfo[]>("seed_versions");
}

/** Start a viewport query with an isolated result stream. Subscribe to task
 * events before starting; cancel its task when the viewport is superseded. */
export function querySeedMap(
  args: SeedMapQueryArgs,
  onResult: (message: SeedMapResult) => void,
): Promise<TaskStarted> {
  const results = new Channel<SeedMapResult>();
  results.onmessage = onResult;
  return invoke<TaskStarted>("seed_map_query", {
    args: { dimension: "overworld", ...args },
    results,
  });
}

/** Start a read-only 2D saved-world surface tile stream. */
export function querySavedSeedMap(
  args: SeedSavedMapQueryArgs,
  onResult: (message: SeedSavedTileResult) => void,
): Promise<TaskStarted> {
  const results = new Channel<SeedSavedTileResult>();
  results.onmessage = onResult;
  return invoke<TaskStarted>("seed_saved_map", {
    args: { dimension: "overworld", ...args },
    results,
  });
}
