<script setup lang="ts">
import { NAlert, NButton, NInput, NInputNumber, NSelect, NSpin } from "naive-ui";
import { computed, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toAppError } from "../../api/invoke";
import {
  resourcesModpackFilters,
  type CurseforgeModpackFilter,
  type ModpackArchiveFilter,
  type ModpackFilterOptions,
  type ModpackSort,
  type ModrinthModpackFilter,
  type ResourcesModpackSearchArgs,
  type SortOrder,
} from "../../api/resources";
import type { AppError } from "../../bindings/AppError";
import { formatError } from "../../i18n";

const props = defineProps<{ platform: "curseforge" | "modrinth" }>();
const emit = defineEmits<{ change: [value: Partial<ResourcesModpackSearchArgs>] }>();
const { t, te } = useI18n();

const label = (key: string) => t(`resources.modpack.discovery.${key}`);
const metadata = ref<ModpackFilterOptions>();
const error = ref<AppError>();
const loading = ref(false);

async function load() {
  loading.value = true;
  error.value = undefined;
  try {
    metadata.value = await resourcesModpackFilters({ platform: props.platform });
  } catch (err) {
    error.value = toAppError(err);
  } finally {
    loading.value = false;
  }
}

onMounted(load);

function defaults() {
  return {
    sort: null as ModpackSort | null,
    order: null as SortOrder | null,
    versions: [] as string[],
    loaders: [] as string[],
    categories: [] as string[],
    environments: [] as string[],
    licenses: [] as string[],
    disclosures: [] as string[],
    openness: null as "open" | "closed" | null,
    archived: "include" as ModpackArchiveFilter,
    versionGroup: null as number | null,
    slug: "",
    author: null as number | null,
    primaryAuthor: null as number | null,
    projectIds: "",
  };
}
const form = ref(defaults());
const slug = ref("");
const selectedSort = computed(() => {
  const sorts = metadata.value?.sorts ?? [];
  return sorts.find((sort) => sort.value === form.value.sort) ?? sorts[0];
});

function chooseSort(value: ModpackSort) {
  form.value.sort = value === metadata.value?.sorts[0]?.value ? null : value;
  form.value.order = null;
}

function translatedOption(group: string, value: string) {
  const key = `resources.modpack.discovery.${group}.${value}`;
  return { value, label: te(key) ? t(key) : value };
}
const sortOptions = computed(() =>
  metadata.value?.sorts.map(({ value }) => translatedOption("sorts", value)),
);
const orderOptions = computed(() =>
  selectedSort.value?.orders.map((value) => translatedOption("orders", value)),
);

type Option = { label: string; value: string; disabled?: boolean };
type MultiField =
  "versions" | "loaders" | "categories" | "environments" | "licenses" | "disclosures";

function namedOptions(items: { id: string; name: string }[]): Option[] {
  return items.map(({ id, name }) => ({ value: id, label: name || id }));
}

function limitedOptions(field: MultiField, options: Option[], max?: number): Option[] {
  const selected = form.value[field];
  if (max === undefined || selected.length < max) return options;
  return options.map((option) => ({ ...option, disabled: !selected.includes(option.value) }));
}

