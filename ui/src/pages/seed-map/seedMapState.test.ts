import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import { afterEach, describe, expect, it, vi } from "vitest";
import { i18n } from "../../i18n";
import SeedMapPage from "./SeedMapPage.vue";
import SeedSavePicker from "./SeedSavePicker.vue";
import { resetSeedMapState, useSeedMapState } from "./seedMapState";

vi.mock("./useMapData", async (importOriginal) => {
  const original = await importOriginal<typeof import("./useMapData")>();
  const { ref } = await import("vue");
  return {
    ...original,
    useMapData: () => ({
      urls: new Map(),
      placeholders: ref([]),
      markers: ref([]),
      busy: ref(false),
      error: ref(null),
      partial: ref(false),
      retry: vi.fn(),
    }),
  };
});

vi.mock("./useSavedMapData", () => {
  return {
    useSavedMapData: () => ({
      urls: new Map(),
      placeholders: { value: [] },
      bounds: {
        value: {
          chunk_bounds: { min_x: -4, min_z: -4, max_x: 4, max_z: 4 },
          allocated_chunks: 25,
          region_files: 1,
        },
      },
      error: { value: null },
      busy: { value: false },
      refresh: vi.fn(),
      reloadBounds: vi.fn(),
    }),
  };
});

afterEach(() => {
  resetSeedMapState();
});

describe("always-expanded SeedSavePicker and persistent SeedMapPage state", () => {
  it("renders the save picker expanded without <details> collapse controls", async () => {
    const state = useSeedMapState();
    state.pickerLoaded.value = true;
    state.pickerInstances.value = [
      {
        id: "inst-1",
        name: "Survival 1.21.4",
        game_version: "1.21.4",
        loader: null,
        group: null,
        created_at: "2026-12-10T00:00:00Z",
        last_played_at: null,
        error: null,
      },
    ];
    state.pickerInstance.value = "inst-1";
    state.pickerSaves.value = [
      { dir: "MyWorld", name: "My Base", seed: "8675309", version: "1.21.4" },
    ];
    state.pickerDirectory.value = "MyWorld";

    const html = await renderToString(createSSRApp(SeedSavePicker).use(i18n));
    expect(html).not.toContain("<details");
    expect(html).not.toContain("<summary");
    expect(html).toContain('class="save-picker"');
    expect(html).toContain('role="region"');
    expect(html).toContain("Survival 1.21.4");
    expect(html).toContain("My Base · MyWorld · 1.21.4");
  });

  it("preserves active save, view mode, coordinates, zoom, and picker selection across page mounts", async () => {
    const state = useSeedMapState();
    state.capabilitiesLoaded.value = true;
    state.capabilities.value = [
      {
        version: "1.21.4",
        label: "1.21.4",
        structures: [{ dimension: "overworld", kinds: ["village", "stronghold"] }],
      },
    ];
    state.pickerLoaded.value = true;
    state.pickerInstances.value = [
      {
        id: "inst-2",
        name: "Builder Profile",
        game_version: "1.21.4",
        loader: null,
        group: null,
        created_at: "2026-12-10T00:00:00Z",
        last_played_at: null,
        error: null,
      },
    ];
    state.pickerInstance.value = "inst-2";
    state.pickerSaves.value = [
      { dir: "CastleWorld", name: "Castle", seed: "-424242", version: "1.21.4" },
    ];
    state.pickerDirectory.value = "CastleWorld";
    state.activeSave.value = {
      instance: "inst-2",
      instanceName: "Builder Profile",
      world: state.pickerSaves.value[0],
    };
    state.mode.value = "saved";
    state.seed.value = "-424242";
    state.version.value = "1.21.4";
    state.dimension.value = "the_nether";
    state.v.value = { x: 512, z: -1024, zoom: -1, w: 800, h: 500 };
    state.jumpX.value = "512";
    state.jumpZ.value = "-1024";

    const firstRender = await renderToString(createSSRApp(SeedMapPage).use(i18n));
    const secondRender = await renderToString(createSSRApp(SeedMapPage).use(i18n));

    for (const html of [firstRender, secondRender]) {
      expect(html).not.toContain("<details");
      expect(html).toContain("Builder Profile / Castle");
      expect(html).toContain("X 512 · Z -1024");
      expect(html).toContain('class="saved-mode map"');
      expect(html).toContain('value="-424242"');
    }
    expect(state.mode.value).toBe("saved");
    expect(state.dimension.value).toBe("the_nether");
    expect(state.v.value.zoom).toBe(-1);
    expect(state.pickerInstance.value).toBe("inst-2");
    expect(state.pickerDirectory.value).toBe("CastleWorld");
  });
});
