<script setup lang="ts">
// 游戏日志窗口顶部的崩溃诊断面板（PLAN.md M3-03）：展示脱敏环境摘要、按优先级排列的规则命中卡片、
// 本地化原因与排查建议、提取参数标签以及可折叠的命中日志证据行。
import {
  ChevronDown20Regular,
  ChevronUp20Regular,
  Dismiss20Regular,
  Stethoscope20Regular,
} from "@vicons/fluent";
import { NAlert, NButton, NIcon, NSpin, NTag } from "naive-ui";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import type { AppError } from "../../bindings/AppError";
import type { CrashAnalysis } from "../../bindings/CrashAnalysis";
import { formatError } from "../../i18n";
import { formatDiagnosis, formatSummaryChips, type TranslateFn } from "./crashDiagnosis";

const props = defineProps<{
  analysis: CrashAnalysis | null;
  loading: boolean;
  error: AppError | null;
}>();

const emit = defineEmits<{
  dismiss: [];
}>();

const { t } = useI18n();
const collapsed = ref(false);
const expandedEvidence = ref<Record<string, boolean>>({});

watch(
  () => props.analysis,
  () => {
    collapsed.value = false;
    expandedEvidence.value = {};
  },
);

const translate: TranslateFn = (key, params) => (params ? t(key, params) : t(key));

const summaryChips = computed(() =>
  props.analysis
    ? formatSummaryChips(props.analysis.summary, props.analysis.crash_report_file, translate)
    : [],
);

const items = computed(() =>
  (props.analysis?.diagnoses ?? []).map((d) => formatDiagnosis(d, translate)),
);

function toggleEvidence(ruleId: string) {
  expandedEvidence.value[ruleId] = !expandedEvidence.value[ruleId];
}
</script>

<template>
  <section class="diagnosis-panel">
    <header class="panel-header">
      <div class="panel-title-group">
        <NIcon size="18" class="panel-icon"><Stethoscope20Regular /></NIcon>
        <span class="panel-title">{{ t("crash.panel.title") }}</span>
        <NTag
          v-if="items.length > 0"
          size="small"
          :bordered="false"
          :type="items[0].confidenceType"
        >
          {{ items.length }}
        </NTag>
      </div>

      <div v-if="summaryChips.length > 0" class="summary-chips">
        <NTag v-for="chip in summaryChips" :key="chip" size="small" :bordered="false">
          {{ chip }}
        </NTag>
      </div>

      <div class="panel-actions">
        <NButton
          v-if="!loading && (analysis || error)"
          size="tiny"
          quaternary
          @click="collapsed = !collapsed"
        >
          <template #icon>
            <NIcon>
              <ChevronDown20Regular v-if="collapsed" />
              <ChevronUp20Regular v-else />
            </NIcon>
          </template>
          {{ collapsed ? t("crash.panel.expand") : t("crash.panel.collapse") }}
        </NButton>
        <NButton size="tiny" quaternary :title="t('crash.panel.dismiss')" @click="emit('dismiss')">
          <template #icon>
            <NIcon><Dismiss20Regular /></NIcon>
          </template>
        </NButton>
      </div>
    </header>

    <div v-if="!collapsed" class="panel-body">
      <div v-if="loading" class="panel-loading">
        <NSpin size="small" />
        <span>{{ t("crash.panel.analyzing") }}</span>
      </div>

      <NAlert v-else-if="error" type="error" :show-icon="true">
        {{ formatError(error) }}
      </NAlert>

      <template v-else-if="analysis">
        <div v-if="items.length === 0" class="no-matches">
          {{ t("crash.panel.noMatches") }}
        </div>

        <ul v-else class="diagnosis-list">
          <li v-for="item in items" :key="item.ruleId" class="diagnosis-card">
            <div class="diagnosis-head">
              <span class="diagnosis-title">{{ item.title }}</span>
              <div class="diagnosis-tags">
                <NTag size="small" :bordered="false">{{ item.categoryLabel }}</NTag>
                <NTag size="small" :bordered="false" :type="item.confidenceType">
                  {{ item.confidenceLabel }}
                </NTag>
              </div>
            </div>

            <p class="diagnosis-suggestion">{{ item.suggestion }}</p>

            <div v-if="item.paramChips.length > 0" class="param-chips">
              <span v-for="chip in item.paramChips" :key="chip" class="param-chip">{{ chip }}</span>
            </div>

            <div v-if="item.matchedLine" class="evidence">
              <button type="button" class="evidence-toggle" @click="toggleEvidence(item.ruleId)">
                <NIcon size="14">
                  <ChevronUp20Regular v-if="expandedEvidence[item.ruleId]" />
                  <ChevronDown20Regular v-else />
                </NIcon>
                <span>{{ t("crash.panel.evidence") }}</span>
              </button>
              <pre v-if="expandedEvidence[item.ruleId]" class="evidence-line">{{
                item.matchedLine
              }}</pre>
            </div>
          </li>
        </ul>
      </template>
    </div>
  </section>
</template>

<style scoped>
.diagnosis-panel {
  flex-shrink: 0;
  margin-bottom: 10px;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 8px;
  background: var(--tmcl-card);
  box-shadow: var(--tmcl-shadow);
  overflow: hidden;
}

.panel-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
}

.panel-title-group {
  display: flex;
  align-items: center;
  gap: 6px;
}

.panel-icon {
  color: var(--tmcl-accent);
}

.panel-title {
  font-size: 13px;
  font-weight: 600;
}

.summary-chips {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
}

.panel-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-left: auto;
}

.panel-body {
  max-height: 220px;
  padding: 0 12px 10px;
  overflow-y: auto;
}

.panel-loading {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 0;
  font-size: 13px;
  color: var(--tmcl-text-secondary);
}

.no-matches {
  padding: 4px 0;
  font-size: 13px;
  color: var(--tmcl-text-secondary);
}

.diagnosis-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.diagnosis-card {
  padding: 8px 10px;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 6px;
  background: var(--tmcl-layer);
}

.diagnosis-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.diagnosis-title {
  font-size: 13px;
  font-weight: 600;
}

.diagnosis-tags {
  display: flex;
  align-items: center;
  gap: 4px;
}

.diagnosis-suggestion {
  margin: 4px 0 0;
  font-size: 12px;
  line-height: 1.5;
  color: var(--tmcl-text-secondary);
}

.param-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 6px;
}

.param-chip {
  padding: 2px 6px;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 4px;
  background: var(--tmcl-subtle);
  font-size: 12px;
  line-height: 16px;
}

.evidence {
  margin-top: 6px;
}

.evidence-toggle {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 0;
  border: none;
  background: none;
  color: var(--tmcl-accent);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}

.evidence-line {
  margin: 4px 0 0;
  padding: 6px 8px;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 4px;
  background: var(--tmcl-card);
  font-family: "Cascadia Mono", Consolas, "SF Mono", Menlo, monospace;
  font-size: 11px;
  line-height: 16px;
  white-space: pre-wrap;
  word-break: break-all;
}
</style>