const commonFields = computed(() => {
  const meta = metadata.value;
  if (!meta) return [];
  return [
    {
      key: "versions" as const,
      options: meta.game_versions.map(({ version }) => ({ value: version, label: version })),
    },
    {
      key: "loaders" as const,
      options: limitedOptions("loaders", namedOptions(meta.loaders), meta.max_loaders),
    },
    {
      key: "categories" as const,
      options: limitedOptions("categories", namedOptions(meta.categories), meta.max_categories),
    },
  ];
});
const modrinthFields = computed(() => {
  const meta = metadata.value;
  if (!meta) return [];
  return [
    {
      key: "environments" as const,
      options: meta.environments.map((value) => translatedOption("environment", value)),
    },
    {
      key: "licenses" as const,
      options: meta.licenses.map(({ id, name }) => ({
        value: id,
        label: name && name !== id ? id + " · " + name : id,
      })),
    },
    {
      key: "disclosures" as const,
      options: meta.disclosure_types.map((value) => translatedOption("disclosure", value)),
    },
  ];
});
const groupOptions = computed(() =>
  metadata.value?.version_types.map(({ id, name }) => ({ value: id, label: name })),
);
const maxId = 0xffffffff;
const projectIds = ref<number[]>([]);
const projectIdDraft = computed(() => {
  const tokens = form.value.projectIds
    .trim()
    .split(/[\s,，]+/)
    .filter(Boolean);
  if (tokens.some((id) => !/^\d+$/.test(id) || Number(id) <= 0 || Number(id) > maxId)) return null;
  return [...new Set(tokens.map(Number))];
});

function applyProjectIds() {
  if (projectIdDraft.value !== null) projectIds.value = projectIdDraft.value;
}

function reset() {
  form.value = defaults();
  projectIds.value = [];
  slug.value = "";
}

const args = computed(() => {
  const f = form.value;
  const result: Partial<ResourcesModpackSearchArgs> = {};
  if (f.sort) result.sort = f.sort;
  if ((selectedSort.value?.orders.length ?? 0) > 1)
    result.sort_order = f.order ?? selectedSort.value?.default_order;
  if (f.versions.length) result.game_versions = f.versions;
  if (f.loaders.length) result.loaders = f.loaders;
  if (f.categories.length) result.categories = f.categories;
  if (props.platform === "modrinth") {
    const filters: ModrinthModpackFilter = {};
    if (f.environments.length) filters.environments = f.environments;
    if (f.licenses.length) filters.licenses = f.licenses;
    if (f.disclosures.length) filters.disclosure_types = f.disclosures;
    if (f.openness) filters.open_source = f.openness === "open";
    if (f.archived !== "include") filters.archived = f.archived;
    if (Object.keys(filters).length) result.modrinth = filters;
  } else {
    const filters: CurseforgeModpackFilter = {};
    if (f.versionGroup !== null) filters.game_version_type_id = f.versionGroup;
    if (slug.value) filters.slug = slug.value;
    if (f.author !== null) filters.author_id = f.author;
    if (f.primaryAuthor !== null) filters.primary_author_id = f.primaryAuthor;
    if (projectIds.value.length) filters.project_ids = projectIds.value;
    if (Object.keys(filters).length) result.curseforge = filters;
  }
  return result;
});

watch(
  () => JSON.stringify(args.value),
  () => emit("change", args.value),
);
</script>

