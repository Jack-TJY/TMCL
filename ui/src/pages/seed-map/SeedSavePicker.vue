<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { instanceList } from "../../api/instance";
import { toAppError } from "../../api/invoke";
import { seedListSaves } from "../../api/seed";
import type { AppError } from "../../bindings/AppError";
import type { SeedSavedWorld } from "../../bindings/SeedSavedWorld";
import { formatError } from "../../i18n";
import { useSeedMapState } from "./seedMapState";

const emit = defineEmits<{
  select: [save: SeedSavedWorld, instanceId: string, instanceName: string];
}>();
const { t } = useI18n();
const {
  pickerInstances: instances,
  pickerInstance: instance,
  pickerSaves: saves,
  pickerDirectory: directory,
  pickerLoaded,
} = useSeedMapState();

const selected = computed(() => saves.value.find((save) => save.dir === directory.value));
const loading = ref(false);
const error = ref<AppError | null>(null);
let request = 0;

async function load(refreshInstances: boolean, resetWorlds = false) {
  const id = ++request;
  loading.value = true;
  error.value = null;
  if (resetWorlds) {
    saves.value = [];
    directory.value = "";
  }
  try {
    if (refreshInstances) {
      const result = await instanceList();
      if (id !== request) return;
      instances.value = result.instances.filter((item) => item.error === null);
      if (!instances.value.some((item) => item.id === instance.value)) {
        instance.value = instances.value[0]?.id ?? "";
      }
    }
    if (!instance.value) {
      saves.value = [];
      directory.value = "";
      pickerLoaded.value = true;
      return;
    }
    const worlds = await seedListSaves(instance.value);
    if (id !== request) return;
    saves.value = worlds;
    if (!worlds.some((save) => save.dir === directory.value)) {
      directory.value = worlds[0]?.dir ?? "";
    }
    pickerLoaded.value = true;
  } catch (cause) {
    if (id === request) error.value = toAppError(cause);
  } finally {
    if (id === request) loading.value = false;
  }
}

function onInstanceChange() {
  void load(false, true);
}

function choose() {
  if (!selected.value) return;
  const instName = instances.value.find((item) => item.id === instance.value)?.name ?? "";
  emit("select", selected.value, instance.value, instName);
}

onMounted(() => {
  if (!pickerLoaded.value) void load(true);
});

onActivated(() => {
  if (pickerLoaded.value) void load(true, false);
});

onBeforeUnmount(() => ++request);
</script>

<template>
  <div class="save-picker" role="region" :aria-label="t('seedMap.savePicker')">
    <div class="save-picker-title">{{ t("seedMap.savePicker") }}</div>
    <div class="save-fields">
      <label v-if="instances.length">
        {{ t("seedMap.saveInstance") }}
        <select v-model="instance" @change="onInstanceChange">
          <option v-for="item in instances" :key="item.id" :value="item.id">{{ item.name }}</option>
        </select>
      </label>
      <template v-if="saves.length">
        <label>
          {{ t("seedMap.saveWorld") }}
          <select v-model="directory">
            <option v-for="save in saves" :key="save.dir" :value="save.dir">
              {{
                [save.name, save.name !== save.dir ? save.dir : null, save.version]
                  .filter(Boolean)
                  .join(" · ")
              }}
            </option>
          </select>
        </label>
        <button type="button" class="primary" @click="choose">{{ t("seedMap.useSave") }}</button>
      </template>
      <span v-if="loading && !saves.length" role="status">{{ t("seedMap.loadingSaves") }}</span>
      <template v-else-if="error">
        <span role="alert">{{ formatError(error) }}</span>
        <button type="button" @click="load(true)">{{ t("seedMap.retry") }}</button>
      </template>
      <span v-else-if="pickerLoaded && !saves.length" role="status">{{
        instances.length ? t("seedMap.noSaves") : t("seedMap.noSaveInstances")
      }}</span>
    </div>
  </div>
</template>

<style scoped>
.save-picker {
  display: grid;
  gap: 6px;
  padding: 8px 12px;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 7px;
  background: var(--tmcl-card, Canvas);
}
.save-picker-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--tmcl-text);
}
.save-fields {
  display: flex;
  align-items: end;
  flex-wrap: wrap;
  gap: 8px 14px;
}
label {
  display: grid;
  gap: 3px;
  max-width: 100%;
}
select,
button {
  max-width: 100%;
  min-height: 30px;
  font: inherit;
  color: inherit;
  background: var(--tmcl-card, Canvas);
  border: 1px solid var(--tmcl-stroke);
  border-radius: 5px;
  padding: 4px 9px;
}
select option {
  background: Canvas;
  color: CanvasText;
}
button {
  cursor: pointer;
}
button:hover {
  background: var(--tmcl-subtle);
}
.primary {
  font-weight: 600;
}
</style>
