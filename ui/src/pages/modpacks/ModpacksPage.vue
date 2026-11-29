<script setup lang="ts">
import { useI18n } from "vue-i18n";
import ModpackBrowser from "../resources/ModpackBrowser.vue";

const { t } = useI18n();
</script>

<template>
  <section class="modpacks-page">
    <h1 class="page-title">{{ t("shell.nav.modpacks") }}</h1>
    <ModpackBrowser />
  </section>
</template>

<style scoped>
.modpacks-page {
  max-width: 1200px;
}
</style>
