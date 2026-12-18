import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { openPreview } from "./preview";

for (const component of [
  "aura", "carousel", "diff", "dock", "filter", "footer", "hero", "hover_3d", "hover_gallery",
  "join", "link", "mask", "megamenu", "menu", "mockup_browser", "mockup_code", "mockup_phone",
  "mockup_window", "pagination", "rating", "stack", "swap", "text_rotate", "validator",
]) {
  test(`${component} examples pass axe`, async ({ page }) => {
    await openPreview(page, { component }, "running");
    const results = await new AxeBuilder({ page }).include("[data-example-content]").analyze();
    expect(results.violations).toEqual([]);
  });
}
