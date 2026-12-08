<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from "vue";
import { useI18n } from "vue-i18n";
import { instanceList } from "../../api/instance";
import { toAppError } from "../../api/invoke";
import { seedListSaves } from "../../api/seed";
import type { AppError } from "../../bindings/AppError";
import type { InstanceSummary } from "../../bindings/InstanceSummary";
import type { SeedSavedWorld } from "../../bindings/SeedSavedWorld";
import { formatError } from "../../i18n";

const emit = defineEmits<{
  select: [save: SeedSavedWorld, instanceId: string, instanceName: string];
}>();
const { t } = useI18n();
const panel = ref<HTMLDetailsElement | null>(null);
const instances = ref<InstanceSummary[]>([]);
const instance = ref("");
const saves = ref<SeedSavedWorld[]>([]);
const directory = ref("");
const selected = computed(() => saves.value.find((save) => save.dir === directory.value));
const loading = ref(false);
const error = ref<AppError | null>(null);
let request = 0;

async function load(refreshInstances: boolean) {
  const id = ++request;
  loading.value = true;
  error.value = null;
  saves.value = [];
  directory.value = "";
  try {
    if (refreshInstances) {
      instances.value = [];
      const result = await instanceList();
      if (id !== request) return;
      instances.value = result.instances.filter((item) => item.error === null);
      if (!instances.value.some((item) => item.id === instance.value)) {
        instance.value = instances.value[0]?.id ?? "";
      }
    }
    if (!instance.value) return;
    const worlds = await seedListSaves(instance.value);
    if (id !== request) return;
    saves.value = worlds;
    directory.value = worlds[0]?.dir ?? "";
  } catch (cause) {
    if (id === request) error.value = toAppError(cause);
  } finally {
    if (id === request) loading.value = false;
  }
}

function toggle() {
  if (panel.value?.open) void load(true);
  else ++request;
}
function choose() {
  if (!selected.value || !panel.value) return;
  const instName = instances.value.find((item) => item.id === instance.value)?.name ?? "";
  emit("select", selected.value, instance.value, instName);
  panel.value.open = false;
  panel.value.querySelector("summary")?.focus();
}
onBeforeUnmount(() => ++request);
</script>

<template>
  <details ref="panel" class="save-picker" @toggle="toggle">
    <summary>{{ t("seedMap.savePicker") }}</summary>
    <div class="save-fields">
      <label v-if="instances.length">
        {{ t("seedMap.saveInstance") }}
        <select v-model="instance" @change="load(false)">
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
        <button type="button" @click="choose">{{ t("seedMap.useSave") }}</button>
      </template>
      <span v-if="loading" role="status">{{ t("seedMap.loadingSaves") }}</span>
      <template v-else-if="error">
        <span role="alert">{{ formatError(error) }}</span>
        <button type="button" @click="load(!instances.length)">{{ t("seedMap.retry") }}</button>
      </template>
      <span v-else-if="!saves.length" role="status">{{
        instances.length ? t("seedMap.noSaves") : t("seedMap.noSaveInstances")
      }}</span>
    </div>
  </details>
</template>

<style scoped>
summary {
  cursor: pointer;
  width: fit-content;
}
.save-fields {
  display: flex;
  align-items: end;
  flex-wrap: wrap;
  gap: 8px 14px;
  margin-top: 8px;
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
</style>
