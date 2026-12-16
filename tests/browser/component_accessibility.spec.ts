import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { openPreview } from "./preview";

for (const component of ["link", "join", "mask", "menu", "pagination", "rating", "swap"]) {
  test(`${component} examples pass axe`, async ({ page }) => {
    await openPreview(page, { component }, "running");
    const results = await new AxeBuilder({ page }).include("[data-example-content]").analyze();
    expect(results.violations).toEqual([]);
  });
}