<template>
  <div class="discovery">
    <NSpin v-if="loading" size="small" :description="label('loading')" />
    <NAlert v-else-if="error" type="warning" :title="label('loadFailed')">
      {{ formatError(error) }}
      <NButton text @click="load">{{ t("resources.browse.retry") }}</NButton>
    </NAlert>
    <template v-else-if="metadata">
      <div class="filter-grid">
        <label>
          <span>{{ label("sort") }}</span>
          <NSelect
            :value="selectedSort?.value"
            :options="sortOptions"
            :aria-label="label('sort')"
            @update:value="chooseSort"
          />
        </label>
        <label v-if="selectedSort && selectedSort.orders.length > 1">
          <span>{{ label("order") }}</span>
          <NSelect
            :value="form.order ?? selectedSort.default_order"
            :options="orderOptions"
            :aria-label="label('order')"
            @update:value="form.order = $event"
          />
        </label>
        <label v-for="field in commonFields" :key="field.key">
          <span>{{ label(field.key) }}</span>
          <NSelect
            v-model:value="form[field.key]"
            multiple
            clearable
            filterable
            :max-tag-count="1"
            :options="field.options"
            :placeholder="label('any')"
            :aria-label="label(field.key)"
          />
        </label>
      </div>
      <div class="filter-actions">
        <details class="advanced">
          <summary>{{ label("advanced") }}</summary>
          <div class="filter-grid advanced-grid">
            <template v-if="platform === 'modrinth'">
              <label v-for="field in modrinthFields" :key="field.key">
                <span>{{ label(field.key) }}</span>
                <NSelect
                  v-model:value="form[field.key]"
                  multiple
                  clearable
                  filterable
                  :max-tag-count="1"
                  :options="field.options"
                  :placeholder="label('any')"
                  :aria-label="label(field.key)"
                />
              </label>
              <label>
                <span>{{ label("openness") }}</span>
                <NSelect
                  v-model:value="form.openness"
                  clearable
                  :options="
                    ['open', 'closed'].map((value) => translatedOption('opennessOptions', value))
                  "
                  :placeholder="label('any')"
                  :aria-label="label('openness')"
                />
              </label>
              <label>
                <span>{{ label("archived") }}</span>
                <NSelect
                  v-model:value="form.archived"
                  :options="
                    ['include', 'exclude', 'only'].map((value) =>
                      translatedOption('archiveOptions', value),
                    )
                  "
                  :aria-label="label('archived')"
                />
              </label>
            </template>
            <template v-else>
              <label>
                <span>{{ label("versionGroup") }}</span>
                <NSelect
                  v-model:value="form.versionGroup"
                  filterable
                  clearable
                  :options="groupOptions"
                  :placeholder="label('any')"
                  :aria-label="label('versionGroup')"
                />
              </label>
              <label>
                <span>{{ label("slug") }}</span>
                <NInput
                  v-model:value="form.slug"
                  clearable
                  placeholder="all-the-mods-10"
                  :input-props="{ 'aria-label': label('slug') }"
                  @change="slug = $event.trim()"
                  @keydown.enter="slug = form.slug.trim()"
                />
              </label>
              <label v-for="key in ['author', 'primaryAuthor'] as const" :key="key">
                <span>{{ label(key) }}</span>
                <NInputNumber
                  v-model:value="form[key]"
                  clearable
                  :min="1"
                  :max="maxId"
                  :precision="0"
                  :show-button="false"
                  :placeholder="label('any')"
                  :input-props="{ 'aria-label': label(key) }"
                />
              </label>
              <label>
                <span>{{ label("projectIds") }}</span>
                <NInput
                  v-model:value="form.projectIds"
                  clearable
                  placeholder="925200, 453763"
                  :status="projectIdDraft === null ? 'error' : undefined"
                  :input-props="{ 'aria-label': label('projectIds') }"
                  @change="applyProjectIds"
                  @keydown.enter="applyProjectIds"
                />
                <span v-if="projectIdDraft === null" class="invalid" role="alert">{{
                  label("invalidIds")
                }}</span>
              </label>
            </template>
          </div>
        </details>
        <NButton
          class="clear"
          size="small"
          quaternary
          :disabled="!Object.keys(args).length && !form.projectIds"
          @click="reset"
          >{{ label("reset") }}</NButton
        >
      </div>
    </template>
  </div>
</template>

<style scoped>
.discovery {
  display: grid;
  gap: 8px;
  min-width: 0;
}
.filter-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(155px, 100%), 1fr));
  gap: 8px 12px;
}
.filter-grid label {
  min-width: 0;
  display: grid;
  align-content: start;
  gap: 3px;
}
.filter-grid label > span {
  font-size: 12px;
  color: var(--tmcl-text-secondary);
}
.filter-actions {
  position: relative;
}
.advanced > summary {
  cursor: pointer;
  width: fit-content;
  max-width: calc(100% - 140px);
  line-height: 28px;
}
.advanced-grid {
  margin-top: 8px;
}
.clear {
  position: absolute;
  inset-block-start: 0;
  inset-inline-end: 0;
}
.filter-grid .invalid {
  color: var(--n-error-color, #c64444);
}
</style>
