import { computed, ref, watch, type Ref } from "vue";

/** 规整可用的 http(s) 图片地址；空白或非 http(s) 视为无地址。 */
export function normalizeIconUrl(url: string | null | undefined): string | null {
  const trimmed = url?.trim();
  if (!trimmed) return null;
  if (!trimmed.startsWith("https://") && !trimmed.startsWith("http://")) return null;
  try {
    const parsed = new URL(trimmed);
    return parsed.protocol === "https:" || parsed.protocol === "http:" ? trimmed : null;
  } catch {
    return null;
  }
}

/** 按主图 → 原图顺序生成去重后的候选地址列表。 */
export function iconCandidates(
  url: string | null | undefined,
  fallbackUrl?: string | null,
): string[] {
  const primary = normalizeIconUrl(url);
  const fallback = normalizeIconUrl(fallbackUrl);
  const list: string[] = [];
  if (primary) list.push(primary);
  if (fallback && fallback !== primary) list.push(fallback);
  return list;
}

/** 管理图标当前候选地址与加载失败回退状态。 */
export function useResourceIcon(
  url: () => string | null | undefined,
  fallbackUrl: () => string | null | undefined,
): {
  currentUrl: Readonly<Ref<string | null>>;
  onError: () => void;
} {
  const candidates = computed(() => iconCandidates(url(), fallbackUrl()));
  const index = ref(0);
  watch(candidates, (next, prev) => {
    if (next.length !== prev.length || next.some((item, i) => item !== prev[i])) {
      index.value = 0;
    }
  });
  const currentUrl = computed(() => candidates.value[index.value] ?? null);
  function onError() {
    if (index.value < candidates.value.length) {
      index.value += 1;
    }
  }
  return { currentUrl, onError };
}
