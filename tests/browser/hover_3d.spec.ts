import { expect, test } from "@playwright/test";

import { example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "hover_3d" }, "running");
});

test("eight empty zones tilt the first child and release it on exit", async ({ page }) => {
  const wrapper = page.locator("#print.hover-3d");
  await expect(wrapper).toHaveClass(/max-w-xs/);
  const content = wrapper.locator(":scope > figure:first-child");
  const zones = wrapper.locator(":scope > div:empty");
  await expect(zones).toHaveCount(8);
  expect(await zones.evaluateAll((nodes: HTMLElement[]) => nodes.every((node) => node.tabIndex === -1)))
    .toBe(true);
  const transform = () => content.evaluate(async (node) => {
    await Promise.all(node.getAnimations().map((animation) => animation.finished));
    return getComputedStyle(node).transform;
  });
  const rest = await transform();
  await zones.first().hover();
  const first = await transform();
  expect(first).not.toBe(rest);
  await zones.last().hover();
  const last = await transform();
  expect(last).not.toBe(rest);
  expect(last).not.toBe(first);
  await page.mouse.move(0, 0);
  await expect.poll(transform).toBe(rest);
});

test("reduced motion removes the transition, and one enclosing link serves the whole card", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(page.locator("#pass > .card:first-child")).not.toHaveCSS("transition-duration", "0s");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.locator("#pass > .card:first-child")).toHaveCSS("transition-duration", "0s");
  const panel = example(page, "linked");
  const link = panel.getByRole("link", { name: /View the sunset print/ });
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(link).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#print$/);
});
