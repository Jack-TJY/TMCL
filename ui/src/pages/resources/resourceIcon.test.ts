import { createSSRApp, h, nextTick, ref } from "vue";
import { renderToString } from "vue/server-renderer";
import { describe, expect, it } from "vitest";
import ResourceIcon from "./ResourceIcon.vue";
import { iconCandidates, normalizeIconUrl, useResourceIcon } from "./resourceIcon";

describe("resourceIcon cover fallback", () => {
  it("normalizes empty, whitespace and non-http(s) URLs to null", () => {
    expect(normalizeIconUrl(null)).toBeNull();
    expect(normalizeIconUrl(undefined)).toBeNull();
    expect(normalizeIconUrl("")).toBeNull();
    expect(normalizeIconUrl("   ")).toBeNull();
    expect(normalizeIconUrl("javascript:alert(1)")).toBeNull();
    expect(normalizeIconUrl("file:///tmp/icon.png")).toBeNull();
    expect(normalizeIconUrl(" https://media.forgecdn.net/a.png ")).toBe(
      "https://media.forgecdn.net/a.png",
    );
  });

  it("promotes original URL when thumbnail is missing or empty, and deduplicates identical URLs", () => {
    expect(iconCandidates(null, null)).toEqual([]);
    expect(iconCandidates("", "")).toEqual([]);
    expect(iconCandidates("", "https://media.forgecdn.net/orig.png")).toEqual([
      "https://media.forgecdn.net/orig.png",
    ]);
    expect(
      iconCandidates("https://media.forgecdn.net/same.png", "https://media.forgecdn.net/same.png"),
    ).toEqual(["https://media.forgecdn.net/same.png"]);
    expect(
      iconCandidates("https://media.forgecdn.net/thumb.png", "https://media.forgecdn.net/orig.png"),
    ).toEqual(["https://media.forgecdn.net/thumb.png", "https://media.forgecdn.net/orig.png"]);
  });

  it("falls back from failed thumbnail to original URL and then to placeholder", async () => {
    const url = ref<string | null>("https://media.forgecdn.net/thumb.png");
    const fallbackUrl = ref<string | null>("https://media.forgecdn.net/orig.png");
    const { currentUrl, onError } = useResourceIcon(
      () => url.value,
      () => fallbackUrl.value,
    );

    expect(currentUrl.value).toBe("https://media.forgecdn.net/thumb.png");
    onError();
    expect(currentUrl.value).toBe("https://media.forgecdn.net/orig.png");
    onError();
    expect(currentUrl.value).toBeNull();

    // 切换项目后重置加载失败状态
    url.value = "";
    fallbackUrl.value = "https://media.forgecdn.net/next-orig.png";
    await nextTick();
    expect(currentUrl.value).toBe("https://media.forgecdn.net/next-orig.png");
  });

  it("renders image when a valid URL or fallback exists, and placeholder when both are absent", async () => {
    const withFallbackOnly = await renderToString(
      createSSRApp({
        render: () =>
          h(ResourceIcon, {
            url: "",
            fallbackUrl: "https://media.forgecdn.net/orig.png",
            size: 40,
          }),
      }),
    );
    expect(withFallbackOnly).toContain('src="https://media.forgecdn.net/orig.png"');

    const withPlaceholder = await renderToString(
      createSSRApp({
        render: () => h(ResourceIcon, { url: null, fallbackUrl: "", size: 40 }),
      }),
    );
    expect(withPlaceholder).not.toContain("<img");
    expect(withPlaceholder).toContain("n-icon");
  });
});
