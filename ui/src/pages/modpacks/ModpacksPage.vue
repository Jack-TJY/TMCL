<script setup lang="ts">
import { BoxMultiple20Regular, FolderOpen20Regular } from "@vicons/fluent";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { NButton, NIcon, useMessage } from "naive-ui";
import { onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { pickFile } from "../../api/dialog";
import { toAppError } from "../../api/invoke";
import { resourcesPackDetect } from "../../api/resources";
import { formatError } from "../../i18n";
import ModpackBrowser from "../resources/ModpackBrowser.vue";
import ModpackDialog from "../resources/ModpackDialog.vue";

const { t } = useI18n();
const message = useMessage();
const localFile = ref<string | null>(null);
const checkingFile = ref(false);
const dragging = ref(false);
let unlistenDrop: (() => void) | undefined;
let unmounted = false;

async function installLocal(path?: string) {
  if (localFile.value || checkingFile.value) return;
  checkingFile.value = true;
  try {
    const chosen =
      path ??
      (await pickFile([
        { name: "Modrinth", extensions: ["mrpack"] },
        { name: "CurseForge", extensions: ["zip"] },
      ]));
    if (!chosen || unmounted) return;
    const kind = await resourcesPackDetect({ path: chosen });
    if (unmounted) return;
    if (kind === "mrpack" || kind === "curseforge") {
      localFile.value = chosen;
    } else {
      const file = chosen.split(/[\\/]/).pop() ?? chosen;
      message.error(t("resources.modpack.unsupportedFile", { file }));
    }
  } catch (err) {
    if (!unmounted) message.error(formatError(toAppError(err)));
  } finally {
    checkingFile.value = false;
  }
}

onMounted(async () => {
  try {
    const unlisten = await getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (unmounted) return;
      const available = !localFile.value && !checkingFile.value;
      dragging.value = available && (payload.type === "enter" || payload.type === "over");
      if (available && payload.type === "drop") {
        const [path] = payload.paths;
        if (payload.paths.length > 1) message.info(t("instances.drop.multiple"));
        if (path) void installLocal(path);
      }
    });
    if (unmounted) unlisten();
    else unlistenDrop = unlisten;
  } catch {
    // 浏览器调试时没有 Tauri 文件拖入事件。
  }
});

onBeforeUnmount(() => {
  unmounted = true;
  unlistenDrop?.();
});
</script>

<template>
  <section class="modpacks-page">
    <header class="modpacks-header">
      <h1 class="page-title">{{ t("shell.nav.modpacks") }}</h1>
      <NButton secondary :loading="checkingFile" @click="installLocal()">
        <template #icon>
          <NIcon><FolderOpen20Regular /></NIcon>
        </template>
        {{ t("resources.modpack.installLocal") }}
      </NButton>
    </header>
    <ModpackBrowser online-only />
    <ModpackDialog
      local-only
      :show="localFile !== null"
      :file="localFile"
      @close="localFile = null"
    />
    <div v-if="dragging" class="drop-overlay" aria-hidden="true">
      <NIcon size="36"><BoxMultiple20Regular /></NIcon>
      <span>{{ t("resources.modpack.dropToInstall") }}</span>
    </div>
  </section>
</template>

<style scoped>
.modpacks-page {
  max-width: 1200px;
}

.modpacks-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}

.modpacks-header .page-title {
  margin: 0;
}

.drop-overlay {
  position: fixed;
  inset: 48px 12px 12px;
  z-index: 10;
  display: grid;
  place-content: center;
  justify-items: center;
  gap: 8px;
  border: 2px dashed var(--tmcl-accent);
  border-radius: 8px;
  background: color-mix(in srgb, var(--tmcl-card) 88%, transparent);
  color: var(--tmcl-accent);
  font-weight: 600;
  pointer-events: none;
}
</style>
