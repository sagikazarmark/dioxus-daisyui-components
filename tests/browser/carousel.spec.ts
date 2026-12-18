import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, openPreview, tabKey } from "./preview";

test("the browser smooths scrolling only without a reduced-motion preference", async ({ page }) => {
  await openPreview(page, { component: "carousel" }, "running");
  const prints = page.locator("#prints");
  await expect(prints).toHaveCSS("scroll-behavior", "smooth");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(prints).toHaveCSS("scroll-behavior", "auto");
});

test("both strips overflow along their snap axis and scroll independently", async ({ page }) => {
  await openPreview(page, { component: "carousel" });
  const strips = axis(page, "direction");
  expect(await computedStyle(strips, "scroll-snap-type")).toEqual(["x mandatory", "y mandatory"]);
  expect(await computedStyle(strips, "flex-direction")).toEqual(["row", "column"]);
  expect(await strips.evaluateAll((nodes) => nodes.map((node) => [
    node.scrollWidth > node.clientWidth, node.scrollHeight > node.clientHeight,
  ]))).toEqual([[true, false], [false, true]]);
  await example(page, "directions").focus();
  await page.keyboard.press(tabKey(page));
  await expect(strips.first()).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect.poll(() => strips.first().evaluate((node) => node.scrollLeft)).toBeGreaterThan(0);
  await expect(strips.last()).toHaveJSProperty("scrollTop", 0);
  await strips.last().press("ArrowDown");
  await expect.poll(() => strips.last().evaluate((node) => node.scrollTop)).toBeGreaterThan(0);
});

test("snap alignment reaches the direct flex items", async ({ page }) => {
  await openPreview(page, { component: "carousel" });
  const first = axis(page, "snap").locator(":scope > .carousel-item:first-child");
  expect(await computedStyle(first, "scroll-snap-align")).toEqual(["start", "center", "end"]);
  expect(await computedStyle(first, "flex-shrink")).toEqual(["0", "0", "0"]);
});

test("a fragment link scrolls to the full-width image", async ({ page }) => {
  await openPreview(page, { component: "carousel" });
  const prints = page.getByRole("group", { name: "Lake prints" });
  await expect(prints).toHaveClass(/rounded-box/);
  await expect(prints.locator(":scope > #print-night")).toHaveClass(/w-full/);
  await page.getByRole("link", { name: "Night", exact: true }).click();
  await expect(page).toHaveURL(/#print-night$/);
  await expect.poll(() => prints.evaluate((node) => node.scrollLeft / node.clientWidth)).toBeCloseTo(1);
  await expect(axis(page, "direction").first()).toHaveJSProperty("scrollLeft", 0);
});
