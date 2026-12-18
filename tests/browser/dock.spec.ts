import { expect, type Locator, test } from "@playwright/test";

import { axis, example, expectAxisGrows, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "dock" });
});

async function barWidths(items: Locator) {
  return items.evaluateAll((nodes) =>
    nodes.map((node) => parseFloat(getComputedStyle(node, "::after").width)),
  );
}

test("the fixed landmark stays in its frame and current links get an active bar", async ({ page }) => {
  const dock = page.getByRole("navigation", { name: "Library" });
  await expect(dock).toHaveCSS("position", "fixed");
  await expect(dock).toHaveClass(/shadow-sm/);
  const bounds = await dock.boundingBox();
  const frame = await dock.locator("..").boundingBox();
  expect(bounds!.y + bounds!.height).toBeCloseTo(frame!.y + frame!.height, 0);
  const home = dock.getByRole("link", { name: "Home" });
  await expect(home).toHaveAttribute("aria-current", "page");
  await expect(home.locator(":scope > .dock-label")).toHaveCSS("font-weight", "700");
  const [current, normal] = await barWidths(dock.locator(":scope > a"));
  expect(current).toBeGreaterThan(normal);
  expect(await barWidths(axis(page, "active"))).toEqual([normal, current]);
  await home.focus();
  await page.keyboard.press(tabKey(page));
  await expect(dock.getByRole("link", { name: "Saved" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#saved$/);
});

test("each size has its own height and names its icons", async ({ page }) => {
  const docks = axis(page, "size");
  await expect(docks).toHaveCount(5);
  await expectAxisGrows(page, "size", "height");
  await expect(docks.getByRole("link", { name: "Saved" })).toHaveCount(5);
});

test("native Tab skips disabled actions and Space activates an enabled action", async ({ page }) => {
  const dock = page.getByRole("navigation", { name: "Saved views" });
  const disabled = dock.getByRole("button", { name: "Shared" });
  await expect(disabled).toBeDisabled();
  await expect(disabled).toHaveCSS("pointer-events", "none");
  await example(page, "actions").focus();
  await page.keyboard.press(tabKey(page));
  await expect(dock.getByRole("button", { name: "Grid" })).toBeFocused();
  await page.keyboard.press(tabKey(page));
  await page.keyboard.press("Space");
  await expect(dock.getByRole("button", { name: "List", pressed: true })).toHaveClass(/dock-active/);
  await expect(page.locator("#saved [role=status]")).toHaveText("Saved prints: List");
});
