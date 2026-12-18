import { expect, test } from "@playwright/test";

import { axis, computedStyle, openPreview } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "footer" });
});

test("footer columns keep their own landmarks and heading levels", async ({ page }) => {
  const footer = page.locator("footer#site-footer");
  await expect(footer.locator(":scope > nav")).toHaveCount(2);
  const explore = footer.getByRole("navigation", { name: "Explore" });
  await expect(explore.getByRole("heading", { level: 3 })).toHaveText("Explore");
  await expect(footer.getByRole("navigation", { name: "Social links" })).toBeVisible();
  const title = explore.locator("#explore");
  await expect(title).toHaveCSS("text-transform", "uppercase");
  await expect(title).toHaveCSS("font-weight", "600");
  await expect(title).toHaveClass(/tracking-wide/);
  await expect(footer).toHaveCSS("grid-auto-flow", "column");
  await page.setViewportSize({ width: 480, height: 800 });
  await expect(footer).toHaveCSS("grid-auto-flow", "row");
});

test("direction and placement apply to independent grids", async ({ page }) => {
  expect(await computedStyle(axis(page, "direction"), "grid-auto-flow")).toEqual(["row", "column"]);
  const placement = axis(page, "placement");
  for (const grids of [placement, placement.locator(":scope > div")]) {
    expect(await computedStyle(grids, "justify-items")).toEqual(["start", "center"]);
  }
  await expect(placement.last()).toHaveCSS("text-align", "center");
});
