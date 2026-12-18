import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { axisTriggers, expectGrows, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "megamenu" });
});

test("adjacent native panels switch, restore focus on Escape and light dismiss", async ({ page }) => {
  const nav = page.getByRole("navigation", { name: "Print shop" });
  await expect(nav).toHaveClass(/border-base-300/);
  const indicator = nav.locator(":scope > span.megamenu-active:first-child");
  await expect(indicator).toHaveCSS("position", "absolute");
  const triggers = nav.locator(':scope > button[type="button"][popovertarget]');
  await expect(triggers).toHaveCount(2);
  expect(await triggers.evaluateAll(buttons => buttons.every(button => {
    const panel = button.nextElementSibling!;
    return panel.matches('[popover="auto"]') && panel.id === button.getAttribute("popovertarget")
      && document.querySelectorAll(`#${panel.id}`).length === 1;
  }))).toBe(true);
  await triggers.first().focus();
  await page.keyboard.press("Enter");
  const open = nav.locator(":popover-open");
  await expect(open).toContainText("Collections");
  await page.keyboard.press(tabKey(page));
  await expect(nav.getByRole("link", { name: "Landscapes" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(triggers.first()).toBeFocused();
  await expect(open).toHaveCount(0);
  await triggers.first().click();
  await triggers.last().click();
  await expect(open).toHaveId("featured");
  await expect(open.getByRole("img")).toBeVisible();
  await nav.getByRole("button", { name: "Save" }).click();
  await expect(open).toHaveCount(0);
  await expect(nav.getByRole("button", { name: "Saved" })).toHaveAttribute("aria-pressed", "true");
});

test("one bar changes size, moves its indicator and anchors panels to different widths", async ({ page }) => {
  const nav = page.locator("#shop");
  const trigger = nav.locator("[popovertarget]").first();
  const sizes = axisTriggers(page, "size");
  await expect(sizes).toHaveCount(5);
  const heights = [];
  for (const button of await sizes.all()) {
    await button.click();
    heights.push((await trigger.boundingBox())!.height);
  }
  expectGrows(heights, "size");
  await sizes.nth(2).click();
  const widths = axisTriggers(page, "panel-width");
  await expect(widths).toHaveCount(3);
  const anchored = await page.evaluate(() => CSS.supports("position-area: block-end") &&
    CSS.supports("width: anchor-size(inline)"));
  const bar = (await nav.boundingBox())!;
  for (const [i, button] of (await widths.all()).entries()) {
    await button.click();
    await trigger.click();
    const panel = nav.locator(":popover-open");
    await expect(panel).toBeVisible();
    const box = (await panel.boundingBox())!;
    if (anchored) {
      const active = (await nav.locator(".megamenu-active").boundingBox())!;
      const target = (await trigger.boundingBox())!;
      expect(active.x).toBeCloseTo(target.x, 0);
      expect(active.width).toBeCloseTo(target.width, 0);
      expect(box.y).toBeGreaterThanOrEqual(target.y + target.height - 1);
      if (i === 0) expect(box.width).toBeLessThan(bar.width);
      if (i === 1) expect(box.width).toBeCloseTo(bar.width, 0);
      if (i === 2) expect(box.width).toBe(await page.evaluate(() => document.documentElement.clientWidth));
    }
    await page.keyboard.press("Escape");
  }
});

test("vertical mode and small screens use a single outer popover", async ({ page }) => {
  const nav = page.locator("#shop");
  const directions = axisTriggers(page, "direction");
  await expect(directions).toHaveCount(2);
  await expect(nav).toHaveCSS("flex-direction", "row");
  await directions.last().click();
  for (const responsive of [false, true]) {
    if (responsive) {
      await directions.first().click();
      await page.setViewportSize({ width: 390, height: 844 });
    }
    await expect(nav).toBeHidden();
    await page.getByRole("button", { name: "Menu", exact: true }).click();
    await expect(nav).toHaveCSS("flex-direction", "column");
    await expect(nav.getByRole("link", { name: "Portraits" })).toBeVisible();
    await expect(nav.locator("#featured")).toBeVisible();
    await expect(nav.locator("[popovertarget]:visible")).toHaveCount(0);
    await expect(nav.locator(":popover-open")).toHaveCount(0);
    const results = await new AxeBuilder({ page }).include("#shop").analyze();
    expect(results.violations).toEqual([]);
    await page.keyboard.press("Escape");
    await expect(nav).toBeHidden();
  }
});
