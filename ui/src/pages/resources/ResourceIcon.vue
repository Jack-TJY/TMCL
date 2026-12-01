<script setup lang="ts">
// 项目图标：主图标为空或加载失败时依次回退到原图地址，均不可用时显示拼图占位。
import { PuzzlePiece20Regular } from "@vicons/fluent";
import { NIcon } from "naive-ui";
import { useResourceIcon } from "./resourceIcon";

const props = defineProps<{
  url: string | null;
  fallbackUrl?: string | null;
  size: number;
}>();

const { currentUrl, onError } = useResourceIcon(
  () => props.url,
  () => props.fallbackUrl,
);
</script>

<template>
  <div class="icon" :style="{ width: `${size}px`, height: `${size}px` }">
    <img
      v-if="currentUrl"
      :key="currentUrl"
      :src="currentUrl"
      alt=""
      loading="lazy"
      referrerpolicy="no-referrer"
      @error="onError"
    />
    <NIcon v-else :size="size * 0.55"><PuzzlePiece20Regular /></NIcon>
  </div>
</template>

<style scoped>
.icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  color: var(--tmcl-text-secondary);
  background: var(--tmcl-subtle);
  border-radius: 8px;
}

.icon img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
</style>
