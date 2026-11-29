<script setup lang="ts">
import { NModal } from "naive-ui";
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import type { TaskId } from "../../bindings/TaskId";
import ModpackBrowser from "./ModpackBrowser.vue";

defineProps<{ show: boolean; file?: string | null; localOnly?: boolean }>();
const emit = defineEmits<{ close: []; started: [taskId: TaskId] }>();
const { t } = useI18n();
const browser = ref<InstanceType<typeof ModpackBrowser> | null>(null);

function started(taskId: TaskId) {
  emit("started", taskId);
  emit("close");
}
</script>

<template>
  <NModal
    :show="show"
    preset="card"
    style="width: 640px"
    :title="t('resources.modpack.title')"
    :mask-closable="!browser?.busy"
    :closable="!browser?.busy"
    :close-on-esc="!browser?.busy"
    @update:show="(value: boolean) => !value && !browser?.busy && emit('close')"
  >
    <ModpackBrowser
      v-if="show"
      ref="browser"
      compact
      :local-only="localOnly"
      :file="file"
      @close="emit('close')"
      @started="started"
    />
  </NModal>
</template>
